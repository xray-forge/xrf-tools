//! What the process answers from the build alone, with no run started.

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
