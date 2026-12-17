//! Pins what `read_icon_render` answers for an item of a tree, and that `write_icon_section` writes it back.

use std::path::PathBuf;

use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_icon_renderer::{IconPreset, IconRenderConfig};
use xrf_item::ItemCategory;
use xrf_job::ExecutionRequest;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoot, XrayRoots};

use crate::commands::read_icon_render::visuals_read_icon_render;
use crate::commands::write_icon_section::visuals_write_icon_section;

const CELLS: &str = "inv_grid_x = 0\ninv_grid_y = 0\ninv_grid_width = 1\ninv_grid_height = 1\n";

/// Reads how the item `section` is drawn in a tree of one case's own, whose configs end in `render`.
fn read(case: &str, section: &str, render: &str) -> TauriResult<IconRenderConfig> {
  let system: String = format!(
    "[bread]\nclass = II_FOOD\n{CELLS}[medkit]\nclass = II_MEDKI\ninv_icon_render = icon_medkit\n{CELLS}{render}"
  );
  let root: PathBuf = GeneratedTree::fill(
    &format!("visuals/icon_render/{case}"),
    &[("configs/system.ltx", system.as_str())],
  )
  .expect("test tree is creatable");
  let application: App<MockRuntime> = mock_builder()
    .manage(AssetMountState::new())
    .manage(ExecutionState::new(ExecutionRequest::Auto).expect("pool starts"))
    .build(mock_context(noop_assets()))
    .expect("the application builds");

  tauri::async_runtime::block_on(visuals_read_icon_render(
    XrayRoots::new([XrayRoot::new(root, XrayMountMode::Directory)]),
    String::from(section),
    application.state(),
    application.state(),
  ))
}

#[test]
fn an_item_is_drawn_as_its_section_says_or_as_its_category_and_the_section_written_reads_back() {
  let medkit: IconRenderConfig =
    read("section", "medkit", "[icon_medkit]\nlook = warm\nyaw = 12\n").expect("the section reads");

  assert_eq!(medkit.view.yaw, 12.0);
  assert_eq!(medkit.look, IconPreset::Warm.get_look());

  let written: String = visuals_write_icon_section(String::from("icon_medkit"), medkit.clone());

  assert_eq!(read("written", "medkit", &written), Ok(medkit));
  assert_eq!(
    read("category", "bread", "[icon_medkit]\n"),
    Ok(IconRenderConfig::of_category(ItemCategory::Food))
  );
}

#[test]
fn an_item_unknown_or_drawn_by_what_is_wrong_is_refused_by_name() {
  assert!(
    read("unknown", "vodka", "[icon_medkit]\n")
      .expect_err("no such item")
      .contains("vodka")
  );
  assert!(
    read("wrong", "medkit", "[icon_medkit]\nyaww = 1\n")
      .expect_err("no such key")
      .contains("icon_medkit")
  );
}
