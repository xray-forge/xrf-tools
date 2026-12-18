use xrf_error::XrfResult;
use xrf_item::Item;
use xrf_ltx::Ltx;
use xrf_math::Vector3d;
use xrf_renderer_contract::RenderObjectLook;
use xrf_vfs::XrayLogicalPath;

use crate::settings::{IconPreset, IconRenderConfig, IconView, ModelShape};

/// How a rifle drawn by `[icon_test]` holding `fields` is drawn.
fn read(fields: &str) -> XrfResult<IconRenderConfig> {
  let ltx: Ltx = Ltx::read_from_str(&format!(
    "[wpn_test]\nclass = WP_AK74\nkind = w_rifle\ninv_grid_width = 5\ninv_grid_height = 2\n\
     inv_icon_render = icon_test\n\n{fields}"
  ))
  .and_then(Ltx::into_inherited)
  .expect("the test config reads");
  let item: Item = Item::read(&ltx, "wpn_test", &|_| false).expect("the rifle is an item");

  IconRenderConfig::read_item(&ltx, &item, &|_| ModelShape::default()).map(|config| config.expect("the rifle is drawn"))
}

/// `[icon_test]` holding `held` once a save gives it `edits`: each in its line where it has one, else after them.
fn edit(held: &[(&str, &str)], edits: &[(String, String)]) -> String {
  let mut lines: Vec<(String, String)> = held
    .iter()
    .map(|(key, value)| (String::from(*key), String::from(*value)))
    .collect();

  for (key, value) in edits {
    match lines.iter_mut().find(|(held, _)| held == key) {
      Some(line) => line.1 = value.clone(),
      None => lines.push((key.clone(), value.clone())),
    }
  }

  lines.iter().fold(String::from("[icon_test]\n"), |text, (key, value)| {
    format!("{text}{key} = {value}\n")
  })
}

fn refuse(fields: &str) -> String {
  read(fields).expect_err("the section is refused").to_string()
}

#[test]
fn changes_what_its_section_says_and_leaves_the_rest() {
  let config: IconRenderConfig = read(
    "[icon_base]\nyaw = 10\nlook = neutral\n\n[icon_test]:icon_base\n$scheme = $icon_render\nrim_intensity = 5\n\
     look = warm\nkey_color = 1, 0.5, 0.25\nfield_of_view = 0\nhide_bones = wpn_scope, wpn_silencer\n\
     visual = dynamics\\weapons\\wpn_ak74\\wpn_ak74\n",
  )
  .expect("the section reads");
  let warm = IconPreset::Warm.get_look();

  assert_eq!(config.view.yaw, 10.0);
  assert_eq!(config.view.field_of_view, 0.0);
  assert_eq!(config.view.margin, IconView::default().margin);
  assert_eq!(
    config.look.rim.intensity, 5.0,
    "over the preset, though written before it"
  );
  assert_eq!(config.look.rim.color, warm.rim.color);
  assert_eq!(config.look.key.color, [1.0, 0.5, 0.25]);
  assert_eq!(config.hidden_bones, ["wpn_scope", "wpn_silencer"]);
  assert_eq!(
    config.visual.expect("a model is named").as_str(),
    "meshes\\dynamics\\weapons\\wpn_ak74\\wpn_ak74.ogf"
  );
}

#[test]
fn refuses_what_no_icon_is_drawn_by_naming_the_section_and_the_item() {
  for (fields, reason) in [
    ("[icon_other]\n", "which no config holds"),
    ("[icon_test]\nyaww = 1\n", "no icon is drawn by a 'yaww'"),
    ("[icon_test]\nyaw = 200\n", "yaw is -180 to 180, not 200"),
    ("[icon_test]\nyaw = left\n", "'left' is no number"),
    (
      "[icon_test]\nlook = cold\n",
      "look is one of neutral, warm, dark_metal, not cold",
    ),
    ("[icon_test]\nkey_color = 1, 1\n", "key_color"),
    ("[icon_test]\nvisual = ..\\ak74\n", "visual names no model"),
  ] {
    let refused: String = refuse(fields);

    assert!(refused.contains(reason), "{fields}: {refused}");
    assert!(
      refused.contains("icon_test") && refused.contains("wpn_test"),
      "{refused}"
    );
  }
}

#[test]
fn a_section_written_reads_back_as_it_was_whatever_the_item() {
  for preset in IconPreset::ALL {
    let mut config: IconRenderConfig = IconRenderConfig::from(IconView::BLADE);

    config.look = preset.get_look();
    config.look.contrast = 1.3;
    config.view.margin = 0.07;
    config.hidden_bones = vec![String::from("wpn_scope")];

    let section: String = config.write_section("icon_test");

    assert!(
      section.contains(&format!("look = {}\n", preset.get_name())),
      "{section}"
    );
    assert_eq!(read(&section).expect("the section reads"), config);
  }
}

#[test]
fn a_save_writes_only_the_fields_read_otherwise_numbers_as_a_person_writes_them() {
  let from: IconRenderConfig =
    read("[icon_test]\nyaw = 5\nlook = warm\nrim_intensity = 3\n").expect("the section reads");
  let mut turned: IconRenderConfig = from.clone();

  turned.view.yaw = 63.0;
  turned.look.key.intensity = 1.9;

  assert_eq!(
    turned.list_edits(&from, &["yaw", "look", "rim_intensity"]),
    [("yaw", "63"), ("key_intensity", "1.9")].map(|(key, value)| (String::from(key), String::from(value)))
  );
  assert!(from.list_edits(&from, &[]).is_empty());
}

#[test]
fn a_save_names_the_preset_a_look_is_changed_to_the_settings_held_still_overriding_it() {
  let held: [(&str, &str); 2] = [("rim_intensity", "3"), ("contrast", "1.2")];
  let from: IconRenderConfig = read(&edit(&held, &[])).expect("the section reads");
  let mut warm: IconRenderConfig = from.clone();

  warm.look = IconPreset::Warm.get_look();
  warm.look.contrast = 1.2;

  let edits: Vec<(String, String)> = warm.list_edits(&from, &["rim_intensity", "contrast"]);

  assert_eq!(edits[0], (String::from("look"), String::from("warm")));
  assert!(!edits.iter().any(|(key, _)| key == "contrast"), "{edits:?}");
  assert_eq!(read(&edit(&held, &edits)).expect("the section reads"), warm);
}

#[test]
fn a_worn_item_is_turned_by_the_model_its_section_names_in_place_of_its_own() {
  let ltx: Ltx = Ltx::read_from_str(
    "[helm_test]\nclass = E_HLMET\nkind = o_helmet\nvisual = dynamics\\outfit\\helm_lying\ninv_grid_width = 2\n\
     inv_grid_height = 2\ninv_icon_render = icon_test\n\n[icon_test]\nvisual = dynamics\\outfit\\helm_standing\n",
  )
  .expect("the test config reads");
  let item: Item = Item::read(&ltx, "helm_test", &|_| false).expect("the helmet is an item");
  let find_shape = |path: &XrayLogicalPath| -> ModelShape {
    let height: f32 = if path.as_str().contains("standing") { 0.3 } else { 0.1 };

    ModelShape {
      size: Vector3d::new(0.25, height, 0.3),
    }
  };

  assert_eq!(IconRenderConfig::of_item(&item, &find_shape).view, IconView::FRONT_UP);
  assert_eq!(
    IconRenderConfig::read_item(&ltx, &item, &find_shape)
      .expect("the section reads")
      .expect("the helmet is drawn")
      .view,
    IconView::FRONT
  );
}

#[test]
fn ammo_starts_under_a_dimmer_light_than_other_items() {
  let ltx: Ltx = Ltx::read_from_str(
    "[ammo_test]\nclass = AMMO\nkind = w_ammo\nvisual = dynamics\\box\ninv_grid_width = 1\ninv_grid_height = 1\ninv_grid_x = 0\ninv_grid_y = 0\n\n\
     [bread_test]\nclass = II_FOOD\nkind = i_food\nvisual = dynamics\\bread\ninv_grid_width = 1\ninv_grid_height = 1\ninv_grid_x = 0\ninv_grid_y = 0\n",
  )
  .expect("the test config reads");
  let look_of = |name: &str| {
    let item: Item = Item::read(&ltx, name, &|_| false).expect("it is an item");

    IconRenderConfig::of_item(&item, &|_| ModelShape::default()).look
  };
  let ammo: RenderObjectLook = look_of("ammo_test");

  assert_eq!(look_of("bread_test"), IconPreset::default().get_look());
  assert!(ammo.key.intensity < look_of("bread_test").key.intensity);
  assert!(ammo.ambient_intensity < look_of("bread_test").ambient_intensity);
  assert_eq!(ammo.contrast, look_of("bread_test").contrast);
}

#[test]
fn an_artefact_is_lit_in_its_own_colour_with_its_glow_kept_stronger() {
  let ltx: Ltx = Ltx::read_from_str(
    "[gravity_test]\nclass = ARTEFACT\nkind = i_arty\nvisual = dynamics\\gravity\ntrail_light_color = 0.4,0.4,0\ninv_grid_width = 1\ninv_grid_height = 1\ninv_grid_x = 0\ninv_grid_y = 0\n\n\
     [dark_test]\nclass = ARTEFACT\nkind = i_arty\nvisual = dynamics\\dark\ninv_grid_width = 1\ninv_grid_height = 1\ninv_grid_x = 0\ninv_grid_y = 0\n",
  )
  .expect("the test config reads");
  let look_of = |name: &str| {
    let item: Item = Item::read(&ltx, name, &|_| false).expect("it is an item");

    IconRenderConfig::of_item(&item, &|_| ModelShape::default()).look
  };
  let gravity: RenderObjectLook = look_of("gravity_test");
  let dark: RenderObjectLook = look_of("dark_test");
  let neutral: RenderObjectLook = IconPreset::default().get_look();

  assert_eq!(
    gravity.fill.color,
    [1.0, 1.0, 0.0],
    "its colour is taken at its fullest"
  );
  assert_eq!(gravity.rim.color, [1.0, 1.0, 0.0]);
  assert!(gravity.fill.intensity > neutral.fill.intensity);
  assert!(gravity.glow > neutral.glow);
  assert_eq!(dark.glow, gravity.glow, "one giving off no light still keeps its glow");
  assert_eq!(dark.fill, neutral.fill);
  assert_eq!(dark.rim, neutral.rim);
}

#[test]
fn a_category_section_in_the_configs_lies_between_the_code_and_an_items_own_section() {
  let place: &str = "inv_grid_width = 1\ninv_grid_height = 1\ninv_grid_x = 0\ninv_grid_y = 0\n";
  let ltx: Ltx = Ltx::read_from_str(&format!(
    "[inv_icon_render_defaults]\nartefacts = icon_artefacts\nammo = none\n\n\
     [icon_artefacts]\npitch = 45\nglow = 5\n\n\
     [icon_flat]\npitch = 60\n\n\
     [icon_own_box]\nyaw = 10\n\n\
     [plain_test]\nclass = ARTEFACT\nkind = i_arty\nvisual = dynamics\\plain\n{place}\n\
     [flat_test]\nclass = ARTEFACT\nkind = i_arty\nvisual = dynamics\\flat\ninv_icon_render = icon_flat\n{place}\n\
     [box_test]\nclass = AMMO\nkind = w_ammo\nvisual = dynamics\\box\n{place}\n\
     [own_box_test]\nclass = AMMO\nkind = w_ammo\nvisual = dynamics\\box\ninv_icon_render = icon_own_box\n{place}"
  ))
  .expect("the test config reads");
  let item = |name: &str| Item::read(&ltx, name, &|_| false).expect("it is an item");
  let read = |name: &str| IconRenderConfig::read_item(&ltx, &item(name), &|_| ModelShape::default()).expect("it reads");
  let plain: IconRenderConfig = read("plain_test").expect("an artefact is drawn");
  let flat: IconRenderConfig = read("flat_test").expect("an artefact is drawn");

  assert_eq!((plain.view.pitch, plain.look.glow), (45.0, 5.0));
  assert_eq!(
    (flat.view.pitch, flat.look.glow),
    (60.0, 5.0),
    "its own section changes only what it says"
  );
  assert_eq!(
    IconRenderConfig::of_configs(&ltx, &item("plain_test"), &|_| ModelShape::default()).expect("it reads"),
    plain
  );
  assert_eq!(read("box_test"), None, "a category saying none keeps its pictures");
  assert_eq!(
    read("own_box_test").map(|config| config.view.yaw),
    Some(10.0),
    "an item's own section still draws it"
  );
}

#[test]
fn a_category_naming_a_section_the_configs_lack_is_refused() {
  let ltx: Ltx = Ltx::read_from_str(
    "[inv_icon_render_defaults]\nartefacts = icon_missing\n\n\
     [af_test]\nclass = ARTEFACT\nkind = i_arty\nvisual = dynamics\\af\ninv_grid_width = 1\ninv_grid_height = 1\ninv_grid_x = 0\ninv_grid_y = 0\n",
  )
  .expect("the test config reads");
  let item: Item = Item::read(&ltx, "af_test", &|_| false).expect("it is an item");

  let refusal: String = IconRenderConfig::read_item(&ltx, &item, &|_| ModelShape::default())
    .expect_err("a missing section is refused")
    .to_string();

  assert!(
    refusal.contains("[inv_icon_render_defaults] draws artefacts by [icon_missing]"),
    "{refusal}"
  );
}
