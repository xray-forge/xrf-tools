use std::borrow::Cow;
use std::path::{Path, PathBuf};

use xrf_archive::ArchiveDataRoot;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_text::XrayEncoding;

use crate::mount::fsgame::FsgameDeclaration;

/// Directory layout an installation declares, in declaration order.
#[derive(Clone, Debug)]
pub struct FsgameFile {
  root: PathBuf,
  declarations: Vec<FsgameDeclaration>,
}

impl FsgameFile {
  /// File names searched for in a directory, in this order.
  ///
  /// `fsgame.ltx` is the name every engine except the Enhanced Editions reads; each Enhanced Edition reads its own.
  pub const FILE_NAMES: [&'static str; 4] = ["fsgame.ltx", "fsgame_cop.ltx", "fsgame_cs.ltx", "fsgame_soc.ltx"];

  /// Alias for the installation directory that anchors resolved paths.
  pub const ROOT_ALIAS: &'static str = "$fs_root$";

  /// Alias of the gamedata directory, which every logical path is relative to.
  pub const DATA_ALIAS: &'static str = "$game_data$";

  /// Finds the fsgame file in a directory, trying [`Self::FILE_NAMES`] in order.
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
      XrfError::invalid(format!(
        "{} holds none of {}",
        format_path(root),
        Self::FILE_NAMES.join(", ")
      ))
    })?;

    Self::read_file(path)
  }

  /// Reads and parses one fsgame file, anchoring `$fs_root$` at the directory holding it.
  ///
  /// The file is decoded as Windows-1251 to preserve Cyrillic descriptions.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read or decoded, or as [`Self::parse`] does.
  pub fn read_file(path: impl AsRef<Path>) -> XrfResult<Self> {
    let path: &Path = path.as_ref();
    let root: &Path = path
      .parent()
      .ok_or_else(|| XrfError::invalid(format!("{} has no parent directory", format_path(path))))?;
    let bytes: Vec<u8> = xrf_fs::read(path)
      .map_err(|error| XrfError::io(format!("failed to read {}: {error}", format_path(path)), error.kind()))?;

    Self::parse(root, &XrayEncoding::WINDOWS_1251.decode(&bytes)?)
  }

  /// Parses the declarations of `contents`, with `$fs_root$` at `root`.
  ///
  /// # Errors
  ///
  /// Returns an error when a line is malformed, an alias repeats (ASCII case ignored), or nothing is declared, as the
  /// engine refuses each of these.
  pub fn parse(root: impl AsRef<Path>, contents: &str) -> XrfResult<Self> {
    let declarations: Vec<FsgameDeclaration> = contents
      .lines()
      .filter(|line| FsgameDeclaration::is_declaration(line))
      .map(FsgameDeclaration::parse)
      .collect::<XrfResult<_>>()?;

    for (index, declaration) in declarations.iter().enumerate() {
      if declarations[..index]
        .iter()
        .any(|earlier| earlier.alias.eq_ignore_ascii_case(&declaration.alias))
      {
        return Err(XrfError::invalid(format!(
          "fsgame declares '{}' twice, and the engine exits on a repeated alias",
          declaration.alias
        )));
      }
    }

    if declarations.is_empty() {
      return Err(XrfError::invalid("fsgame declares no aliases"));
    }

    Ok(Self {
      declarations,
      root: root.as_ref().to_path_buf(),
    })
  }

  /// Returns the installation directory, the value of `$fs_root$`.
  pub fn get_root(&self) -> &Path {
    &self.root
  }

  /// Returns declarations in file order.
  pub fn get_declarations(&self) -> &[FsgameDeclaration] {
    &self.declarations
  }

  /// Finds a declaration by alias, ignoring ASCII case as the engine does.
  pub fn find_declaration(&self, alias: &str) -> Option<&FsgameDeclaration> {
    self.declarations.iter().find(|it| it.alias.eq_ignore_ascii_case(alias))
  }

  /// Resolves an alias to a host path, or returns `None` when its chain is undeclared or cyclic.
  pub fn resolve(&self, alias: &str) -> Option<PathBuf> {
    // The declaration count bounds the loop, so a cycle ends.
    let mut segments: Vec<&str> = Vec::new();
    let mut current: &str = alias;

    for _ in 0..=self.declarations.len() {
      let base: Option<PathBuf> = if current.eq_ignore_ascii_case(Self::ROOT_ALIAS) {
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

  /// Returns the gamedata location below `$fs_root$`, or the engine default when `$game_data$` does not resolve.
  pub fn find_data_root(&self) -> ArchiveDataRoot {
    let Some(data) = self.resolve(Self::DATA_ALIAS) else {
      return ArchiveDataRoot::default();
    };

    Self::find_directory_below(&self.root, &data)
      .map_or_else(ArchiveDataRoot::outside, |directory| ArchiveDataRoot::at(&directory))
  }

  /// Returns `path` relative to `root` as backslash-separated directories, ignoring ASCII case, or `None` when it is
  /// outside `root` or contains `.` or `..`. Paths are split as text, because `Path::components` drops a `.` that the
  /// engine keeps.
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

  /// Returns the directory a root column spells as a path instead of an alias. An absolute path is used as is, and a
  /// relative one is resolved under this file's directory, split on either separator.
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
