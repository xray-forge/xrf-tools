use xrf_game_definition::{DefinitionChoice, DefinitionWriter};
use xrf_game_health::ArmorRule;
use xrf_game_state::DamageTypeDefinition;

use crate::import::definition_text::DefinitionText;

/// Import of X-Ray's hit types (`ALife::EHitType`), whose rules are fixed in its code, as damage types under the names
/// a player knows them by.
///
/// Three of X-Ray's types have none of their own:
///
/// - Its `burn` differs from `light_burn` only by stopping the actor. Every fire is a `light_burn` but that of a flame
///   poltergeist, so the type `burn` is `light_burn`.
/// - `wound_2` is taken as `wound` (`CEntityAlive::Hit`), and nothing sends it.
/// - `physic_strike` is taken as `strike` (`CEntityCondition::ConditionHit`), and only collisions in multiplayer send
///   it.
pub(crate) struct DamageTypeImport;

impl DamageTypeImport {
  /// File for damage types, under a tree's `definitions`.
  const PATH: &'static str = "game/damage_types.ltx";

  /// Share of its protection that armour takes from burns, shocks, chemicals, radiation and psychic hits
  /// (`CCustomOutfit::HitThroughArmor`).
  const WEAK_SHARE: f32 = 0.1;

  /// Least speed in m/s at which a hit shoves the actor, and a blast anyone.
  const SHOVE: f32 = 0.5;

  /// Least speed in m/s at which a hit other than a blast shoves a creature or knocks a body down.
  const STRIKE: f32 = 3.0;

  /// Writes every type, in the order of `EHitType`.
  pub(crate) fn read_all() -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    // xray16: light_burn
    Self::push(&mut text, "burn", 10, |writer| {
      Self::write_weak(writer);
      writer.write("is_bone_scaled", true);
      Self::write_shot(writer);
    });
    Self::push(&mut text, "shock", 20, |writer| {
      Self::write_weak(writer);
      writer.write("stops_player", true);
      Self::write_shot(writer);
    });
    // xray16: chemical_burn
    Self::push(&mut text, "chemical", 30, |writer| {
      Self::write_weak(writer);
      Self::write_shot(writer);
    });
    Self::push(&mut text, "radiation", 40, |writer| {
      Self::write_weak(writer);
      writer.write("takes_health", false);
      writer.write("takes_stamina", false);
      writer.write("fills", "radiation");
      Self::write_shot(writer);
    });
    // xray16: telepatic
    Self::push(&mut text, "psychic", 50, |writer| {
      Self::write_weak(writer);
      Self::write_shot(writer);
    });
    // xray16: wound
    Self::push(&mut text, "cut", 60, |writer| {
      writer.write("armor", ArmorRule::Flat.get_name());
      writer.write("is_bone_scaled", true);
      writer.write("opens_wound", true);
      writer.write("stops_player", true);
      writer.write("push.rule", "blow");
      writer.write("push.player_shove", Self::SHOVE);
      writer.write("push.creature_shove", Self::STRIKE);
      writer.write("push.knockdown", Self::STRIKE);
    });
    // xray16: fire_wound
    Self::push(&mut text, "bullet", 70, |writer| {
      writer.write("armor", ArmorRule::Plates.get_name());
      writer.write("is_bone_scaled", true);
      writer.write("opens_wound", true);
      Self::write_shot(writer);
    });
    // xray16: strike
    Self::push(&mut text, "impact", 80, |writer| {
      writer.write("armor", ArmorRule::Flat.get_name());
      writer.write("stops_player", true);
      Self::write_shot(writer);
    });
    Self::push(&mut text, "explosion", 90, |writer| {
      writer.write("armor", ArmorRule::Flat.get_name());
      writer.write("opens_wound", true);
      writer.write("push.rule", "blast");
      writer.write("push.shove", Self::SHOVE);
    });

    text
  }

  /// Adds the type `name` at `order`, whose other fields `write` writes.
  fn push(text: &mut DefinitionText, name: &str, order: u32, write: impl FnOnce(&mut DefinitionWriter)) {
    let mut writer: DefinitionWriter = DefinitionWriter::new::<DamageTypeDefinition>();

    writer.write("order", order);
    write(&mut writer);
    text.push(name, &writer.finish());
  }

  /// Writes armour that takes a tenth of its protection from the hit.
  fn write_weak(writer: &mut DefinitionWriter) {
    writer.write("armor", ArmorRule::Flat.get_name());
    writer.write("armor_share", Self::WEAK_SHARE);
  }

  /// Writes the push of every type but a wound and an explosion.
  fn write_shot(writer: &mut DefinitionWriter) {
    writer.write("push.rule", "shot");
    writer.write("push.creature_shove", Self::STRIKE);
    writer.write("push.knockdown", Self::STRIKE);
  }
}
