use std::path::{Component, Path};

use xrf_archive::ArchiveDescriptor;

use crate::mount::FsgameFile;
use crate::path::{is_component_prefix, normalize_base};

/// Where logical paths begin, as the engine places it: the directory `$game_data$` names, relative to `$fs_root$`.
///
/// A logical path is what a `$game_data$`-based alias reaches, while an archive volume registers its entries under
/// `$fs_root$` whatever its entry point's alias says (`CLocatorAPI::ProcessArchive`). This is what turns one into the
/// other, and what decides that an entry registered elsewhere has no logical path at all.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct XrayDataRoot {
  /// Normalized directory below `$fs_root$`, empty when `$game_data$` is `$fs_root$` itself; `None` when it lies outside
  /// `$fs_root$`, where no volume can register anything.
  below_fs_root: Option<String>,
}

impl XrayDataRoot {
  /// The data root an installation's fsgame file declares, or the default where it declares no `$game_data$`.
  ///
  /// One that does not lie below `$fs_root$` once `.` and `..` are resolved, or that no X-Ray path can spell, is outside
  /// it: no volume registers anything there, and an installation declaring it still mounts its loose gamedata.
  pub(crate) fn of_fsgame(fsgame: &FsgameFile) -> Self {
    let Some(data) = fsgame.resolve(FsgameFile::DATA_ALIAS) else {
      return Self::default();
    };

    Self {
      below_fs_root: data
        .strip_prefix(fsgame.get_root())
        .ok()
        .and_then(Self::resolve_directory),
    }
  }

  /// Whether a volume putting `mount_prefix` before its entry names ([`xrf_archive::ArchiveDescriptor::mount_prefix`])
  /// registers them at this root itself, so each of its entries' logical path is its authored name.
  pub(crate) fn is_mounted_at(&self, mount_prefix: &str) -> bool {
    self.below_fs_root.as_deref().is_some_and(|directory| {
      if directory.is_empty() {
        return mount_prefix.is_empty();
      }

      mount_prefix
        .strip_suffix('\\')
        .is_some_and(|mounted| mounted.eq_ignore_ascii_case(directory))
    })
  }

  /// The logical path of an entry registered at `registered`, a normalized path relative to `$fs_root$`, or `None`
  /// where it registers outside this root.
  pub(crate) fn find_logical_path<'a>(&self, registered: &'a str) -> Option<&'a str> {
    let directory: &str = self.below_fs_root.as_deref()?;

    if directory.is_empty() {
      return Some(registered);
    }

    if !is_component_prefix(registered, directory) {
      return None;
    }

    // The root itself is a directory, never an entry's path.
    Some(registered[directory.len()..].trim_start_matches('\\')).filter(|inner| !inner.is_empty())
  }

  /// A path relative to `$fs_root$` as a normalized directory, with `.` and `..` resolved lexically as the engine's
  /// locator joins them; `None` where it climbs above `$fs_root$` or cannot be spelled as an X-Ray path.
  ///
  /// Split on both separators as well as by host components: an fsgame addition such as `..\shared\` is one component
  /// on a host whose separator is `/`.
  fn resolve_directory(path: &Path) -> Option<String> {
    let mut directories: Vec<&str> = Vec::new();

    for component in path.components() {
      let Component::Normal(part) = component else {
        return None;
      };

      for piece in part.to_str()?.split(['\\', '/']) {
        match piece {
          "" | "." => {}
          ".." => {
            directories.pop()?;
          }
          directory => directories.push(directory),
        }
      }
    }

    normalize_base(&directories.join("\\")).ok()
  }
}

impl Default for XrayDataRoot {
  /// Where `$game_data$` sits when no fsgame file says otherwise: the engine's own default, and where a volume without
  /// metadata registers its entries (`CLocatorAPI::LoadArchive`).
  fn default() -> Self {
    Self {
      below_fs_root: Some(String::from(ArchiveDescriptor::GAMEDATA_DIRECTORY)),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::XrayDataRoot;
  use crate::mount::FsgameFile;

  /// An installation whose fsgame file declares `declaration` beside `$fs_root$`.
  fn data_root_of(declaration: &str) -> XrayDataRoot {
    let fsgame: FsgameFile =
      FsgameFile::parse("/game", &format!("$fs_root$ = false| false|\n{declaration}\n")).expect("fsgame parses");

    XrayDataRoot::of_fsgame(&fsgame)
  }

  #[test]
  fn gamedata_holds_what_registers_below_it() {
    let root: XrayDataRoot = XrayDataRoot::default();

    assert_eq!(
      root.find_logical_path("gamedata\\configs\\system.ltx"),
      Some("configs\\system.ltx")
    );
    assert_eq!(root.find_logical_path("levels\\l01_escape\\level"), None);
    assert_eq!(
      root.find_logical_path("gamedata_old\\a.ltx"),
      None,
      "a component prefix, not a string one"
    );
    assert_eq!(root.find_logical_path("gamedata"), None, "the root itself is no entry");
  }

  #[test]
  fn an_fsgame_file_places_gamedata_where_it_declares() {
    let root: XrayDataRoot = data_root_of("$game_data$ = false| true| $fs_root$| Data\\");

    assert_eq!(
      root.find_logical_path("data\\configs\\system.ltx"),
      Some("configs\\system.ltx")
    );
    assert_eq!(root.find_logical_path("gamedata\\configs\\system.ltx"), None);
  }

  #[test]
  fn gamedata_at_the_fs_root_holds_everything() {
    let root: XrayDataRoot = data_root_of("$game_data$ = false| true| $fs_root$");

    assert_eq!(root.find_logical_path("bin\\xrcore.dll"), Some("bin\\xrcore.dll"));
  }

  #[test]
  fn a_parent_step_is_resolved_rather_than_failing_the_installation() {
    let inside: XrayDataRoot = data_root_of("$game_data$ = false| true| $fs_root$| shared\\..\\gamedata\\");

    assert_eq!(
      inside,
      XrayDataRoot::default(),
      "a step back into $fs_root$ lands on gamedata"
    );

    let outside: XrayDataRoot = data_root_of("$game_data$ = false| true| $fs_root$| ..\\shared\\gamedata\\");

    assert_eq!(
      outside.find_logical_path("gamedata\\configs\\system.ltx"),
      None,
      "above $fs_root$, where no volume registers anything"
    );
  }

  #[test]
  fn an_fsgame_file_without_gamedata_keeps_the_default() {
    let root: XrayDataRoot = data_root_of("$app_data_root$ = false| false| $fs_root$| appdata\\");

    assert_eq!(root, XrayDataRoot::default());
  }
}
