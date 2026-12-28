use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use framehop::{Cache, FrameAddress, Unwinder};
use minidump::Module;
use minidump_unwind::{FileError, FileKind, FillSymbolError, FrameSymbolizer, FrameWalker, SymbolProvider};
use xrf_collections::HashMap;

use crate::module::{DumpModule, ModuleImage};
use crate::symbols::SymbolDirectories;
use crate::unwind::unwind_registers::UnwindRegisters;

/// Unwinder of one architecture over the module files that the directories hold.
///
/// The stack walk asks it first. Without an answer the walk follows frame pointers, and then searches the stack's
/// memory for what looks like a return address.
pub(crate) struct StackUnwinder<'a, A: UnwindRegisters> {
  modules: &'a [DumpModule],
  directories: &'a SymbolDirectories,
  loaded: Mutex<LoadedImages<A>>,
}

/// Images of the modules that a stack has reached, since a dump lists hundreds that none does.
struct LoadedImages<A: UnwindRegisters> {
  unwinder: Unwinder<A, Vec<u8>>,
  cache: Cache<A>,
  /// Images by the address they were loaded at; `None` for a module whose file is not found.
  images: HashMap<u64, Option<ModuleImage>>,
}

impl<'a, A: UnwindRegisters> StackUnwinder<'a, A> {
  pub(crate) fn new(modules: &'a [DumpModule], directories: &'a SymbolDirectories) -> Self {
    Self {
      modules,
      directories,
      loaded: Mutex::new(LoadedImages {
        unwinder: Unwinder::new(),
        cache: Cache::default(),
        images: HashMap::default(),
      }),
    }
  }

  /// Returns the loaded images, after looking for that of the module at `address`.
  fn load(&self, address: u64) -> MutexGuard<'_, LoadedImages<A>> {
    let mut loaded: MutexGuard<'_, LoadedImages<A>> = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);

    if !loaded.images.contains_key(&address)
      && let Some(module) = self.modules.iter().find(|module| module.address == address)
    {
      let mut image: Option<ModuleImage> = self.directories.find_image(module).file;

      if let Some(image) = &mut image {
        loaded.unwinder.add_module(image.take_unwind_module(module));
      }

      loaded.images.insert(address, image);
    }

    loaded
  }
}

impl<A: UnwindRegisters> LoadedImages<A> {
  fn find(&self, address: u64) -> Option<&ModuleImage> {
    self.images.get(&address)?.as_ref()
  }
}

#[async_trait]
impl<A: UnwindRegisters> SymbolProvider for StackUnwinder<'_, A>
where
  Unwinder<A, Vec<u8>>: Send,
  Cache<A>: Send,
{
  /// Tells the search of a stack's memory whether an address is in a function. The names are found later, for all
  /// threads at once.
  async fn fill_symbol(
    &self,
    module: &(dyn Module + Sync),
    frame: &mut (dyn FrameSymbolizer + Send),
  ) -> Result<(), FillSymbolError> {
    let loaded: MutexGuard<'_, LoadedImages<A>> = self.load(module.base_address());
    let image: &ModuleImage = loaded
      .find(module.base_address())
      .filter(|image| image.has_functions())
      .ok_or(FillSymbolError {})?;
    let offset: Option<u32> = frame
      .get_instruction()
      .checked_sub(module.base_address())
      .and_then(|offset| u32::try_from(offset).ok());

    if let Some(start) = offset.and_then(|offset| image.find_function(offset)) {
      frame.set_function("function", module.base_address().saturating_add(u64::from(start)), 0);
    }

    Ok(())
  }

  async fn walk_frame(&self, module: &(dyn Module + Sync), walker: &mut (dyn FrameWalker + Send)) -> Option<()> {
    let mut loaded: MutexGuard<'_, LoadedImages<A>> = self.load(module.base_address());

    loaded.find(module.base_address())?;

    let mut registers: A::UnwindRegs = A::read(walker)?;
    let instruction: u64 = walker.get_instruction();
    // A caller's instruction is already its call, so one byte on is within or right after it, as a return address is.
    let address: FrameAddress = if walker.has_grand_callee() {
      FrameAddress::from_return_address(instruction.checked_add(1)?)?
    } else {
      FrameAddress::from_instruction_pointer(instruction)
    };
    let LoadedImages { unwinder, cache, .. } = &mut *loaded;
    let caller: Option<FrameAddress> = unwinder
      .unwind_frame(address, &mut registers, cache, &mut |address| {
        walker.get_register_at_address(address).ok_or(())
      })
      .ok()?;

    if let Some(caller) = caller {
      walker.set_ra(caller.address())?;
    }

    A::write(&registers, walker)
  }

  async fn get_file_path(&self, _: &(dyn Module + Sync), _: FileKind) -> Result<PathBuf, FileError> {
    Err(FileError::NotFound)
  }
}
