use std::path::Path;

use crate::tests::layers::module_layers::ModuleLayers;
use crate::tests::layers::module_use::ModuleUse;
use crate::tests::layers::source_file::SourceFile;

const LAYERS: ModuleLayers = ModuleLayers {
  order: &["device", "scene", "window"],
};

/// Every allowed kind of use, with nothing else.
fn list_files() -> Vec<SourceFile> {
  vec![
    SourceFile::new("device/buffer.rs", "use crate::device::queue::Queue;"),
    SourceFile::new("scene/level.rs", "use crate::device::Device;"),
    SourceFile::new("scene/mod.rs", "mod level;"),
    SourceFile::new(
      "window.rs",
      "use crate::device::Device;\nuse crate::scene::level::Level;",
    ),
  ]
}

fn list_problems_with(path: &str, source: &str) -> Vec<String> {
  let mut files: Vec<SourceFile> = list_files();

  files.push(SourceFile::new(path, source));

  LAYERS.list_problems(&files)
}

#[test]
fn keeps_the_renderers_modules_in_their_order() {
  let crates: &Path = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."));

  for (name, layers) in ModuleLayers::RENDERER {
    let problems: Vec<String> = layers.list_problems(&SourceFile::list_crate(&crates.join(name).join("src")));

    assert!(
      problems.is_empty(),
      "Modules of crates/{name}/src/ leave their order, which is in {}/src/tests/layers/renderer_layers.rs:\n{}",
      env!("CARGO_MANIFEST_DIR"),
      problems.join("\n")
    );
  }
}

#[test]
fn takes_every_use_the_order_allows() {
  assert_eq!(LAYERS.list_problems(&list_files()), Vec::<String>::new());
}

#[test]
fn refuses_a_use_of_a_module_above() {
  assert_eq!(
    list_problems_with(
      "device/draw/pass.rs",
      "use crate::device::Device;\n\nfn draw(level: &crate::scene::Level, window: &crate::window::Window) {}",
    ),
    [
      "device/draw/pass.rs:3 uses scene, a layer above device: move the code to its layer, or pass in what it needs.",
      "device/draw/pass.rs:3 uses window, a layer above device: move the code to its layer, or pass in what it needs.",
    ]
  );
}

#[test]
fn refuses_a_module_without_a_place() {
  assert_eq!(
    list_problems_with("sound/voice.rs", "use crate::window::Window;"),
    ["sound/voice.rs: sound has no place in the order: add it."]
  );
  assert_eq!(
    list_problems_with("scene/model.rs", "use crate::sound::Voice;"),
    ["scene/model.rs:1 uses sound, which has no place in the order."]
  );
}

#[test]
fn refuses_a_path_that_hides_its_module() {
  for path in ["crate::{scene::Level, window::Window}", "super::super::scene::Level"] {
    assert_eq!(
      list_problems_with("device/pass.rs", &format!("use {path};")),
      ["device/pass.rs:1 hides the module it uses: write each path in full from `crate::`."]
    );
  }
}

#[test]
fn refuses_a_module_of_the_order_that_is_gone() {
  let mut files: Vec<SourceFile> = list_files();

  files.retain(|it| it.get_module() != "device");
  assert_eq!(
    LAYERS.list_problems(&files),
    ["device is in the order, but the crate has no such module: remove it."]
  );
}

#[test]
fn reads_paths_in_code_alone() {
  let file: SourceFile = SourceFile::new(
    "scene/level.rs",
    "/// See crate::window.\nuse other_crate::window;\nlet it = crate::device::get(); // crate::window",
  );

  assert_eq!(
    file.uses,
    [ModuleUse {
      module: String::from("device"),
      line: 3,
    }]
  );
}
