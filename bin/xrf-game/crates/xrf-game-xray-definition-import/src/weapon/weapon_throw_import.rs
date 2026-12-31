use xray_spawn::AlifeClass;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_config::SectionNames;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_weapons::WeaponDefinition;

use crate::entity::imported_references::ImportedReferences;
use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_section::ObjectSection;
use crate::import::object_sections::ObjectSections;
use crate::sound::sound_line_import::SoundLineImport;
use crate::weapon::projectile_import::ProjectileImport;
use crate::weapon::weapon_hud_look::WeaponHudLook;
use crate::weapon::weapon_hud_use::WeaponHudUse;
use crate::weapon::weapon_import::WeaponImport;

/// Import of the throw of each grenade and bolt (`CMissile::Load`), whose flight [`ProjectileImport`] reads.
pub(crate) struct WeaponThrowImport;

impl WeaponThrowImport {
  /// File for weapons that are thrown, under a tree's `definitions`.
  const PATH: &'static str = "weapons/throwables.ltx";

  /// Keys of a throw, which one that is left out does not count as unread.
  const KEYS: [&'static str; 6] = [
    "hud",
    "force_const",
    "force_min",
    "force_max",
    "force_grow_speed",
    "snd_checkout",
  ];

  /// Reads the throw of every grenade and bolt of `items`, and adds each to `references` and its hud section to `huds`.
  /// One that cannot fly or be held stays an item alone.
  pub(crate) fn read_all(
    config: &ConfigReader<'_>,
    items: &ObjectSections<'_>,
    huds: &mut BTreeMap<String, WeaponHudUse>,
    references: &mut ImportedReferences,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    for ObjectSection {
      name,
      definition_name,
      section,
      alife_class,
      ..
    } in items.iter()
    {
      if !matches!(
        alife_class,
        AlifeClass::CseAlifeItemGrenade | AlifeClass::CseAlifeItemBolt
      ) {
        continue;
      }

      section.skip(&Self::KEYS);

      // The import of its flight tells of one without a fuse.
      if ProjectileImport::find_fuse(*section).is_none() {
        continue;
      }

      let Some(hud) = config.find(section.get("hud").unwrap_or_default()) else {
        notes.push(DefinitionImportNote::of_key(
          name,
          "hud",
          "names no hud section, so nobody holds it",
        ));

        continue;
      };
      let Some(speed) = section.get_f32("force_const").filter(|speed| *speed >= 0.0) else {
        notes.push(DefinitionImportNote::of_key(
          name,
          "force_const",
          "is no speed, so nobody throws it",
        ));

        continue;
      };
      let mut weapon: DefinitionWriter = DefinitionWriter::new::<WeaponDefinition>();

      weapon.write("hud", SectionNames::get_name(hud.get_name()));
      weapon.write("hud_field_of_view", WeaponImport::get_hud_field_of_view(*section));
      huds
        .entry(String::from(hud.get_name()))
        .or_insert_with(|| WeaponHudUse {
          class: None,
          looks: BTreeSet::new(),
        })
        .looks
        .insert(WeaponHudLook::Thrown);
      weapon.start_part("throw");
      weapon.write("speed", speed);
      // `CBolt` stays with whoever throws it, and what flies is a copy.
      weapon.write("is_unlimited", *alife_class == AlifeClass::CseAlifeItemBolt);
      Self::write_charge(name, *section, &mut weapon, notes);
      weapon.start_part("sounds");

      if let Some(sound) = (SoundLineImport {
        name,
        section: *section,
        config,
      })
      .add("snd_checkout", &mut references.sounds, notes)
      {
        weapon.write("throw_start", sound);
      }

      let weapon: WrittenDefinition = weapon.finish();

      references.add(definition_name, "weapon", definition_name);
      text.push(definition_name, &weapon);
    }

    text
  }

  /// Writes the speeds of a throw that is held back. X-Ray gives how fast the speed grows, which is written as the time
  /// until it is full.
  fn write_charge(
    name: &str,
    section: ConfigSection<'_>,
    weapon: &mut DefinitionWriter,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    let [start, full, growth] =
      ["force_min", "force_max", "force_grow_speed"].map(|key| section.get_f32(key).unwrap_or(0.0));

    if start < 0.0 || full <= start || growth <= 0.0 {
      notes.push(DefinitionImportNote::of_key(
        name,
        "force_grow_speed",
        "makes no speed grow from `force_min` to `force_max`, so the throw is not held back",
      ));

      return;
    }

    weapon.start_part("throw.charge");
    weapon.write("start_speed", start);
    weapon.write("full_speed", full);
    weapon.write("time", (full - start) / growth);
  }
}
