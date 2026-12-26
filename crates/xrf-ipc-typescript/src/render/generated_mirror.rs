use std::io::Error as IoError;
use std::path::{Path, PathBuf};

use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

/// Modules of a mirror by path, either freshly rendered or read back from a committed tree.
#[derive(Debug, Default)]
pub(crate) struct GeneratedMirror {
  /// Module sources by path from the root, joined by `/` on every host, such as `types/xrf-vfs.ts`.
  pub modules: BTreeMap<String, String>,
}

impl GeneratedMirror {
  /// Directory with one module per crate that declares an exported type or constant.
  pub(crate) const TYPES_DIRECTORY: &'static str = "types";

  /// Directory with every plugin's command modules and the merged signatures.
  pub(crate) const COMMANDS_DIRECTORY: &'static str = "commands";

  /// First line of every generated module.
  const HEADER: &'static str = "// Auto-generated rust bindings. Do not edit it manually.\n";

  /// Adds the module `stem` to `directory`, with the header above `body`.
  pub(crate) fn insert(&mut self, directory: &str, stem: &str, body: &str) {
    self
      .modules
      .insert(format!("{directory}/{stem}.ts"), format!("{}\n{body}", Self::HEADER));
  }

  /// Reads the mirror written at `root`.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory or module cannot be read.
  pub(crate) fn read(root: &Path) -> XrfResult<Self> {
    let mut mirror: Self = Self::default();

    for directory in [Self::TYPES_DIRECTORY, Self::COMMANDS_DIRECTORY] {
      for path in Self::list_modules(&root.join(directory))? {
        let source: String = xrf_fs::read_to_string(&path).map_err(|error| Self::describe_io("read", &path, &error))?;
        let file: String = path
          .file_name()
          .map(|file| file.to_string_lossy().into_owned())
          .unwrap_or_default();

        mirror.modules.insert(format!("{directory}/{file}"), source);
      }
    }

    Ok(mirror)
  }

  /// Writes the mirror at `root`, first removing every module in its directories.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be created or cleared, or a module cannot be written.
  pub(crate) fn write(&self, root: &Path) -> XrfResult {
    for directory in [Self::TYPES_DIRECTORY, Self::COMMANDS_DIRECTORY] {
      let directory: PathBuf = root.join(directory);

      xrf_fs::create_dir_all(&directory).map_err(|error| Self::describe_io("create", &directory, &error))?;

      for path in Self::list_modules(&directory)? {
        xrf_fs::remove_file(&path).map_err(|error| Self::describe_io("remove", &path, &error))?;
      }
    }

    for (module, source) in &self.modules {
      let path: PathBuf = root.join(module);

      xrf_fs::write(&path, source).map_err(|error| Self::describe_io("write", &path, &error))?;
    }

    Ok(())
  }

  /// Lists the TypeScript modules in `directory`.
  fn list_modules(directory: &Path) -> XrfResult<Vec<PathBuf>> {
    let mut modules: Vec<PathBuf> = Vec::new();

    for entry in xrf_fs::read_dir(directory).map_err(|error| Self::describe_io("read", directory, &error))? {
      let path: PathBuf = entry
        .map_err(|error| Self::describe_io("read an entry of", directory, &error))?
        .path();

      if path.extension().is_some_and(|extension| extension == "ts") {
        modules.push(path);
      }
    }

    Ok(modules)
  }

  /// Creates an error naming the failed action and its path.
  fn describe_io(action: &str, path: &Path, error: &IoError) -> XrfError {
    XrfError::io(
      format!("Failed to {action} {}: {error}", format_path(path)),
      error.kind(),
    )
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use xrf_error::XrfResult;
  use xrf_testing::GeneratedResources;

  use super::GeneratedMirror;

  #[test]
  fn reads_back_what_it_wrote_in_place_of_an_earlier_mirror() -> XrfResult {
    let root: PathBuf = GeneratedResources::create_dir("generated-mirror")?;
    let mut mirror: GeneratedMirror = GeneratedMirror::default();

    mirror.insert(GeneratedMirror::TYPES_DIRECTORY, "xrf-earlier", "");
    mirror.write(&root)?;
    xrf_fs::write(root.join("types/notes.md"), "kept")?;

    let mut mirror: GeneratedMirror = GeneratedMirror::default();

    mirror.insert(GeneratedMirror::TYPES_DIRECTORY, "xrf-fixture", "export type A = 1;\n");
    mirror.insert(GeneratedMirror::COMMANDS_DIRECTORY, "fixture", "export const b = 2;\n");
    mirror.write(&root)?;

    let read: GeneratedMirror = GeneratedMirror::read(&root)?;

    assert_eq!(read.modules, mirror.modules);
    assert_eq!(
      read.modules.keys().collect::<Vec<&String>>(),
      ["commands/fixture.ts", "types/xrf-fixture.ts"]
    );
    assert_eq!(
      read.modules["types/xrf-fixture.ts"],
      "// Auto-generated rust bindings. Do not edit it manually.\n\nexport type A = 1;\n"
    );
    assert!(root.join("types/notes.md").is_file());

    Ok(())
  }
}
