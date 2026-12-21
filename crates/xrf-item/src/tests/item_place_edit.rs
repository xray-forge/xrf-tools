//! What moving items on the sheet writes into their configs, read back from the files it left.

use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_ltx::LtxResolution;
use xrf_ltx_project::{LtxProject, LtxProjectOptions, LtxTreeEditor};
use xrf_math::Rect;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayInputRecord, XrayLogicalPath, XrayMountMode, XrayRoot, XrayRoots, XraySearch, XrayVfsHost};

use crate::icon::{ItemIconSheet, ItemPlaceChange, ItemPlaceEdit};

/// A rifle family sharing one slot through the section they inherit it from, and a pistol whose variant keeps its
/// column and has a row of its own.
const ITEMS: &str = "[base]\r\ninv_grid_x = 1\r\ninv_grid_y = 2\r\ninv_grid_width = 2\r\ninv_grid_height = 1\r\n\
[ak]:base\r\n[ak_up]:ak\r\n\
[pm]\r\ninv_grid_x = 5\r\ninv_grid_y = 2\r\ninv_grid_width = 1\r\ninv_grid_height = 1\r\n\
[pm_red]:pm\r\ninv_grid_y = 3\r\n";

/// Moves `moves`, each a section and the column and row it goes to, in a tree of its own, and answers the file left.
fn save(case: &str, moves: &[(&str, u32, u32)]) -> XrfResult<String> {
  let root: PathBuf = GeneratedTree::fill(
    &format!("item/item_place_edit/{case}"),
    &[("configs/system.ltx", ITEMS)],
  )?;
  let roots: XrayRoots = XrayRoots::new([XrayRoot::new(root.clone(), XrayMountMode::Directory)]);
  let vfs: XrayVfsHost = XrayVfsHost::default();
  let search: XraySearch = vfs.search(&roots)?.with_recording(&XrayInputRecord::new());
  let configs: LtxResolution = LtxProject::open_lean_at_search_opt(&root, &search, None, LtxProjectOptions::default())?
    .resolve_explained(&XrayLogicalPath::new("configs\\system.ltx")?)?;
  let changes: Vec<ItemPlaceChange> = moves
    .iter()
    .map(|(section, x, y)| {
      let read: Rect<u32> =
        ItemIconSheet::read_cells(configs.ltx.section(section).expect("a placed section")).expect("its cells");

      ItemPlaceChange {
        section: String::from(*section),
        read,
        place: Rect::new(*x, *y, read.width, read.height),
      }
    })
    .collect();
  let mut editor: LtxTreeEditor<'_> = LtxTreeEditor::new(&configs, &search)?;

  ItemPlaceEdit::apply(&mut editor, &changes)?;
  vfs.commit(&editor.into_transaction()?)?;

  Ok(xrf_fs::read_to_string(root.join("configs/system.ltx"))?)
}

#[test]
fn moves_a_family_sharing_a_slot_by_the_line_it_inherits() -> XrfResult {
  assert_eq!(
    save("family", &[("base", 3, 4), ("ak", 3, 4), ("ak_up", 3, 4)])?,
    ITEMS.replace("inv_grid_x = 1", "inv_grid_x = 3").replace(
      "inv_grid_y = 2\r\ninv_grid_width = 2",
      "inv_grid_y = 4\r\ninv_grid_width = 2"
    )
  );

  Ok(())
}

#[test]
fn gives_an_item_a_line_of_its_own_where_its_line_places_another() -> XrfResult {
  assert_eq!(
    save("own", &[("pm_red", 7, 3)])?,
    ITEMS.replace(
      "[pm_red]:pm\r\ninv_grid_y = 3\r\n",
      "[pm_red]:pm\r\ninv_grid_y = 3\r\ninv_grid_x = 7\r\n"
    )
  );

  Ok(())
}

#[test]
fn keeps_an_item_not_moving_where_it_lies_when_the_line_it_inherits_moves() -> XrfResult {
  assert_eq!(
    save("pinned", &[("pm", 8, 2)])?,
    ITEMS.replace("inv_grid_x = 5", "inv_grid_x = 8").replace(
      "[pm_red]:pm\r\ninv_grid_y = 3\r\n",
      "[pm_red]:pm\r\ninv_grid_y = 3\r\ninv_grid_x = 5\r\n"
    )
  );

  Ok(())
}

#[test]
fn refuses_an_item_moved_in_its_configs_since_they_were_read() {
  let root: PathBuf = GeneratedTree::fill("item/item_place_edit/stale", &[("configs/system.ltx", ITEMS)])
    .expect("test tree is creatable");
  let roots: XrayRoots = XrayRoots::new([XrayRoot::new(root.clone(), XrayMountMode::Directory)]);
  let vfs: XrayVfsHost = XrayVfsHost::default();
  let search: XraySearch = vfs.search(&roots).expect("the tree searches");
  let configs: LtxResolution = LtxProject::open_lean_at_search_opt(&root, &search, None, LtxProjectOptions::default())
    .and_then(|project| project.resolve_explained(&XrayLogicalPath::new("configs\\system.ltx")?))
    .expect("the configs resolve");
  let mut editor: LtxTreeEditor<'_> = LtxTreeEditor::new(&configs, &search).expect("the configs are explained");
  let change: ItemPlaceChange = ItemPlaceChange {
    section: String::from("pm"),
    read: Rect::new(4, 2, 1, 1),
    place: Rect::new(8, 2, 1, 1),
  };

  assert!(ItemPlaceEdit::apply(&mut editor, &[change]).is_err());
}
