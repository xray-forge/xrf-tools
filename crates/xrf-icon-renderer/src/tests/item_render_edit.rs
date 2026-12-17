//! What saving an item's render writes into its configs, read back from the files it left.

use std::path::PathBuf;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_item::{Item, ItemList};
use xrf_ltx::{LtxResolution, LtxStandardDialect};
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XrayRoot, XrayRoots, XraySearch, XrayVfsHost};

use crate::items::ItemRenderEdit;
use crate::settings::{IconPreset, IconRenderConfig, IconView, ModelRest};

const CELLS: &str = "inv_grid_x = 0\r\ninv_grid_y = 0\r\ninv_grid_width = 1\r\ninv_grid_height = 1\r\n";

/// A tree of configs one case writes into.
struct Configs {
  root: PathBuf,
  vfs: XrayVfsHost,
  roots: XrayRoots,
}

impl Configs {
  fn new(case: &str, system: &str, icons: &str) -> Self {
    let root: PathBuf = GeneratedTree::fill(
      &format!("icon_renderer/item_render_edit/{case}"),
      &[
        (
          "configs/system.ltx",
          format!("#include \"icons.ltx\"\r\n{system}").as_str(),
        ),
        ("configs/icons.ltx", icons),
      ],
    )
    .expect("test tree is creatable");

    Self {
      roots: XrayRoots::new([XrayRoot::new(root.clone(), XrayMountMode::Directory)]),
      root,
      vfs: XrayVfsHost::default(),
    }
  }

  fn resolve(&self) -> (XraySearch, LtxResolution) {
    let search: XraySearch = self.vfs.search(&self.roots).expect("the tree opens");
    let configs: LtxResolution =
      ItemList::explain_configs(&search, &self.root, Arc::new(LtxStandardDialect)).expect("the configs resolve");

    (search, configs)
  }

  /// Saves `render` for `item` and answers the section and the file it went to.
  fn save(&self, item: &str, render: &IconRenderConfig) -> XrfResult<(String, XrayLogicalPath)> {
    let (search, configs) = self.resolve();
    let edit: ItemRenderEdit = ItemRenderEdit::plan(&configs, &search, item, render)?;

    self.vfs.commit(&edit.transaction)?;

    Ok((edit.section, edit.path))
  }

  fn read(&self, item: &str) -> IconRenderConfig {
    let (search, configs) = self.resolve();
    let list: ItemList = ItemList::of_configs(&configs.ltx, &search).expect("the items read");
    let item: &Item = list.require(item).expect("the item is there");

    IconRenderConfig::read_item(&configs.ltx, item, &|_| ModelRest::default())
      .expect("its section reads")
      .expect("it is drawn")
  }

  fn read_file(&self, name: &str) -> String {
    xrf_fs::read_to_string(self.root.join("configs").join(name)).expect("the file reads")
  }
}

fn warm() -> IconRenderConfig {
  IconRenderConfig {
    look: IconPreset::Warm.get_look(),
    hidden_bones: vec![String::from("lid")],
    ..IconRenderConfig::from(IconView::BLADE)
  }
}

#[test]
fn an_item_is_given_a_section_of_its_own_which_those_inheriting_from_it_follow() {
  let system: String = format!("[bread]\r\n{CELLS}; stale\r\n\r\n[bread_old]:bread\r\ncost = 1 ; cheap\r\n");
  let configs: Configs = Configs::new("new", &system, "; none\r\n");

  let (section, path) = configs.save("bread", &warm()).expect("the render is saved");

  assert_eq!((section.as_str(), path.as_str()), ("icon_bread", "configs\\system.ltx"));
  assert_eq!(configs.read("bread"), warm());
  assert_eq!(configs.read("bread_old"), warm());
  assert!(configs.read_file("system.ltx").starts_with(&format!(
    "#include \"icons.ltx\"\r\n{}\r\n[icon_bread]\r\nhide_bones = lid\r\n",
    system.replace("; stale", "inv_icon_render = icon_bread\r\n; stale")
  )));
  assert_eq!(configs.read_file("icons.ltx"), "; none\r\n");

  // The second save changes the section the first made, which is the item's still.
  let turned: IconRenderConfig = IconRenderConfig::from(IconView::SMALL);

  assert_eq!(configs.save("bread", &turned).expect("saved again").0, "icon_bread");
  assert_eq!(configs.read("bread"), turned);
}

#[test]
fn a_section_drawing_others_is_left_to_them_and_one_drawing_the_item_alone_is_changed_where_it_is() {
  let item = |name: &str, render: &str| format!("[{name}]\r\n{CELLS}inv_icon_render = {render}\r\n");
  let configs: Configs = Configs::new(
    "named",
    &[
      item("bread", "icon_food"),
      item("vodka", "icon_food"),
      item("medkit", "icon_box"),
    ]
    .concat(),
    "[icon_food]\r\nyaw = 10\r\n\r\n[icon_box] ; the box\r\nyaw = 20 ; from the side\r\nrim_angle = 3\r\n",
  );
  let vodka: IconRenderConfig = configs.read("vodka");

  assert_eq!(configs.save("bread", &warm()).expect("saved").0, "icon_bread");
  assert_eq!(configs.read("bread"), warm());
  assert_eq!(configs.read("vodka"), vodka);

  let (section, path) = configs.save("medkit", &warm()).expect("saved");

  assert_eq!((section.as_str(), path.as_str()), ("icon_box", "configs\\icons.ltx"));
  assert_eq!(configs.read("medkit"), warm());
  assert!(
    configs
      .read_file("icons.ltx")
      .contains("[icon_box] ; the box\r\nyaw = ")
  );
  assert!(configs.read_file("icons.ltx").contains(" ; from the side\r\n"));
  assert!(!configs.read_file("icons.ltx").contains("rim_angle"));
}

#[test]
fn names_spelled_in_another_case_are_the_same_sections() {
  let item = |header: &str, render: &str| format!("[{header}]\r\n{CELLS}inv_icon_render = {render}\r\n");
  let configs: Configs = Configs::new(
    "case",
    &[
      item("bread", "Icon_Food"),
      item("vodka", "icon_food"),
      item("medkit", "Icon_Box"),
      String::from("[medkit_old]:MedKit\r\ncost = 1\r\n"),
    ]
    .concat(),
    "[icon_food]\r\nyaw = 10\r\n\r\n[ICON_BOX]\r\nyaw = 20\r\n",
  );
  let vodka: IconRenderConfig = configs.read("vodka");

  assert_eq!(configs.save("bread", &warm()).expect("saved").0, "icon_bread");
  assert_eq!(configs.read("vodka"), vodka);
  assert_eq!(configs.save("medkit", &warm()).expect("saved").0, "icon_box");
  assert_eq!(configs.read("medkit_old"), warm());
}

#[test]
fn a_section_of_something_else_under_the_name_is_not_overwritten() {
  let configs: Configs = Configs::new(
    "taken",
    &format!("[bread]\r\n{CELLS}"),
    "[icon_bread]\r\ntexture = ui\\bread\r\n",
  );
  let refused: String = configs
    .save("bread", &warm())
    .expect_err("the section is another's")
    .to_string();

  assert!(refused.contains("icon_bread"), "{refused}");
  assert!(configs.save("vodka", &warm()).is_err(), "there is no such item");
}
