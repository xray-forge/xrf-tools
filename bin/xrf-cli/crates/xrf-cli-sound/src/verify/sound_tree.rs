use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_cli_core::arguments::FurtherRootsArgument;
use xrf_collections::{BTreeSet, HashMap};
use xrf_definition::DefinitionLocation;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_sound_definition::{SoundDefinitions, SoundPaths};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

/// Sounds of the tree that is checked, with those of the further roots that its definitions may use.
pub(crate) struct SoundTree {
  pub(crate) search: XraySearch,
  /// Sound files of the checked tree.
  pub(crate) recordings: Vec<XrayAsset>,
  /// Names that X-Ray's data has for the sounds, those of the further roots among them.
  pub(crate) names: BTreeSet<String>,
  /// Files of the checked tree by their paths in the game, each with its path on disk below the tree.
  places: HashMap<String, String>,
}

impl SoundTree {
  /// Lists the files of the tree `input` and of `roots`, which lie under it.
  ///
  /// # Errors
  ///
  /// Returns an error when a root does not read, or `input` has neither sounds nor definitions of them.
  pub(crate) fn open(input: &Path, roots: &[PathBuf]) -> XrfResult<Self> {
    let root: PathBuf = std::path::absolute(input)?;
    let tree: Self = Self::list(FurtherRootsArgument::open_search(Some(&root), roots)?, Some(&root));

    if tree.recordings.is_empty() && !tree.has_definitions() {
      return Err(XrfError::not_found(format!(
        "No sounds and no definitions of sounds in {}: give the directory that has sounds/ or definitions/sounds/",
        format_path(input)
      )));
    }

    Ok(tree)
  }

  /// Returns the further roots alone, without a checked tree over them, or `None` when there are none.
  pub(crate) fn find_base(&self) -> Option<Self> {
    // The first search path is the checked tree's.
    let (_, roots) = self.search.get_search_paths().split_first()?;

    (!roots.is_empty()).then(|| {
      Self::list(
        XraySearch::new(Arc::clone(self.search.get_vfs())).with_search_paths(roots.iter().cloned()),
        None,
      )
    })
  }

  /// Lists the files of `search`, those of the checked tree by its `root`.
  fn list(search: XraySearch, root: Option<&Path>) -> Self {
    let mut tree: Self = Self {
      recordings: Vec::new(),
      names: BTreeSet::new(),
      places: HashMap::default(),
      search,
    };

    for asset in tree.search.list_files() {
      let name: Option<&str> = SoundPaths::find_name(asset.get_logical_path());
      let is_sound: bool = name.is_some();

      tree.names.extend(name.map(String::from));

      if let Some(root) = root
        && asset.get_root() == Some(root)
        && let Some(path) = asset.to_physical_path()
      {
        tree.places.insert(
          String::from(asset.get_logical_path().as_str()),
          xrf_fs::format_portable_path(path.strip_prefix(root).unwrap_or(&path)),
        );

        if is_sound {
          tree.recordings.push(asset);
        }
      }
    }

    tree
  }

  /// Returns whether the checked tree has a definition file of sounds.
  fn has_definitions(&self) -> bool {
    self.places.keys().any(|it| {
      XrayLogicalPath::is_component_prefix(it, SoundDefinitions::DIRECTORY)
        && XrayLogicalPath::new(it).is_ok_and(|it| it.has_extension(XrayExtension::Ltx))
    })
  }

  /// Returns whether the file `path` of the game is in the checked tree.
  pub(crate) fn has_place(&self, path: &str) -> bool {
    self.places.contains_key(path)
  }

  /// Names the file `path` of the game by its path below the checked tree, or by its whole path in a further root.
  pub(crate) fn format_place(&self, path: &str) -> String {
    self.places.get(path).cloned().unwrap_or_else(|| {
      self.search.find(path).ok().flatten().map_or_else(
        || String::from(path),
        |asset| match asset.to_physical_path() {
          Some(file) => xrf_fs::format_portable_path(file),
          None => format!("{}: {path}", asset.format_container()),
        },
      )
    })
  }

  /// Names the line of a definition by its file, as [`Self::format_place`] does.
  pub(crate) fn locate(&self, location: &DefinitionLocation) -> String {
    format!("{}:{}", self.format_place(&location.file), location.line)
  }
}
