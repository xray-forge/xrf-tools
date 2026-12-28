use std::path::{Path, PathBuf};

use minidump::system_info::Os;
use minidump::{MinidumpModule, MinidumpModuleList, Module, UnifiedMemory, UnifiedMemoryList};

use crate::module::module_id::ModuleId;

/// Module as the dump records it.
#[derive(Clone, Debug)]
pub(crate) struct DumpModule {
  /// Address the module was loaded at.
  pub(crate) address: u64,
  pub(crate) size: u64,
  /// Id; `None` for a module without one.
  pub(crate) id: Option<ModuleId>,
  /// Whether this is the program itself, not a library it loaded.
  pub(crate) is_program: bool,
  /// Path the crashed program loaded the module from; empty where the dump lacks it.
  pub(crate) path: PathBuf,
  /// Path of the symbols as the linker recorded it.
  pub(crate) symbols_path: Option<PathBuf>,
}

impl DumpModule {
  /// Name shown for a program whose path the dump lacks.
  const UNNAMED_PROGRAM: &'static str = "program";

  /// Text that macOS puts before the program's path at the top of the main thread's stack.
  const PROGRAM_PATH: &'static [u8] = b"executable_path=";

  /// Lists the `modules` of a dump of `os`, which holds `memory`.
  ///
  /// The program is the first module of a Windows dump. A macOS dump lists it anywhere, and often without its path,
  /// which the main thread's stack holds too.
  pub(crate) fn list(modules: &MinidumpModuleList, os: Os, memory: &UnifiedMemoryList<'_>) -> Vec<Self> {
    let mut modules: Vec<Self> = modules.iter().map(Self::new).collect();
    let path: Option<PathBuf> = (os == Os::MacOs).then(|| Self::find_program_path(memory)).flatten();
    let program: usize = if os == Os::MacOs {
      modules
        .iter()
        .position(|module| module.path.as_os_str().is_empty() || Some(&module.path) == path.as_ref())
        .unwrap_or(0)
    } else {
      0
    };

    if let Some(program) = modules.get_mut(program) {
      program.is_program = true;

      if program.path.as_os_str().is_empty() {
        program.path = path.unwrap_or_default();
      }
    }

    modules
  }

  fn find_program_path(memory: &UnifiedMemoryList<'_>) -> Option<PathBuf> {
    memory.iter().find_map(|memory: UnifiedMemory<'_, '_>| {
      let bytes: &[u8] = memory.bytes();
      let start: usize = bytes
        .windows(Self::PROGRAM_PATH.len())
        .position(|window| window == Self::PROGRAM_PATH)?
        + Self::PROGRAM_PATH.len();
      let path: &[u8] = bytes[start..].split(|&byte| byte == 0).next()?;

      Some(PathBuf::from(String::from_utf8_lossy(path).into_owned()))
    })
  }

  fn new(module: &MinidumpModule) -> Self {
    Self {
      address: module.base_address(),
      size: module.size(),
      id: module
        .debug_identifier()
        .filter(|id| !id.is_nil())
        .map(|id| ModuleId::new(*id.uuid().as_bytes(), id.appendix())),
      is_program: false,
      path: PathBuf::from(&*module.code_file()),
      symbols_path: module.debug_file().map(|path| PathBuf::from(&*path)),
    }
  }

  /// Returns `address` counted from the module's start, or `None` for one outside the module.
  pub(crate) fn find_offset(&self, address: u64) -> Option<u32> {
    let offset: u64 = address.checked_sub(self.address).filter(|&offset| offset < self.size)?;

    u32::try_from(offset).ok()
  }

  /// Returns whether the module's symbols are a `.pdb`, as on Windows.
  pub(crate) fn has_pdb(&self) -> bool {
    self
      .symbols_path
      .as_ref()
      .and_then(|path| path.extension())
      .is_some_and(|extension| extension.eq_ignore_ascii_case("pdb"))
  }

  /// Returns the module's file name.
  pub(crate) fn get_name(&self) -> String {
    if self.is_program && self.path.as_os_str().is_empty() {
      Self::UNNAMED_PROGRAM.to_owned()
    } else {
      Self::get_file_name(&self.path)
    }
  }

  /// Returns the last part of a path of any system, since a Windows dump may be read elsewhere.
  pub(crate) fn get_file_name(path: &Path) -> String {
    let path: String = path.to_string_lossy().into_owned();

    path.rsplit(['/', '\\']).next().unwrap_or_default().to_owned()
  }
}
