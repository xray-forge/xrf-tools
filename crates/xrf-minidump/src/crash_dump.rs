use std::path::Path;

use framehop::aarch64::ArchAarch64;
use framehop::x86_64::ArchX86_64;
use minidump::system_info::{Cpu, Os};
use minidump::{Minidump, MinidumpException, MinidumpModuleList, MinidumpSystemInfo};
use minidump_unwind::{FrameTrust, StackFrame};
use xrf_collections::{BTreeSet, HashMap};
use xrf_error::{XrfError, XrfResult};

use crate::module::{DumpModule, ModuleImage};
use crate::report::{CrashDumpFrame, CrashDumpModule, CrashDumpReport, CrashDumpThread, SymbolsState};
use crate::symbols::{DwarfSymbols, Found, PdbSymbols, SourceLocation, SymbolDirectories};
use crate::unwind::{ThreadWalker, WalkedStack};

/// Minidump of a crashed program.
pub struct CrashDump {
  dump: Minidump<'static, Vec<u8>>,
}

/// Module that a stack passes through, with the names of its addresses.
struct NamedModule<'a> {
  module: &'a DumpModule,
  symbols: SymbolsState,
  /// Whether the module's own file was found, by which its calls are walked.
  has_image: bool,
  locations: HashMap<u32, Vec<SourceLocation>>,
}

impl CrashDump {
  /// Exception code that `crash-handler` gives a dump the program asked for on Windows.
  const ASKED_CODE: u32 = 0x0CCA_11ED;

  /// Reads the minidump at `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or is no minidump.
  pub fn read(path: &Path) -> XrfResult<Self> {
    let dump: Minidump<'static, Vec<u8>> = Minidump::read(xrf_fs::read(path)?)
      .map_err(|error| XrfError::invalid(format!("'{}' is no minidump: {error}", path.display())))?;

    Ok(Self { dump })
  }

  /// Walks the stack of every thread and names its calls by the symbols in `directories`.
  ///
  /// # Errors
  ///
  /// Returns an error when the dump holds no threads or modules, or is of a processor other than x86-64 and ARM64.
  pub fn decode(&self, directories: &SymbolDirectories) -> XrfResult<CrashDumpReport> {
    let system: MinidumpSystemInfo = self.dump.get_stream().map_err(Self::damaged)?;
    let modules: MinidumpModuleList = self.dump.get_stream().map_err(Self::damaged)?;
    let exception: Option<MinidumpException<'_>> = self.dump.get_stream().ok();
    let walker: ThreadWalker<'_> = ThreadWalker::new(&self.dump, &system, &modules, exception.as_ref())?;
    let modules: Vec<DumpModule> = DumpModule::list(&modules, system.os, &walker.memory);
    let stacks: Vec<WalkedStack> = match system.cpu {
      Cpu::X86_64 => walker.walk::<ArchX86_64>(&modules, directories)?,
      Cpu::Arm64 => walker.walk::<ArchAarch64>(&modules, directories)?,
      cpu => {
        return Err(XrfError::unsupported(format!(
          "dumps of a {cpu} processor are not read"
        )));
      }
    };
    let modules: Vec<NamedModule<'_>> = modules
      .iter()
      .filter_map(|module| NamedModule::name(module, &stacks, directories))
      .collect();
    let mut threads: Vec<CrashDumpThread> = stacks
      .iter()
      .map(|stack| CrashDumpThread {
        id: stack.calls.thread_id,
        name: stack.calls.thread_name.clone().filter(|name| !name.is_empty()),
        is_crashed: walker.crashed == Some(stack.calls.thread_id),
        frames: stack
          .calls
          .frames
          .iter()
          .flat_map(|frame| Self::expand(frame, &modules, system.os))
          .collect(),
        is_cut: stack.is_cut,
      })
      .collect();

    threads.sort_by_key(|thread| !thread.is_crashed);

    Ok(CrashDumpReport {
      system: format!("{} {}, {}", system.os, system.os_parts().0, system.cpu),
      reason: exception
        .filter(|exception| exception.raw.exception_record.exception_code != Self::ASKED_CODE)
        .map(|exception| {
          format!(
            "{} at {:#x}",
            exception.get_crash_reason(system.os, system.cpu),
            exception.get_crash_address(system.os, system.cpu)
          )
        }),
      modules: modules
        .iter()
        .map(|named| CrashDumpModule {
          name: named.module.get_name(),
          id: named.module.id.map(|id| id.to_string()),
          is_program: named.module.is_program,
          symbols: named.symbols,
          has_image: named.has_image,
        })
        .collect(),
      threads,
    })
  }

  /// Returns the calls at one address: those inlined into its function first, then the function itself.
  fn expand(frame: &StackFrame, modules: &[NamedModule<'_>], os: Os) -> Vec<CrashDumpFrame> {
    let place = modules
      .iter()
      .find_map(|named| Some((named, named.module.find_offset(frame.instruction)?)));
    let locations: &[SourceLocation] = place
      .and_then(|(named, offset)| named.locations.get(&offset))
      .map_or(&[], Vec::as_slice);
    let unnamed: CrashDumpFrame = CrashDumpFrame {
      module: place.map(|(named, _)| named.module.get_name()),
      offset: place.map_or(frame.instruction, |(_, offset)| u64::from(offset)),
      function: None,
      file: None,
      line: None,
      is_inlined: false,
      is_guessed: match frame.trust {
        FrameTrust::Scan | FrameTrust::CfiScan => true,
        // Windows code keeps no frame pointers, so the walk by them is one more search of the stack there.
        FrameTrust::FramePointer => os == Os::Windows,
        _ => false,
      },
    };

    if locations.is_empty() {
      return vec![unnamed];
    }

    locations
      .iter()
      .enumerate()
      .map(|(index, location)| CrashDumpFrame {
        function: location.function.clone(),
        file: location.file.clone(),
        line: location.line,
        is_inlined: index + 1 < locations.len(),
        ..unnamed.clone()
      })
      .collect()
  }

  fn damaged(error: minidump::Error) -> XrfError {
    XrfError::invalid(format!("the dump is incomplete: {error}"))
  }
}

impl<'a> NamedModule<'a> {
  /// Names the addresses of `stacks` in `module` by its symbols; `None` for a module that no stack passes through.
  fn name(module: &'a DumpModule, stacks: &[WalkedStack], directories: &SymbolDirectories) -> Option<Self> {
    let offsets: BTreeSet<u32> = stacks
      .iter()
      .flat_map(|stack| &stack.calls.frames)
      .filter_map(|frame| module.find_offset(frame.instruction))
      .collect();

    if offsets.is_empty() {
      return None;
    }

    let offsets: Vec<u32> = offsets.into_iter().collect();
    let image: Found<ModuleImage> = directories.find_image(module);
    let mut is_mismatched: bool = image.is_mismatched;
    let has_image: bool = image.file.is_some();
    let located: Option<XrfResult<HashMap<u32, Vec<SourceLocation>>>> = if module.has_pdb() {
      let pdb = directories.find_pdb(module, image.file.as_ref());

      is_mismatched |= pdb.is_mismatched;
      pdb.file.map(|path| PdbSymbols::locate(&path, &offsets))
    } else {
      image.file.map(|image| DwarfSymbols::locate(&image, &offsets))
    };

    Some(Self {
      module,
      symbols: match &located {
        Some(Ok(locations)) if !locations.is_empty() => SymbolsState::Found,
        Some(Err(_)) => SymbolsState::Unreadable,
        None if is_mismatched => SymbolsState::Mismatched,
        Some(Ok(_)) | None => SymbolsState::Missing,
      },
      has_image,
      locations: located.and_then(Result::ok).unwrap_or_default(),
    })
  }
}
