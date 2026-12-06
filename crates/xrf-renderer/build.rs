use std::path::{Path, PathBuf};
use std::{env, fs};

/// Git LFS pointer files start with this line; one in `assets/` would compile in a pointer instead of the picture.
const LFS_POINTER: &[u8] = b"version https://git-lfs";

/// Lists every WGSL module under `shaders/` and every file under `assets/` for the renderer to embed, each named by its
/// path there (a module without its extension), so a file is added by its file alone.
fn main() {
  let manifest: PathBuf = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("Cargo sets the manifest's directory"));
  let out: PathBuf = PathBuf::from(env::var("OUT_DIR").expect("Cargo sets OUT_DIR"));

  // A directory is watched whole: a file added, changed or removed lists them again.
  println!("cargo::rerun-if-changed=shaders");
  println!("cargo::rerun-if-changed=assets");

  write_shader_modules(&manifest.join("shaders"), &out);
  write_assets(&manifest.join("assets"), &out);
}

fn write_shader_modules(root: &Path, out: &Path) {
  let mut files: Vec<PathBuf> = Vec::new();

  list_files(root, &mut files);

  let mut modules: Vec<String> = files
    .iter()
    .filter(|path| path.extension().is_some_and(|extension| extension == "wgsl"))
    .map(|path| name_relative(root, &path.with_extension("")))
    .collect();

  modules.sort();

  let entries: String = modules
    .iter()
    .map(|name| {
      format!("  ({name:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/shaders/{name}.wgsl\"))),\n")
    })
    .collect();

  fs::write(out.join("shader_modules.rs"), format!("&[\n{entries}]\n")).expect("the shader list is written");
}

fn write_assets(root: &Path, out: &Path) {
  let mut files: Vec<PathBuf> = Vec::new();

  list_files(root, &mut files);

  for file in &files {
    let bytes: Vec<u8> = fs::read(file).expect("an asset is readable");

    assert!(
      !bytes.starts_with(LFS_POINTER),
      "'{}' is a Git LFS pointer: run `git lfs pull` before building",
      file.display()
    );
  }

  let mut names: Vec<String> = files.iter().map(|path| name_relative(root, path)).collect();

  names.sort();

  let entries: String = names
    .iter()
    .map(|name| format!("  ({name:?}, include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/assets/{name}\"))),\n"))
    .collect();

  fs::write(out.join("render_assets.rs"), format!("&[\n{entries}]\n")).expect("the asset list is written");
}

/// Adds every file under `directory` to `files`.
fn list_files(directory: &Path, files: &mut Vec<PathBuf>) {
  let entries = fs::read_dir(directory).expect("an embedded directory is readable");

  for entry in entries {
    let path: PathBuf = entry.expect("an embedded directory entry is readable").path();

    if path.is_dir() {
      list_files(&path, files);
    } else {
      files.push(path);
    }
  }
}

/// Names `path` by its path from `root`, joined by `/`.
fn name_relative(root: &Path, path: &Path) -> String {
  let parts: Vec<String> = path
    .strip_prefix(root)
    .expect("a file lies under its root")
    .components()
    .map(|part| part.as_os_str().to_string_lossy().into_owned())
    .collect();

  parts.join("/")
}
