use std::path::{Component, Path};

use xrf_error::XrfResult;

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
  /// Where `$game_data$` sits when no fsgame file says otherwise: the engine's own default, and where a volume without
  /// metadata registers its entries (`CLocatorAPI::LoadArchive`).
  const DEFAULT_DIRECTORY: &'static str = "gamedata";

  /// The data root an installation's fsgame file declares, or the default where it declares no `$game_data$`.
  ///
  /// # Errors
  ///
  /// Returns an error when the declared directory is not a valid X-Ray logical path below `$fs_root$`.
  pub(crate) fn of_fsgame(fsgame: &FsgameFile) -> XrfResult<Self> {
    let Some(data) = fsgame.resolve(FsgameFile::DATA_ALIAS) else {
      return Ok(Self::default());
    };

    let Ok(below) = data.strip_prefix(fsgame.get_root()) else {
      return Ok(Self { below_fs_root: None });
    };

    Ok(Self {
      below_fs_root: Some(normalize_base(&Self::join_components(below))?),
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

  /// A relative host path as backslash-separated components, keeping only the normal ones `strip_prefix` leaves.
  fn join_components(path: &Path) -> String {
    path
      .components()
      .filter_map(|component| match component {
        Component::Normal(part) => Some(part.to_string_lossy()),
        _ => None,
      })
      .collect::<Vec<_>>()
      .join("\\")
  }
}

impl Default for XrayDataRoot {
  fn default() -> Self {
    Self {
      below_fs_root: Some(String::from(Self::DEFAULT_DIRECTORY)),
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

    XrayDataRoot::of_fsgame(&fsgame).expect("data root resolves")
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
  fn an_fsgame_file_without_gamedata_keeps_the_default() {
    let root: XrayDataRoot = data_root_of("$app_data_root$ = false| false| $fs_root$| appdata\\");

    assert_eq!(root, XrayDataRoot::default());
  }
}
