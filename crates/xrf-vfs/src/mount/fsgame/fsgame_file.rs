use std::borrow::Cow;
use std::fs;
use std::path::{Path, PathBuf};

use xrf_archive::ArchiveDataRoot;
use xrf_error::{XrfError, XrfResult};
use xrf_utils::{decode_bytes_to_string, format_path, new_windows1251_encoder};

use crate::mount::fsgame::FsgameDeclaration;

/// One installation's declared directory layout, in declaration order.
#[derive(Clone, Debug)]
pub struct FsgameFile {
  root: PathBuf,
  declarations: Vec<FsgameDeclaration>,
}

impl FsgameFile {
  /// Names an installation declares its layout under, in the order a directory is searched for one.
  ///
  /// `fsgame.ltx` first, which every engine xrf targets reads; then each Enhanced Edition's own name.
  pub const FILE_NAMES: [&'static str; 4] = ["fsgame.ltx", "fsgame_cop.ltx", "fsgame_cs.ltx", "fsgame_soc.ltx"];

  /// Alias for the installation directory that anchors resolved paths.
  pub const ROOT_ALIAS: &'static str = "$fs_root$";

  /// Alias for the gamedata directory, which every logical path is relative to.
  pub const DATA_ALIAS: &'static str = "$game_data$";

  /// The fsgame file a directory declares an installation with, if it holds one.
  pub fn find(directory: impl AsRef<Path>) -> Option<PathBuf> {
    let directory: &Path = directory.as_ref();

    Self::FILE_NAMES
      .iter()
      .map(|name| directory.join(name))
      .find(|path| path.is_file())
  }

  /// Reads and parses the fsgame file of an installation directory.
  ///
  /// # Errors
  ///
  /// Returns an error when the directory holds no fsgame file, or it cannot be read or parsed.
  pub fn read(root: impl AsRef<Path>) -> XrfResult<Self> {
    let root: &Path = root.as_ref();
    let path: PathBuf = Self::find(root).ok_or_else(|| {
      XrfError::new_read_error(format!(
        "{} holds none of {}",
        format_path(root),
        Self::FILE_NAMES.join(", ")
      ))
    })?;

    Self::read_file(path)
  }

  /// Reads and parses one fsgame file, anchoring `$fs_root$` at the directory holding it.
  ///
  /// The file is decoded as Windows-1251 so Cyrillic descriptions are preserved.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or decoded, or contains no valid declarations.
  pub fn read_file(path: impl AsRef<Path>) -> XrfResult<Self> {
    let path: &Path = path.as_ref();
    let root: &Path = path
      .parent()
      .ok_or_else(|| XrfError::new_read_error(format!("{} has no parent directory", format_path(path))))?;
    let bytes: Vec<u8> = fs::read(path)
      .map_err(|error| XrfError::new_read_error(format!("failed to read {}: {error}", format_path(path))))?;

    Self::parse(root, &decode_bytes_to_string(&bytes, new_windows1251_encoder())?)
  }

  /// Parses declarations out of file contents.
  ///
  /// # Errors
  ///
  /// Returns an error when no valid declarations remain.
  pub fn parse(root: impl AsRef<Path>, contents: &str) -> XrfResult<Self> {
    let declarations: Vec<FsgameDeclaration> = contents
      .lines()
      .filter(|line| FsgameDeclaration::is_declaration(line))
      .filter_map(|line| {
        FsgameDeclaration::parse(line)
          .inspect_err(|error| log::warn!("Skipping fsgame line: {error}"))
          .ok()
      })
      .collect();

    if declarations.is_empty() {
      return Err(XrfError::new_invalid_error("fsgame declares no aliases"));
    }

    Ok(Self {
      declarations,
      root: root.as_ref().to_path_buf(),
    })
  }

  /// Returns the installation directory represented by `$fs_root$`.
  pub fn get_root(&self) -> &Path {
    &self.root
  }

  /// Returns declarations in file order.
  pub fn get_declarations(&self) -> &[FsgameDeclaration] {
    &self.declarations
  }

  /// Finds an alias by its exact spelling.
  pub fn find_declaration(&self, alias: &str) -> Option<&FsgameDeclaration> {
    self.declarations.iter().find(|it| it.alias == alias)
  }

  /// Resolves one alias, or returns `None` when its chain is undeclared or cyclic.
  pub fn resolve(&self, alias: &str) -> Option<PathBuf> {
    // Bounded by the declaration count, so a cycle terminates instead of recursing forever.
    let mut segments: Vec<&str> = Vec::new();
    let mut current: &str = alias;

    for _ in 0..=self.declarations.len() {
      let base: Option<PathBuf> = if current == Self::ROOT_ALIAS {
        Some(self.root.clone())
      } else {
        self.to_declared_root(current)
      };

      if let Some(mut path) = base {
        for segment in segments.iter().rev() {
          path.push(segment);
        }

        return Some(path);
      }

      let declaration: &FsgameDeclaration = self.find_declaration(current)?;

      if let Some(addition) = declaration.get_addition_segment() {
        segments.push(addition);
      }

      current = &declaration.root_alias;
    }

    None
  }

  /// Where this installation keeps its gamedata under `$fs_root$`, or the engine's default where it declares no
  /// `$game_data$`.
  pub fn find_data_root(&self) -> ArchiveDataRoot {
    let Some(data) = self.resolve(Self::DATA_ALIAS) else {
      return ArchiveDataRoot::default();
    };

    Self::find_directory_below(&self.root, &data)
      .map_or_else(ArchiveDataRoot::outside, |directory| ArchiveDataRoot::at(&directory))
  }

  /// `path` relative to `root`, directories compared without case, as backslash-separated directories; `None` where it
  /// does not lie below `root` or names a `.` or `..`.
  ///
  /// Both are split as text on either separator: `Path::components` drops a `.` inside a path wherever `\` separates,
  /// while the engine keeps it in the joined text, so no lookup reaches what registers below such a path.
  fn find_directory_below(root: &Path, path: &Path) -> Option<String> {
    let root: Cow<'_, str> = root.to_string_lossy();
    let path: Cow<'_, str> = path.to_string_lossy();
    let mut pieces = path.split(['\\', '/']).filter(|piece| !piece.is_empty());

    for expected in root.split(['\\', '/']).filter(|piece| !piece.is_empty()) {
      if !pieces.next()?.eq_ignore_ascii_case(expected) {
        return None;
      }
    }

    let mut directories: Vec<&str> = Vec::new();

    for piece in pieces {
      match piece {
        "." | ".." => return None,
        directory => directories.push(directory),
      }
    }

    Some(directories.join("\\"))
  }

  /// The directory a root column names when it spells a path rather than an alias: an absolute one as it is, a relative
  /// one under this file's directory, split on either separator so a Windows-authored file resolves on any host.
  fn to_declared_root(&self, root: &str) -> Option<PathBuf> {
    if root.starts_with('$') {
      return None;
    }

    let path: &Path = Path::new(root);

    if path.is_absolute() {
      return Some(path.to_path_buf());
    }

    if root.starts_with(['\\', '/']) {
      return None;
    }

    let mut resolved: PathBuf = self.root.clone();

    for segment in root.split(['\\', '/']).filter(|segment| !matches!(*segment, "" | ".")) {
      resolved.push(segment);
    }

    Some(resolved)
  }
}
