//! What saving an item's render writes into its configs, read back from the files it left.

use std::path::PathBuf;
use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_item::{Item, ItemIconRender};
use xrf_ltx::LtxStandardDialect;
use xrf_ltx_project::LtxTreeEditor;
use xrf_testing::GeneratedTree;
use xrf_vfs::{XrayMountMode, XrayRoot, XrayRoots, XrayVfsHost};

use crate::items::{ItemIconSettings, ItemRenderChange, ItemRenderEdit, ItemRenders, ItemTree};
use crate::scene::ModelFiles;
use crate::settings::{IconPreset, IconQuality, IconRenderConfig, IconView};

const CELLS: &str = "inv_grid_x = 0\r\ninv_grid_y = 0\r\ninv_grid_width = 1\r\ninv_grid_height = 1\r\n";

/// A tree of configs one case writes into.
struct Configs {
  root: PathBuf,
  vfs: Arc<XrayVfsHost>,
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
      vfs: Arc::new(XrayVfsHost::default()),
    }
  }

  fn open(&self) -> ItemTree {
    ItemTree::read(
      ModelFiles::open(Arc::clone(&self.vfs), self.roots.clone()).expect("the tree opens"),
      Arc::new(LtxStandardDialect),
    )
    .expect("the configs resolve")
  }

  /// Saves every item of `renders` as it says in place of what the configs say now, and answers the files written.
  fn save(&self, renders: &[(&str, &IconRenderConfig)]) -> XrfResult<Vec<String>> {
    let tree: ItemTree = self.open();
    let changes: Vec<ItemRenderChange> = renders
      .iter()
      .map(|(item, render)| {
        Ok(ItemRenderChange {
          section: String::from(*item),
          read: tree.read_icon(item)?.configured,
          render: (*render).clone(),
        })
      })
      .collect::<XrfResult<_>>()?;

    self.save_read(&tree, &changes)
  }

  /// Saves `changes` into `tree`.
  fn save_read(&self, tree: &ItemTree, changes: &[ItemRenderChange]) -> XrfResult<Vec<String>> {
    let mut editor: LtxTreeEditor<'_> = LtxTreeEditor::new(&tree.configs, tree.files.get_search())?;

    ItemRenderEdit::new(tree).apply(&mut editor, changes)?;

    let files: Vec<String> = editor.list_files().map(ToString::to_string).collect();

    self.vfs.commit(&editor.into_transaction()?)?;

    Ok(files)
  }

  /// How the configs draw `item`, and the section saying it.
  fn read(&self, item: &str) -> (String, IconRenderConfig) {
    let settings: ItemIconSettings = self.open().read_icon(item).expect("it reads");
    let section: String = match settings.item.icon_render {
      ItemIconRender::Section { name } => name,
      ItemIconRender::Category | ItemIconRender::Never => String::new(),
    };

    (section, settings.configured)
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

/// `icon` as the item naming it is read.
fn drawn_by(icon: &str, render: &IconRenderConfig) -> (String, IconRenderConfig) {
  (String::from(icon), render.clone())
}

#[test]
fn an_item_is_given_a_section_of_its_own_holding_what_differs_which_those_inheriting_from_it_follow() {
  let system: String = format!("[bread]\r\n{CELLS}; stale\r\n\r\n[bread_old]:bread\r\ncost = 1 ; cheap\r\n");
  let configs: Configs = Configs::new("new", &system, "; none\r\n");

  assert_eq!(
    configs.save(&[("bread", &warm())]).expect("the render is saved"),
    ["configs\\system.ltx"]
  );
  assert_eq!(configs.read("bread"), drawn_by("icon_bread", &warm()));
  assert_eq!(configs.read("bread_old"), drawn_by("icon_bread", &warm()));
  assert_eq!(
    configs.read_file("system.ltx"),
    format!(
      "#include \"icons.ltx\"\r\n{}\r\n[icon_bread]\r\nyaw = -68\r\npitch = 14\r\nhide_bones = lid\r\nlook = warm\r\n",
      system.replace("; stale", "inv_icon_render = icon_bread\r\n; stale")
    )
  );
  assert_eq!(configs.read_file("icons.ltx"), "; none\r\n");

  // The second save changes the section the first made, which is the item's still.
  let turned: IconRenderConfig = IconRenderConfig::from(IconView::SMALL);

  configs.save(&[("bread", &turned)]).expect("saved again");
  assert_eq!(configs.read("bread"), drawn_by("icon_bread", &turned));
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
  let vodka: (String, IconRenderConfig) = configs.read("vodka");

  configs
    .save(&[("bread", &warm()), ("medkit", &warm())])
    .expect("both are saved at once");

  assert_eq!(configs.read("bread"), drawn_by("icon_bread", &warm()));
  assert_eq!(configs.read("vodka"), vodka);
  assert_eq!(configs.read("medkit"), drawn_by("icon_box", &warm()));

  assert_eq!(
    configs.read_file("icons.ltx"),
    "[icon_food]\r\nyaw = 10\r\n\r\n[icon_box] ; the box\r\nyaw = -68 ; from the side\r\nrim_angle = -35\r\npitch = 14\r\n\
     hide_bones = lid\r\nlook = warm\r\n",
    "only what is read otherwise, each in its line"
  );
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
  let vodka: (String, IconRenderConfig) = configs.read("vodka");

  configs
    .save(&[("bread", &warm()), ("medkit", &warm())])
    .expect("both are saved");

  assert_eq!(configs.read("bread").0, "icon_bread");
  assert_eq!(configs.read("vodka"), vodka);
  assert_eq!(configs.read("medkit_old"), drawn_by("icon_box", &warm()));
}

#[test]
fn nothing_is_written_where_one_item_cannot_be() {
  let system: String = format!(
    "[bread]\r\n{CELLS}[vodka]\r\n{CELLS}[medkit]\r\n{CELLS}[shared]\r\n{CELLS}inv_icon_render = icon_medkit\r\n"
  );
  let configs: Configs = Configs::new(
    "refused",
    &system,
    "[icon_bread]\r\ntexture = ui\\bread\r\n\r\n[icon_medkit]\r\nyaw = 1\r\n",
  );
  let refuse = |item: &str| {
    configs
      .save(&[("vodka", &warm()), (item, &warm())])
      .expect_err("it is refused")
      .to_string()
  };

  assert!(
    refuse("bread").contains("icon_bread"),
    "the section is of something else"
  );
  assert!(refuse("medkit").contains("'shared'"), "the section draws another item");
  assert!(refuse("kolbasa").contains("kolbasa"), "there is no such item");

  // Read before another save changed it.
  let tree: ItemTree = configs.open();
  let change = |read: IconRenderConfig| ItemRenderChange {
    section: String::from("vodka"),
    read,
    render: IconRenderConfig::from(IconView::SMALL),
  };

  assert!(configs.save_read(&tree, &[change(warm())]).is_err());
  assert!(
    configs
      .save_read(
        &tree,
        &[change(configs.read("vodka").1), change(configs.read("vodka").1)]
      )
      .is_err()
  );
  assert!(configs.read_file("system.ltx").ends_with(&system));
}

#[test]
fn an_item_is_drawn_as_its_own_change_else_as_the_first_changed_one_it_follows_else_as_its_configs_say() {
  let blade: IconRenderConfig = IconRenderConfig::from(IconView::BLADE);
  let system: String = format!(
    "[bread]\r\n{CELLS}[bread_old]:bread\r\n[bread_new]:bread_old\r\n[bread_own]:bread\r\ninv_icon_render = icon_own\r\n"
  );
  let configs: Configs = Configs::new("unsaved", &system, "[icon_own]\r\nyaw = 5\r\n");
  let unsaved: [(&str, &IconRenderConfig); 2] = [("bread", &warm()), ("bread_new", &blade)];
  let tree: ItemTree = configs.open();
  let own: IconRenderConfig = configs.read("bread_own").1;
  let renders: ItemRenders<'_> = ItemRenders::of_configs(&tree, IconQuality::of_density(50)).with_unsaved(
    &HashMap::from_iter(unsaved.map(|(item, render)| (String::from(item), render.clone()))),
  );
  let drawn: Vec<IconRenderConfig> = tree
    .list
    .items
    .iter()
    .map(|item: &Item| renders.find_render(item).expect("it is drawn").clone())
    .collect();

  assert_eq!(
    tree.read_icon("bread_new").expect("it reads").follows,
    ["bread_old", "bread"]
  );

  configs.save(&unsaved).expect("they are saved");

  let saved: Vec<IconRenderConfig> = tree
    .list
    .items
    .iter()
    .map(|item| configs.read(&item.section).1)
    .collect();

  assert_eq!(drawn, saved);
  assert_eq!(drawn, [warm(), warm(), blade, own]);
}
