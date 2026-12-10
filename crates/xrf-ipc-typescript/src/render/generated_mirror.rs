use std::collections::BTreeMap;
use std::fs;
use std::io::Error as IoError;
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

/// Every module of a mirror, by its path under the mirror's root: what a run renders before it writes any of it, and
/// what a committed mirror is read back as.
#[derive(Debug, Default)]
pub(crate) struct GeneratedMirror {
  /// Path from the root, its parts joined by `/` on every host (`types/xrf-vfs.ts`), to the module's source.
  pub modules: BTreeMap<String, String>,
}

impl GeneratedMirror {
  /// Directory holding one module per crate that declares an exported type or constant.
  pub(crate) const TYPES_DIRECTORY: &'static str = "types";

  /// Directory holding each Tauri plugin's command modules, and the signatures they merge into.
  pub(crate) const COMMANDS_DIRECTORY: &'static str = "commands";

  /// The first line of every generated module.
  const HEADER: &'static str = "// Auto-generated rust bindings. Do not edit it manually.\n";

  /// Adds the module `stem` of `directory`, its `body` under the header every module opens with.
  pub(crate) fn insert(&mut self, directory: &str, stem: &str, body: &str) {
    self
      .modules
      .insert(format!("{directory}/{stem}.ts"), format!("{}\n{body}", Self::HEADER));
  }

  /// Reads the mirror written at `root`.
  ///
  /// # Errors
  ///
  /// When one of its directories or modules cannot be read.
  pub(crate) fn read(root: &Path) -> XrfResult<Self> {
    let mut mirror: Self = Self::default();

    for directory in [Self::TYPES_DIRECTORY, Self::COMMANDS_DIRECTORY] {
      for path in Self::list_modules(&root.join(directory))? {
        let source: String = fs::read_to_string(&path).map_err(|error| Self::describe_io("read", &path, &error))?;
        let file: String = path
          .file_name()
          .map(|file| file.to_string_lossy().into_owned())
          .unwrap_or_default();

        mirror.modules.insert(format!("{directory}/{file}"), source);
      }
    }

    Ok(mirror)
  }

  /// Writes the mirror at `root`, removing every module of its directories first, so what stands there is exactly this
  /// mirror.
  ///
  /// # Errors
  ///
  /// When a directory cannot be made or cleared, or a module cannot be written.
  pub(crate) fn write(&self, root: &Path) -> XrfResult {
    for directory in [Self::TYPES_DIRECTORY, Self::COMMANDS_DIRECTORY] {
      let directory: PathBuf = root.join(directory);

      fs::create_dir_all(&directory).map_err(|error| Self::describe_io("create", &directory, &error))?;

      for path in Self::list_modules(&directory)? {
        fs::remove_file(&path).map_err(|error| Self::describe_io("remove", &path, &error))?;
      }
    }

    for (module, source) in &self.modules {
      let path: PathBuf = root.join(module);

      fs::write(&path, source).map_err(|error| Self::describe_io("write", &path, &error))?;
    }

    Ok(())
  }

  /// The TypeScript modules standing in `directory`.
  fn list_modules(directory: &Path) -> XrfResult<Vec<PathBuf>> {
    let mut modules: Vec<PathBuf> = Vec::new();

    for entry in fs::read_dir(directory).map_err(|error| Self::describe_io("read", directory, &error))? {
      let path: PathBuf = entry
        .map_err(|error| Self::describe_io("read an entry of", directory, &error))?
        .path();

      if path.extension().is_some_and(|extension| extension == "ts") {
        modules.push(path);
      }
    }

    Ok(modules)
  }

  /// A failed filesystem step on the mirror, naming the action and the path it was taken on.
  fn describe_io(action: &str, path: &Path, error: &IoError) -> XrfError {
    XrfError::io(
      format!("Failed to {action} {}: {error}", format_path(path)),
      error.kind(),
    )
  }
}

#[cfg(test)]
mod tests {
  use std::fs;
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
    fs::write(root.join("types/notes.md"), "kept")?;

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
