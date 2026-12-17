//! Pins what `read_icon` answers for an item of a tree, and that what is written or saved of it reads back.

use std::path::PathBuf;

use tauri::test::{MockRuntime, mock_builder, mock_context, noop_assets};
use tauri::{App, Manager};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_icon_renderer::{IconPreset, IconRenderConfig, IconView, ItemIconSettings};
use xrf_job::ExecutionRequest;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoot, XrayRoots};

use crate::commands::read_icon::items_read_icon;
use crate::commands::save_icon_render::items_save_icon_render;
use crate::commands::write_icon_section::items_write_icon_section;
use crate::icon::SavedIconRender;
use crate::request::ItemRequest;

const CELLS: &str = "inv_grid_x = 0\ninv_grid_y = 0\ninv_grid_width = 1\ninv_grid_height = 1\n";

/// A tree of one case's own, whose configs end in `render`.
fn fill(case: &str, render: &str) -> XrayRoots {
  let system: String = format!(
    "[bread]\nclass = II_FOOD\n{CELLS}[medkit]\nclass = II_MEDKI\ninv_icon_render = icon_medkit\n{CELLS}{render}"
  );
  let root: PathBuf = GeneratedTree::fill(
    &format!("items/icon_render/{case}"),
    &[("configs/system.ltx", system.as_str())],
  )
  .expect("test tree is creatable");

  XrayRoots::new([XrayRoot::new(root, XrayMountMode::Directory)])
}

fn build() -> App<MockRuntime> {
  mock_builder()
    .manage(AssetMountState::new())
    .manage(ExecutionState::new(ExecutionRequest::Auto).expect("pool starts"))
    .build(mock_context(noop_assets()))
    .expect("the application builds")
}

fn read_item(roots: XrayRoots, section: &str) -> TauriResult<ItemIconSettings> {
  let application: App<MockRuntime> = build();

  tauri::async_runtime::block_on(items_read_icon(
    ItemRequest {
      roots,
      is_dltx: false,
      section: String::from(section),
    },
    application.state(),
    application.state(),
  ))
}

/// How the item `section` is drawn in a tree of one case's own, whose configs end in `render`.
fn read(case: &str, section: &str, render: &str) -> TauriResult<IconRenderConfig> {
  read_item(fill(case, render), section).map(|settings| settings.configured)
}

#[test]
fn an_item_is_drawn_as_its_section_says_or_as_its_category_and_the_section_written_reads_back() {
  let medkit: IconRenderConfig =
    read("section", "medkit", "[icon_medkit]\nlook = warm\nyaw = 12\n").expect("the section reads");

  assert_eq!(medkit.view.yaw, 12.0);
  assert_eq!(medkit.look, IconPreset::Warm.get_look());

  let written: String = items_write_icon_section(String::from("icon_medkit"), medkit.clone());

  assert_eq!(read("written", "medkit", &written), Ok(medkit));
  assert_eq!(
    read("category", "bread", "[icon_medkit]\n"),
    Ok(IconRenderConfig::from(IconView::SMALL))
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

#[test]
fn what_is_saved_reads_back_and_a_dltx_tree_is_refused() {
  let roots: XrayRoots = fill("saved", "[icon_medkit]\nlook = warm\n");
  let application: App<MockRuntime> = build();
  let save = |is_dltx: bool, render: IconRenderConfig| {
    tauri::async_runtime::block_on(items_save_icon_render(
      ItemRequest {
        roots: roots.clone(),
        is_dltx,
        section: String::from("bread"),
      },
      render,
      application.state(),
      application.state(),
    ))
  };
  let blade: IconRenderConfig = IconRenderConfig::from(IconView::BLADE);
  let saved: SavedIconRender = save(false, blade.clone()).expect("it is saved");

  assert_eq!(saved.section, "icon_bread");
  assert_eq!(saved.path.as_str(), "configs\\system.ltx");

  let settings: ItemIconSettings = read_item(roots.clone(), "bread").expect("it reads");

  assert_eq!(settings.configured, blade);
  assert_eq!(settings.standard, IconRenderConfig::from(IconView::SMALL));
  assert!(save(true, blade).is_err());
}
