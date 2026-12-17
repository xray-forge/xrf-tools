use xrf_error::XrfResult;
use xrf_ltx::{Ltx, LtxStandardDialect};
use xrf_testing::GeneratedResources;

use crate::equipment::{EquipmentItemKind, EquipmentSlotClaim, EquipmentSprite};
use crate::sheet::{SpriteRect, SpriteSheet};

/// The reader is given a resolved config, which is what applies inheritance; a raw parse leaves a child holding only
/// the fields written under its own header.
fn resolved(source: &str) -> Ltx {
  Ltx::read_from_str(source)
    .expect("test LTX is valid")
    .into_inherited()
    .expect("test LTX resolves")
}

fn sprite_for(source: &str, section: &str) -> Option<EquipmentSprite> {
  let ltx: Ltx = resolved(source);

  EquipmentSprite::new_optional_from_section(&ltx, (section, &ltx[section]))
}

#[test]
fn reads_a_section_that_only_positions_itself() {
  // Every shipped tree looks like this. Requiring the marker here is what showed an empty grid for vanilla Call of
  // Pripyat, Clear Sky, Call of Chernobyl and Anomaly alike.
  let sprite: EquipmentSprite = sprite_for(
    "[wpn_ak74]\ninv_grid_x = 25\ninv_grid_y = 4\ninv_grid_width = 5\ninv_grid_height = 2\n",
    "wpn_ak74",
  )
  .expect("expect grid fields alone to place a section");

  assert_eq!(sprite.claim, EquipmentSlotClaim::Probable);
  assert_eq!((sprite.x, sprite.y, sprite.w, sprite.h), (25, 4, 5, 2));
  assert_eq!(sprite.custom_icon, None);
  assert_eq!(sprite.origin, None);
}

#[test]
fn marks_a_section_the_packing_tools_act_on() {
  let sprite: EquipmentSprite = sprite_for(
    "[wpn_ak74]\n\
     $inventory_icon = true\n\
     $inventory_icon_path = ~\\textures\\ui\\ak74\n\
     inv_grid_x = 25\n\
     inv_grid_y = 4\n\
     inv_grid_width = 5\n\
     inv_grid_height = 2\n",
    "wpn_ak74",
  )
  .expect("expect a marked section to be read");

  assert_eq!(sprite.claim, EquipmentSlotClaim::Declared);
  assert_eq!(sprite.custom_icon.as_deref(), Some("~\\textures\\ui\\ak74"));
}

#[test]
fn honours_an_explicit_opt_out() {
  // Opting out of the packing tools is a statement about the icon. Reporting the section anyway, as a weaker claim,
  // would be the inference this type exists to avoid.
  assert!(
    sprite_for(
      "[af_base]\n$inventory_icon = false\ninv_grid_x = 0\ninv_grid_y = 0\ninv_grid_width = 1\ninv_grid_height = 1\n",
      "af_base",
    )
    .is_none(),
    "Expect an explicit opt out to be honoured even when the section is grid complete"
  );
}

#[test]
fn requires_every_grid_field() {
  assert!(
    sprite_for("[af_base]\ninv_grid_width = 1\ninv_grid_height = 1\n", "af_base").is_none(),
    "Expect a section without a grid position to occupy nothing"
  );
}

#[test]
fn refuses_an_icon_that_covers_no_cell() {
  assert!(
    sprite_for(
      "[af_base]\ninv_grid_x = 1\ninv_grid_y = 1\ninv_grid_width = 0\ninv_grid_height = 1\n",
      "af_base",
    )
    .is_none(),
    "Expect a zero-width icon to occupy nothing, since it would be drawn nowhere"
  );
}

#[test]
fn refuses_a_position_that_is_not_a_whole_number_of_cells() {
  assert!(
    sprite_for(
      "[af_base]\ninv_grid_x = 1.5\ninv_grid_y = 1\ninv_grid_width = 1\ninv_grid_height = 1\n",
      "af_base",
    )
    .is_none(),
    "Expect a position the grid cannot express to occupy nothing"
  );
}

#[test]
fn reads_an_inherited_position_at_the_slot_the_engine_draws() {
  // Upgrade, `_nimble` and `_snag` variants inherit their base weapon's position and share its slot. Resolved
  // lookups see inherited fields, which is what makes them report there too.
  let ltx: Ltx = resolved(
    "[wpn_ak74]\n\
     inv_grid_x = 25\n\
     inv_grid_y = 4\n\
     inv_grid_width = 5\n\
     inv_grid_height = 2\n\
     \n\
     [wpn_ak74_nimble]:wpn_ak74\n\
     cost = 10000\n",
  );

  let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_list_from_ltx(&ltx);

  assert_eq!(sprites.len(), 2);
  // Declaration order, so a cell can name every section drawn there rather than only the last to claim it.
  assert_eq!(sprites[0].section, "wpn_ak74");
  assert_eq!(sprites[1].section, "wpn_ak74_nimble");
  assert_eq!((sprites[1].x, sprites[1].y), (25, 4));
}

#[test]
fn inherits_the_marker_the_packing_tools_read() {
  // A child of a marked section is packed today, so it has to be reported the same way here or the two answers
  // disagree about the same section.
  let ltx: Ltx = resolved(
    "[wpn_ak74]\n\
     $inventory_icon = true\n\
     inv_grid_x = 25\n\
     inv_grid_y = 4\n\
     inv_grid_width = 5\n\
     inv_grid_height = 2\n\
     \n\
     [wpn_ak74_nimble]:wpn_ak74\n\
     cost = 10000\n",
  );

  let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_list_from_ltx(&ltx);

  assert_eq!(sprites[1].claim, EquipmentSlotClaim::Declared);
}

#[test]
fn skips_sections_that_occupy_nothing() {
  let ltx: Ltx = resolved(
    "[some_settings]\n\
     value = 1\n\
     \n\
     [wpn_ak74]\n\
     inv_grid_x = 0\n\
     inv_grid_y = 0\n\
     inv_grid_width = 1\n\
     inv_grid_height = 1\n",
  );

  let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_list_from_ltx(&ltx);

  assert_eq!(sprites.len(), 1);
  assert_eq!(sprites[0].section, "wpn_ak74");
}

#[test]
fn records_the_config_a_section_was_declared_in() -> XrfResult {
  // Read through a dialect rather than from a string or through `read_from_file_standard`: the origin is stamped as
  // the dialect resolves each document, and neither of the other two doors goes through one. This is the door the
  // sprite plugin uses.
  let path: String = GeneratedResources::sample_name(file!(), "declaring_config.ltx");

  GeneratedResources::write(
    &path,
    b"[wpn_ak74]
inv_grid_x = 0
inv_grid_y = 0
inv_grid_width = 1
inv_grid_height = 1
",
  )?;

  let ltx: Ltx = Ltx::read_from_file_with_dialect(GeneratedResources::path(&path), &LtxStandardDialect)?;
  let sprites: Vec<EquipmentSprite> = EquipmentSprite::new_list_from_ltx(&ltx);

  assert_eq!(sprites.len(), 1);
  // The dialect stamps whatever it resolved the document by, which for a bare file is its path and for a mounted
  // root is the logical path inside it. Both name the declaring config; only the spelling differs.
  assert!(
    sprites[0]
      .origin
      .as_deref()
      .is_some_and(|origin| origin.ends_with("declaring_config.ltx")),
    "Expect the sprite to name the config its section was declared in, got {:?}",
    sprites[0].origin
  );

  Ok(())
}

/// Where the icon of a section declaring `(x, y, w, h)` cells sits, in pixels.
fn rect_of(x: u32, y: u32, w: u32, h: u32) -> SpriteRect {
  sprite_for(
    &format!("[wpn]\ninv_grid_x = {x}\ninv_grid_y = {y}\ninv_grid_width = {w}\ninv_grid_height = {h}\n"),
    "wpn",
  )
  .expect("expect a placed section")
  .get_rect()
}

#[test]
fn packs_only_the_sections_that_opt_in() {
  // Adding grid fields alone must not pack an asset: the fields are inherited by variants that own no art.
  let grid: &str = "inv_grid_x = 0\ninv_grid_y = 0\ninv_grid_width = 1\ninv_grid_height = 1\n";
  let ltx: Ltx = resolved(&format!(
    "[placed]\n{grid}[refused]\n$inventory_icon = false\n{grid}[unplaced]\n$inventory_icon = true\n\
     [declared]\n$inventory_icon = true\n{grid}"
  ));
  let sections: Vec<String> = EquipmentSprite::new_declared_list_from_ltx(&ltx)
    .into_iter()
    .map(|sprite| sprite.section)
    .collect();

  assert_eq!(sections, ["declared"]);
}

#[test]
fn places_an_icon_by_cells_of_fifty_pixels() {
  assert_eq!(
    rect_of(25, 4, 5, 2),
    SpriteRect {
      x: 1250,
      y: 200,
      w: 250,
      h: 100
    }
  );
}

#[test]
fn saturates_a_place_whose_pixels_pass_u32() {
  // 85,899,346 columns of 50 pixels wrap a `u32` to 4, which would place the icon back inside the sheet.
  let rect: SpriteRect = rect_of(85_899_346, 0, 1, 1);

  assert_eq!((rect.x, rect.get_right()), (u32::MAX, u32::MAX));
  assert!(SpriteSheet::measure([rect]).is_err());
}

#[test]
fn lays_out_the_widest_grid_under_the_size_limit() {
  // 655 columns end at 32,750 pixels, aligned to 32,752; a 656th passes 32K.
  assert_eq!(
    SpriteSheet::measure([rect_of(654, 1, 1, 1)]).expect("the widest sheet under 32K"),
    (32_752, 100)
  );
  assert!(SpriteSheet::measure([rect_of(655, 0, 1, 1)]).is_err());
}

/// A section placed on the grid, with `fields` beside its cells.
fn item_with(fields: &str) -> EquipmentSprite {
  sprite_for(
    &format!("[item]\ninv_grid_x = 0\ninv_grid_y = 0\ninv_grid_width = 1\ninv_grid_height = 1\n{fields}"),
    "item",
  )
  .expect("expect the section to be placed")
}

#[test]
fn names_the_model_an_item_lies_in_the_world_as() {
  let visual_of = |fields: &str| -> Option<String> { item_with(fields).visual.map(|path| path.as_str().to_owned()) };

  assert_eq!(
    visual_of("visual = dynamics\\Weapons/wpn_ak74.ogf\n").as_deref(),
    Some("meshes\\dynamics\\weapons\\wpn_ak74.ogf")
  );
  assert_eq!(
    visual_of("visual = dynamics\\wpn_ak74\n").as_deref(),
    Some("meshes\\dynamics\\wpn_ak74.ogf"),
    "Expect a name without its extension to be read as the engine reads it"
  );
  assert_eq!(visual_of(""), None);
  assert_eq!(visual_of("visual =\n"), None);
}

#[test]
fn sorts_an_item_by_its_kind_before_its_class() {
  let kind_of = |fields: &str| -> EquipmentItemKind { item_with(fields).kind };

  assert_eq!(kind_of("class = WP_AK74\n"), EquipmentItemKind::Weapon);
  assert_eq!(kind_of("class = WP_SCOPE\n"), EquipmentItemKind::Addon);
  assert_eq!(kind_of("class = S_VOG25\n"), EquipmentItemKind::Ammo);
  assert_eq!(kind_of("class = E_STLK\n"), EquipmentItemKind::Outfit);
  assert_eq!(kind_of("class = S_EXPLO\n"), EquipmentItemKind::Explosive);
  assert_eq!(kind_of("class = S_PDA\n"), EquipmentItemKind::Device);
  assert_eq!(kind_of("class = II_ATTCH\n"), EquipmentItemKind::Other);
  // The engine's spelling of a class, and a weapon `ClsId` has no class for.
  assert_eq!(kind_of("class = II_MEDKI\n"), EquipmentItemKind::Consumable);
  assert_eq!(kind_of("class = W_MAGAZ\n"), EquipmentItemKind::Weapon);
  assert_eq!(kind_of(""), EquipmentItemKind::Other);
  assert_eq!(
    kind_of("kind = i_food\nclass = II_ATTCH\n"),
    EquipmentItemKind::Consumable
  );
  assert_eq!(
    kind_of("kind = i_quest\nclass = E_HLMET\n"),
    EquipmentItemKind::Helmet,
    "Expect a kind that places nothing to leave the class to answer"
  );
}

#[test]
fn carries_the_addons_of_a_weapon_alone() {
  assert_eq!(item_with("class = II_MEDKI\n").addons, None);

  let weapon: EquipmentSprite = item_with(
    "scope_status = 2\nscopes_sect = scope_item\n\n[scope_item]\nscope_name = scope\nscope_x = 1\nscope_y = 2\n",
  );

  assert_eq!(
    weapon.addons.expect("expect a weapon's addons").slots[0].addons[0].section,
    "scope"
  );
}
