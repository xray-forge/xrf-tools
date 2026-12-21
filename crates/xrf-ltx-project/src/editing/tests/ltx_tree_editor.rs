//! What an edit of a resolved tree commits, and when it is refused.

use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_ltx::LtxResolution;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayInputRecord, XrayLogicalPath, XrayMountMode, XrayRoot, XrayRoots, XraySearch, XrayVfsHost};

use crate::editing::LtxTreeEditor;
use crate::project::{LtxProject, LtxProjectOptions};

const SYSTEM: &str = "#include \"items.ltx\"\r\n[bread]\r\ncost = 1 ; cheap\r\n";
const ITEMS: &str = "[vodka]\r\ncost = 2\r\n";

struct Tree {
  root: PathBuf,
  vfs: XrayVfsHost,
  roots: XrayRoots,
}

impl Tree {
  fn new(case: &str) -> Self {
    let root: PathBuf = GeneratedTree::fill(
      &format!("ltx_tree_editor/{case}"),
      &[("configs/system.ltx", SYSTEM), ("configs/items.ltx", ITEMS)],
    )
    .expect("test tree is creatable");

    Self {
      roots: XrayRoots::new([XrayRoot::new(root.clone(), XrayMountMode::Directory)]),
      root,
      vfs: XrayVfsHost::default(),
    }
  }

  /// Edits the tree by `change`, runs `meanwhile`, and then commits.
  fn edit(&self, change: impl FnOnce(&mut LtxTreeEditor<'_>) -> XrfResult, meanwhile: impl FnOnce(&Self)) -> XrfResult {
    let search: XraySearch = self.vfs.search(&self.roots)?.with_recording(&XrayInputRecord::new());
    let configs: LtxResolution = self.resolve(&search)?;
    let mut editor: LtxTreeEditor<'_> = LtxTreeEditor::new(&configs, &search)?;

    change(&mut editor)?;
    meanwhile(self);

    self.vfs.commit(&editor.into_transaction()?).map(|_| ())
  }

  fn resolve(&self, search: &XraySearch) -> XrfResult<LtxResolution> {
    LtxProject::open_lean_at_search_opt(&self.root, search, None, LtxProjectOptions::default())?
      .resolve_explained(&XrayLogicalPath::new("configs\\system.ltx")?)
  }

  fn read(&self, file: &str) -> String {
    xrf_fs::read_to_string(self.root.join("configs").join(file)).expect("the file reads")
  }
}

fn raise_both(editor: &mut LtxTreeEditor<'_>) -> XrfResult {
  editor.set("bread", "cost", "10")?;
  editor.set("vodka", "cost", "20")?;
  editor.set_section("icon_bread", "bread", &[(String::from("yaw"), String::from("1"))])
}

#[test]
fn each_section_is_changed_in_the_file_declaring_it_and_a_new_one_beside_another() {
  let tree: Tree = Tree::new("each");

  tree.edit(raise_both, |_| {}).expect("it commits");

  assert_eq!(
    tree.read("system.ltx"),
    "#include \"items.ltx\"\r\n[bread]\r\ncost = 10 ; cheap\r\n\r\n[icon_bread]\r\nyaw = 1\r\n"
  );
  assert_eq!(tree.read("items.ltx"), "[vodka]\r\ncost = 20\r\n");
}

#[test]
fn a_file_that_reads_as_it_did_is_left_alone() -> XrfResult {
  let tree: Tree = Tree::new("same");
  let search: XraySearch = tree.vfs.search(&tree.roots)?;
  let configs: LtxResolution = tree.resolve(&search)?;
  let mut editor: LtxTreeEditor<'_> = LtxTreeEditor::new(&configs, &search)?;

  editor.set("bread", "cost", "10")?;
  editor.set("vodka", "cost", "2")?;

  assert_eq!(
    editor.list_files().map(XrayLogicalPath::as_str).collect::<Vec<_>>(),
    ["configs\\system.ltx"]
  );

  Ok(())
}

#[test]
fn nothing_is_written_where_one_of_them_was_changed_since_it_was_read() {
  let tree: Tree = Tree::new("moved");
  let refused = tree.edit(raise_both, |tree| {
    tree
      .edit(|editor| editor.set("vodka", "cost", "3"), |_| {})
      .expect("another edit commits");
  });

  assert!(refused.is_err());
  assert_eq!(tree.read("system.ltx"), SYSTEM);
  assert_eq!(tree.read("items.ltx"), "[vodka]\r\ncost = 3\r\n");
}

#[test]
fn a_section_no_file_declares_is_refused() {
  assert!(
    Tree::new("unknown")
      .edit(|editor| editor.set("medkit", "cost", "1"), |_| {})
      .is_err()
  );
}

#[test]
fn a_section_added_is_there_to_change_and_added_once() {
  let tree: Tree = Tree::new("added");

  tree
    .edit(
      |editor| {
        editor.set_section("icon_bread", "bread", &[(String::from("yaw"), String::from("1"))])?;
        editor.set("Icon_Bread", "pitch", "2")?;
        editor.set_section("icon_bread", "vodka", &[(String::from("yaw"), String::from("3"))])?;
        editor.set_section("icon_vodka", "icon_bread", &[])
      },
      |_| {},
    )
    .expect("it commits");

  assert_eq!(
    tree.read("system.ltx"),
    format!("{SYSTEM}\r\n[icon_bread]\r\nyaw = 3\r\n\r\n[icon_vodka]\r\n")
  );
  assert_eq!(tree.read("items.ltx"), ITEMS);
}

#[test]
fn configs_not_saying_where_a_field_comes_from_are_refused() -> XrfResult {
  let tree: Tree = Tree::new("unexplained");
  let search: XraySearch = tree.vfs.search(&tree.roots)?;
  let configs: LtxResolution = LtxResolution::new_plain(tree.resolve(&search)?.ltx);

  assert!(LtxTreeEditor::new(&configs, &search).is_err());

  Ok(())
}
