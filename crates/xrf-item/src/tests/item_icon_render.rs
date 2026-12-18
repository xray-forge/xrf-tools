use xrf_ltx::Ltx;

use crate::icon::ItemIconRender;
use crate::item::ItemCategory;

fn configs(text: &str) -> Ltx {
  Ltx::read_from_str(text).expect("the test config reads")
}

#[test]
fn reads_what_the_configs_say_a_category_is_drawn_by() {
  let ltx: Ltx = configs("[inv_icon_render_defaults]\nartefacts = Icon_Artefact\nammo = none\nfood =\n");

  assert_eq!(
    ItemIconRender::read_category(&ltx, ItemCategory::Artefacts),
    ItemIconRender::Section {
      name: String::from("icon_artefact")
    }
  );
  assert_eq!(
    ItemIconRender::read_category(&ltx, ItemCategory::Ammo),
    ItemIconRender::Never
  );
  assert_eq!(
    ItemIconRender::read_category(&ltx, ItemCategory::Food),
    ItemIconRender::Category
  );
  assert_eq!(
    ItemIconRender::read_category(&ltx, ItemCategory::Rifles),
    ItemIconRender::Category
  );
  assert_eq!(
    ItemIconRender::read_category(&configs("[other]\n"), ItemCategory::Artefacts),
    ItemIconRender::Category,
    "configs without the section leave every category to its code"
  );
}

#[test]
fn refuses_defaults_naming_what_is_no_category() {
  assert!(
    ItemIconRender::require_defaults(&configs("[inv_icon_render_defaults]\noutfits_light = icon_suit\n")).is_ok()
  );
  assert!(ItemIconRender::require_defaults(&configs("[other]\n")).is_ok());

  let refusal: String = ItemIconRender::require_defaults(&configs("[inv_icon_render_defaults]\nartefact = icon_af\n"))
    .expect_err("a misspelt category is refused")
    .to_string();

  assert!(refusal.contains("'artefact'"), "{refusal}");
}
