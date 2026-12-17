use xrf_error::XrfResult;
use xrf_item::Item;
use xrf_ltx::Ltx;
use xrf_vfs::XrayLogicalPath;

use crate::settings::{IconPreset, IconRenderConfig, IconView, ModelRest};

/// How a rifle drawn by `[icon_test]` holding `fields` is drawn.
fn read(fields: &str) -> XrfResult<IconRenderConfig> {
  let ltx: Ltx = Ltx::read_from_str(&format!(
    "[wpn_test]\nclass = WP_AK74\nkind = w_rifle\ninv_grid_width = 5\ninv_grid_height = 2\n\
     inv_icon_render = icon_test\n\n{fields}"
  ))
  .and_then(Ltx::into_inherited)
  .expect("the test config reads");
  let item: Item = Item::read(&ltx, "wpn_test", &|_| false).expect("the rifle is an item");

  IconRenderConfig::read_item(&ltx, &item, &|_| ModelRest::default()).map(|config| config.expect("the rifle is drawn"))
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
fn a_worn_item_is_turned_by_the_model_its_section_names_in_place_of_its_own() {
  let ltx: Ltx = Ltx::read_from_str(
    "[helm_test]\nclass = E_HLMET\nkind = o_helmet\nvisual = dynamics\\outfit\\helm_lying\ninv_grid_width = 2\n\
     inv_grid_height = 2\ninv_icon_render = icon_test\n\n[icon_test]\nvisual = dynamics\\outfit\\helm_standing\n",
  )
  .expect("the test config reads");
  let item: Item = Item::read(&ltx, "helm_test", &|_| false).expect("the helmet is an item");
  let find_rest = |path: &XrayLogicalPath| -> ModelRest {
    if path.as_str().contains("standing") {
      ModelRest::Standing
    } else {
      ModelRest::Lying
    }
  };

  assert_eq!(IconRenderConfig::of_item(&item, &find_rest).view, IconView::FRONT_UP);
  assert_eq!(
    IconRenderConfig::read_item(&ltx, &item, &find_rest)
      .expect("the section reads")
      .expect("the helmet is drawn")
      .view,
    IconView::FRONT
  );
}
