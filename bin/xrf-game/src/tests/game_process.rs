//! Answers the process gives from the build alone.

use xrf_game_definition::DefinitionKinds;
use xrf_game_state::GameDefinitions;
use xrf_testing::GeneratedTree;

use crate::launch::game_launch_answer::GameLaunchAnswer;
use crate::launch::game_tree_options::GameTreeOptions;
use crate::process::game_process::GameProcess;

#[test]
fn exports_the_shaders_under_the_tree_saying_how_many_and_where() {
  let tree: GeneratedTree = GeneratedTree::create("game_process_shaders").expect("a directory");
  let directory = tree.get_root().join("gamedata").join("shaders").join("xrf");
  let mut output: Vec<u8> = Vec::new();

  GameProcess::write_answer(
    &GameLaunchAnswer::ExportShaders {
      directory: None,
      tree: GameTreeOptions {
        root: Some(tree.get_root().to_path_buf()),
        is_caching: true,
      },
    },
    &mut output,
  )
  .expect("the shaders are written");

  let output: String = String::from_utf8(output).expect("the answer is text");

  assert!(
    output.starts_with("Wrote ") && !output.starts_with("Wrote 0 "),
    "{output}"
  );
  assert!(
    output.ends_with(&format!(" shaders to {}\n", directory.display())),
    "{output}"
  );
  assert!(directory.is_dir());
}

#[test]
fn exports_a_schema_file_for_each_kind_of_definition() {
  let tree: GeneratedTree = GeneratedTree::create("game_process_schemas").expect("a directory");
  let directory = tree.get_root().join("schemas");
  let mut output: Vec<u8> = Vec::new();

  GameProcess::write_answer(
    &GameLaunchAnswer::ExportSchemas {
      directory: directory.clone(),
    },
    &mut output,
  )
  .expect("the schemas are written");

  let kinds: DefinitionKinds = GameDefinitions::list_kinds();
  let count: usize = kinds.list().len() + kinds.get_schemas().list_kinds().count();

  assert_eq!(
    String::from_utf8(output).expect("the answer is text"),
    format!("Wrote {count} schema files to {}\n", directory.display())
  );
  assert!(directory.join("weapon.schema.ltx").is_file());
  assert!(directory.join("sound_rule.schema.ltx").is_file());
}
