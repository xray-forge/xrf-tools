use std::borrow::Cow;
use std::ops::Bound;
use std::path::Path;

use xrf_archive::ArchiveVolumeFormat;
use xrf_collections::BTreeMap;
use xrf_error::XrfResult;

use crate::path::{
  XrayCollisionSite, XrayLogicalPath, XrayPathCollision, is_component_prefix, normalize, normalize_host_relative,
  resolve_host_relative,
};
use crate::source::directory::{DirectoryAssetIndex, IndexedAsset, WalkedDirectory};

/// Index from X-Ray logical paths to the files of one physical directory.
#[derive(Clone, Debug)]
pub(crate) struct XrayAssetIndex {
  directory: DirectoryAssetIndex,
  assets: BTreeMap<String, usize>,
  collisions: Vec<XrayPathCollision>,
  /// Normalized prefixes left out of the index, also for files created later.
  ignored: Vec<String>,
}

impl XrayAssetIndex {
  /// Suffixes that the engine's `ignore_name` drops, matched against the lowercased path.
  const ENGINE_IGNORED_SUFFIXES: [&str; 4] = [".sln", ".pdb", ".ipdb", ".iobj"];

  /// Indexes the files of a directory index by logical path.
  ///
  /// # Errors
  ///
  /// Returns an error when an ignored prefix or an asset path is not a valid X-Ray logical path.
  pub(crate) fn new(directory: DirectoryAssetIndex, ignored: &[String]) -> XrfResult<Self> {
    let ignored: Vec<String> = ignored
      .iter()
      .map(|path| normalize(path).map(Cow::into_owned))
      .collect::<XrfResult<_>>()?;

    let mut found: Vec<(String, usize)> = Vec::new();

    for (index, relative_path) in directory.assets().enumerate() {
      let logical_path = normalize_host_relative(relative_path)?;

      if !Self::is_registered_loose(&logical_path)
        || ignored.iter().any(|prefix| is_component_prefix(&logical_path, prefix))
      {
        continue;
      }

      found.push((logical_path, index));
    }

    // Files of one identity are adjacent in index order, and the first keeps the identity.
    found.sort();

    let mut unreachable: Vec<(usize, usize, String)> = Vec::new();

    found.dedup_by(|(path, index), (kept_path, kept)| {
      let is_collision: bool = path == kept_path;

      if is_collision {
        unreachable.push((*index, *kept, std::mem::take(path)));
      }

      is_collision
    });
    // Reported in walk order.
    unreachable.sort_unstable();

    let collisions: Vec<XrayPathCollision> = unreachable
      .into_iter()
      .map(|(index, kept, logical_path)| XrayPathCollision {
        kept: XrayCollisionSite::Loose(directory.root().join(directory.asset(kept))),
        logical_path: XrayLogicalPath::from_normalized(logical_path),
        unreachable: XrayCollisionSite::Loose(directory.root().join(directory.asset(index))),
      })
      .collect();

    Ok(Self {
      directory,
      assets: BTreeMap::from_iter(found),
      collisions,
      ignored,
    })
  }

  /// Returns whether the engine registers a normalized path as a loose file, as `CLocatorAPI::ProcessOne` decides: not
  /// `.git` or below it ([`WalkedDirectory::GIT_NAME`]), not a name `ignore_name` drops, and not a volume. The
  /// extension starts at the path's last dot, wherever it is, as in `strext`.
  ///
  /// `ignore_name` also lists `Thumbs.db` and `.VC.db`, but compares them with the lowercased path, so they never
  /// match. Both are volumes by extension anyway.
  fn is_registered_loose(logical_path: &str) -> bool {
    let is_ignored: bool = logical_path.split('\\').any(|part| {
      part == WalkedDirectory::GIT_NAME
        || Self::ENGINE_IGNORED_SUFFIXES
          .iter()
          .any(|suffix| part.ends_with(suffix))
    });
    let is_volume: bool = logical_path
      .rsplit_once('.')
      .is_some_and(|(_, extension)| ArchiveVolumeFormat::of_extension(extension).is_some());

    !is_ignored && !is_volume
  }

  /// Returns the normalized prefixes left out of the index.
  pub(crate) fn ignored(&self) -> &[String] {
    &self.ignored
  }

  /// Finds the ignored prefix a normalized path lies under.
  pub(crate) fn find_ignored_prefix(&self, path: &str) -> Option<&str> {
    self
      .ignored
      .iter()
      .find(|prefix| is_component_prefix(path, prefix))
      .map(String::as_str)
  }

  /// Returns this index with the `created` paths added and the `deleted` ones removed, without a new walk.
  ///
  /// # Errors
  ///
  /// Returns an error when a path is not a valid X-Ray logical path.
  pub(crate) fn with_changes(&self, created: &[&str], deleted: &[&str]) -> XrfResult<Self> {
    let mut next: Self = self.clone();

    for path in deleted {
      let logical_path: Cow<'_, str> = normalize(path)?;

      if next.assets.remove(logical_path.as_ref()).is_some() {
        next.promote_unreachable(&logical_path);
      }
    }

    for path in created {
      let logical_path: String = normalize(path)?.into_owned();

      if !Self::is_registered_loose(&logical_path)
        || next.assets.contains_key(&logical_path)
        || next.find_ignored_prefix(&logical_path).is_some()
      {
        continue;
      }

      let index: usize = next.directory.push(resolve_host_relative(&logical_path));

      next.assets.insert(logical_path, index);
    }

    Ok(next)
  }

  /// Gives a deleted identity to the first file that collided with it; the others now collide with that file.
  fn promote_unreachable(&mut self, logical_path: &str) {
    let Some(position) = self
      .collisions
      .iter()
      .position(|collision| collision.logical_path.as_str() == logical_path)
    else {
      return;
    };
    let promoted: XrayPathCollision = self.collisions.remove(position);
    let XrayCollisionSite::Loose(file) = &promoted.unreachable else {
      return;
    };
    let Ok(relative_path) = file.strip_prefix(self.directory.root()).map(Path::to_path_buf) else {
      return;
    };
    let index: usize = self.directory.find_or_push(&relative_path);

    self.assets.insert(logical_path.to_owned(), index);

    for collision in &mut self.collisions {
      if collision.logical_path.as_str() == logical_path {
        collision.kept = promoted.unreachable.clone();
      }
    }
  }

  /// Returns the files no lookup reaches, because another file has their engine identity.
  pub(crate) fn collisions(&self) -> &[XrayPathCollision] {
    &self.collisions
  }

  /// Returns the root containing the indexed files.
  pub(crate) fn root(&self) -> &Path {
    self.directory.root()
  }

  /// Returns whether files may be missing, as [`DirectoryAssetIndex::is_partial`] does.
  pub(crate) fn is_partial(&self) -> bool {
    self.directory.is_partial()
  }

  /// Returns the number of indexed logical paths, fewer than the files walked when some collide.
  pub(crate) fn len(&self) -> usize {
    self.assets.len()
  }

  /// Iterates over indexed assets in normalized logical-path order.
  pub(crate) fn assets(&self) -> impl Iterator<Item = IndexedAsset<'_>> {
    self.assets.iter().map(|(path, index)| self.asset(path, *index))
  }

  /// Iterates over the indexed assets that start with `prefix`, in normalized logical-path order.
  pub(crate) fn assets_starting_with<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = IndexedAsset<'a>> {
    self
      .assets
      .range::<str, _>((Bound::Included(prefix), Bound::Unbounded))
      .take_while(move |(path, _)| path.starts_with(prefix))
      .map(|(path, index)| self.asset(path, *index))
  }

  /// Finds an asset by path, normalizing it first.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is not a valid X-Ray logical path.
  pub(crate) fn find(&self, path: &str) -> XrfResult<Option<IndexedAsset<'_>>> {
    let path = normalize(path)?;

    Ok(
      self
        .assets
        .get_key_value(path.as_ref())
        .map(|(path, index)| self.asset(path, *index)),
    )
  }

  fn asset<'a>(&'a self, logical_path: &'a str, index: usize) -> IndexedAsset<'a> {
    IndexedAsset {
      logical_path,
      relative_path: self.directory.asset(index),
      root: self.directory.root(),
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use super::XrayAssetIndex;
  use crate::path::XrayCollisionSite;
  use crate::source::directory::DirectoryAssetIndex;

  fn colliding() -> XrayAssetIndex {
    XrayAssetIndex::new(
      DirectoryAssetIndex::of(
        "gamedata",
        &["CONFIGS/SYSTEM.LTX", "Configs/System.ltx", "configs/system.ltx"],
      ),
      &[],
    )
    .expect("the paths index")
  }

  #[test]
  fn leaves_out_what_the_engine_never_registers_as_a_loose_file() {
    // `CLocatorAPI::ProcessOne` opens `.db*` and `.xdb*` files as archives, and `ignore_name` drops the build
    // leftovers.
    let index: XrayAssetIndex = XrayAssetIndex::new(
      DirectoryAssetIndex::of(
        "gamedata",
        &[
          "configs/system.ltx",
          "patch.db0",
          "mods/extra.XDB1",
          "bin/xrgame.pdb",
          "bin/xrgame.ipdb",
          "bin/xrgame.iobj",
          "engine.sln",
          "tools.pdb/readme.txt",
          ".git/config",
          ".gitattributes",
        ],
      ),
      &[],
    )
    .expect("the paths index");

    assert!(index.find("configs\\system.ltx").expect("valid path").is_some());
    assert!(
      index.find(".gitattributes").expect("valid path").is_some(),
      "only what git keeps in its own directory is left out"
    );

    for path in [
      "patch.db0",
      "mods\\extra.xdb1",
      "mods\\extra.xrfdb",
      "bin\\xrgame.pdb",
      "bin\\xrgame.ipdb",
      "bin\\xrgame.iobj",
      "engine.sln",
      "tools.pdb\\readme.txt",
      ".git\\config",
    ] {
      assert!(index.find(path).expect("valid path").is_none(), "'{path}'");
    }

    let changed: XrayAssetIndex = index
      .with_changes(&["textures\\new.db2", ".git\\index", "configs\\new.ltx"], &[])
      .expect("the index takes the changes");

    assert!(changed.find("textures\\new.db2").expect("valid path").is_none());
    assert!(changed.find(".git\\index").expect("valid path").is_none());
    assert!(changed.find("configs\\new.ltx").expect("valid path").is_some());
  }

  #[test]
  fn keeps_the_first_walked_file_and_reports_the_rest() {
    let index: XrayAssetIndex = colliding();

    assert_eq!(
      index
        .find("configs\\system.ltx")
        .expect("valid path")
        .map(|asset| asset.relative_path().to_path_buf()),
      Some(PathBuf::from("CONFIGS/SYSTEM.LTX"))
    );
    assert_eq!(index.collisions().len(), 2);
  }

  #[test]
  fn reports_the_files_it_cannot_reach_in_walk_order() {
    let index: XrayAssetIndex = XrayAssetIndex::new(
      DirectoryAssetIndex::of("gamedata", &["A/a.ltx", "A/b.ltx", "a/B.ltx", "a/a.ltx"]),
      &[],
    )
    .expect("the paths index");

    assert_eq!(
      index
        .collisions()
        .iter()
        .map(|collision| (collision.logical_path.as_str(), &collision.unreachable))
        .collect::<Vec<_>>(),
      [
        (
          "a\\b.ltx",
          &XrayCollisionSite::Loose(Path::new("gamedata").join("a/B.ltx"))
        ),
        (
          "a\\a.ltx",
          &XrayCollisionSite::Loose(Path::new("gamedata").join("a/a.ltx"))
        ),
      ]
    );
  }

  #[test]
  fn a_deleted_identity_answers_with_the_file_that_collided_with_it() {
    // The same result as a walk after the delete: the next file wins, and the last collides with it alone.
    let changed: XrayAssetIndex = colliding()
      .with_changes(&[], &["configs\\system.ltx"])
      .expect("the index takes the delete");

    assert_eq!(
      changed
        .find("configs\\system.ltx")
        .expect("valid path")
        .map(|asset| asset.relative_path().to_path_buf()),
      Some(PathBuf::from("Configs/System.ltx")),
      "the identity is still answered, by the file the deleted one hid"
    );
    assert_eq!(changed.len(), 1);
    assert_eq!(changed.collisions().len(), 1);
    assert_eq!(
      changed.collisions()[0].kept,
      XrayCollisionSite::Loose(Path::new("gamedata").join("Configs/System.ltx"))
    );
    assert_eq!(
      changed.collisions()[0].unreachable,
      XrayCollisionSite::Loose(Path::new("gamedata").join("configs/system.ltx"))
    );
  }

  #[test]
  fn a_deleted_identity_nothing_collided_with_is_gone() {
    let index: XrayAssetIndex = XrayAssetIndex::new(
      DirectoryAssetIndex::of("gamedata", &["configs/game.ltx", "configs/system.ltx"]),
      &[],
    )
    .expect("the paths index");
    let changed: XrayAssetIndex = index
      .with_changes(&[], &["configs\\system.ltx"])
      .expect("the index takes the delete");

    assert!(changed.find("configs\\system.ltx").expect("valid path").is_none());
    assert_eq!(changed.len(), 1);
    assert!(changed.collisions().is_empty());
  }
}
