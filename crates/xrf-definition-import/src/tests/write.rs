use std::path::PathBuf;

use xrf_ltx::Ltx;
use xrf_testing::GeneratedTree;

use crate::import::definition_import::DefinitionImport;

#[test]
fn replaces_a_file_already_there_only_when_forced() {
  let root: PathBuf = GeneratedTree::fill(
    "definition-import/written",
    &[("items/consumables.ltx", "[item.bread]\n"), ("notes.txt", "kept")],
  )
  .expect("the tree is written");
  let system: Ltx = Ltx::read_from_str("[bread]\nclass = S_FOOD\nuse_sound = eat\n").expect("the config");
  let import: DefinitionImport = DefinitionImport::read(&system).expect("imported");
  let read = || std::fs::read_to_string(root.join("items/consumables.ltx")).expect("the file");

  assert!(import.write(&root, false).is_err());
  assert_eq!(read(), "[item.bread]\n", "an edited file stays as it is");

  import.write(&root, true).expect("replaced");

  assert_eq!(read(), import.files[0].text);
  assert_eq!(std::fs::read_to_string(root.join("notes.txt")).expect("kept"), "kept");
}
