use std::path::Path;

use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_state::GameDefinitions;
use xrf_testing::GeneratedTree;

use crate::description::game_definition_docs::GameDefinitionDocs;

#[test]
fn writes_an_index_with_an_example_that_loads_and_the_files_it_links() {
  let directory: GeneratedTree = GeneratedTree::create("game_definition_docs").expect("a directory");
  let mut output: Vec<u8> = Vec::new();

  GameDefinitionDocs::write(directory.get_root(), &mut output).expect("written");

  let read = |path: &Path| -> String { xrf_fs::read_to_string(directory.get_root().join(path)).expect("a file") };
  let index: String = read(Path::new("index.md"));

  for kind in GameDefinitions::list_kinds() {
    for path in [format!("{}.md", kind.name), format!("templates/{}.ltx", kind.name)] {
      assert!(index.contains(&format!("]({path})")), "{path}");
      assert!(!read(Path::new(&path)).is_empty(), "{path}");
    }
  }

  let example: &str = index
    .split("```ltx\n")
    .nth(1)
    .and_then(|rest| rest.split("```").next())
    .expect("an example");
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("my_vest.ltx"),
      bytes: example.as_bytes().to_vec(),
    }],
  }]);

  GameDefinitions::read(&mut loader, None);

  assert_eq!(
    loader.finish().iter().map(ToString::to_string).collect::<Vec<String>>(),
    Vec::<String>::new()
  );
}
