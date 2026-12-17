//! Pins what `list_items` answers for a tree, and for one with no configs.

use std::path::PathBuf;

use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_item::{Item, ItemIconSource};
use xrf_job::ExecutionRequest;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoot, XrayRoots};

use crate::commands::list_items::items_list_items;
use crate::item::ItemList;
use crate::plugin::ItemsPlugin;

const SYSTEM: &str = "[inventory]\nicon_cell_size = 128\n\
  [wpn_pm]\ninv_grid_x = 1\ninv_grid_y = 2\ninv_grid_width = 2\ninv_grid_height = 1\n\
  [bread]\ninv_grid_x = 0\ninv_grid_y = 0\ninv_grid_width = 1\ninv_grid_height = 1\n";

/// Lists a generated tree of one case's own, holding `files`, as the page would ask for it.
fn list(case: &str, files: &[(&str, &str)]) -> TauriResult<ItemList> {
  let root: PathBuf = GeneratedTree::fill(&format!("items/list/{case}"), files).expect("test tree is creatable");
  let application: App<MockRuntime> = mock_builder()
    .manage(AssetMountState::new())
    .manage(ExecutionState::new(ExecutionRequest::Auto).expect("pool starts"))
    .plugin(ItemsPlugin::init())
    .build(mock_context(noop_assets()))
    .expect("the plugin sets up");

  tauri::async_runtime::block_on(items_list_items(
    XrayRoots::new([XrayRoot::new(root, XrayMountMode::Directory)]),
    application.state(),
    application.state(),
  ))
}

#[test]
fn a_tree_is_listed_with_the_pictures_it_holds_and_the_sheet_of_the_rest() {
  let list: ItemList = list(
    "pictures",
    &[
      ("configs/system.ltx", SYSTEM),
      ("textures/ui/item_icons/wpn_pm.dds", "a picture"),
    ],
  )
  .expect("the tree is listed");
  let [weapon, bread]: &[Item] = list.items.as_slice() else {
    panic!("two items, not {:?}", list.items);
  };

  assert!(matches!(weapon.icon.source, ItemIconSource::Rendered { .. }));
  assert!(matches!(bread.icon.source, ItemIconSource::Sheet { .. }));
  assert_eq!(list.sheet.as_str(), r"textures\ui\ui_icon_equipment.dds");
  assert_eq!(list.cell_size, 128);
}

#[test]
fn a_tree_without_configs_says_which_one_it_lacks() {
  let error: String = list("bare", &[("textures/readme.txt", "")]).expect_err("there is nothing to list");

  assert!(error.contains("system.ltx"), "{error}");
}
