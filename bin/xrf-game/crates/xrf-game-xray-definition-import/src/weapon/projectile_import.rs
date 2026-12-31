use xray_spawn::AlifeClass;
use xrf_game_ballistics::ProjectileDefinition;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};

use crate::entity::entity_section::EntitySection;
use crate::entity::entity_sections::EntitySections;
use crate::entity::imported_references::ImportedReferences;
use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// Import of the flight of each grenade and bolt (`CMissile::Load`, `CGrenade::Load`), and of each launcher's rocket or
/// grenade (`CCustomRocket::Load`).
pub(crate) struct ProjectileImport;

impl ProjectileImport {
  /// File for projectiles, under a tree's `definitions`.
  const PATH: &'static str = "weapons/projectiles.ltx";

  const FUSE_KEY: &'static str = "destroy_time";

  const DETONATION_KEY: &'static str = "detonation_threshold_hit";

  /// Keys of a projectile, which the import of items counts as read.
  pub(crate) const KEYS: [&'static str; 2] = [Self::FUSE_KEY, Self::DETONATION_KEY];

  /// Metres around the centre of any projectile that count as it, which X-Ray keeps in the model's physics shell.
  const RADIUS: f32 = 0.05;

  /// Kilograms of a launched projectile, whatever its section says (`CCustomRocket::create_physic_shell`). Its engine
  /// is given as a force.
  const LAUNCHED_MASS: f32 = 7.0;

  /// Numbers that X-Ray keeps in the model's physics shell and the materials it hits, so one of each stands for all
  /// that are thrown by hand.
  const HAND_THROWN: [(&'static str, f32); 3] = [("radius", Self::RADIUS), ("bounciness", 0.3), ("friction", 0.5)];

  /// Degrees a second, the middle of what `CMissile::activate_physic_shell` gives in code.
  const SPIN: f32 = 450.0;

  /// Hit of a blast that sets off a grenade whose section names none (`default_grenade_detonation_threshold_hit`).
  const DETONATION_POWER: f32 = 100.0;

  /// Reads the flight of each grenade, bolt and launched projectile of `sections` and adds it to `references`. One
  /// thrown by hand without a time to end it is left out and noted.
  pub(crate) fn read_all(
    config: &ConfigReader<'_>,
    sections: &EntitySections<'_>,
    references: &mut ImportedReferences,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    for EntitySection {
      name,
      definition_name,
      section,
      class,
    } in sections.iter()
    {
      if EntitySections::is_projectile(class) {
        references.add(definition_name, "projectile", definition_name);
        text.push(
          definition_name,
          &Self::read_launched(ConfigSection::new(config, name, section), notes),
        );

        continue;
      }

      if !matches!(class, AlifeClass::CseAlifeItemGrenade | AlifeClass::CseAlifeItemBolt) {
        continue;
      }

      // The section is not opened, because the import of items notes what is unread in it.
      let section: ConfigSection<'_> = ConfigSection::new(config, name, section);
      let Some(fuse) = section.get_f32(Self::FUSE_KEY).filter(|fuse| *fuse > 0.0) else {
        notes.push(DefinitionImportNote::of_key(
          name,
          Self::FUSE_KEY,
          "is no time above 0, so nobody throws it",
        ));

        continue;
      };
      let mut projectile: DefinitionWriter = DefinitionWriter::new::<ProjectileDefinition>();

      for (field, number) in Self::HAND_THROWN {
        projectile.write(field, number);
      }

      projectile.write("spin", Self::SPIN);

      let power: Option<f32> = section
        .get_f32(Self::DETONATION_KEY)
        .or((*class == AlifeClass::CseAlifeItemGrenade).then_some(Self::DETONATION_POWER));

      match power {
        Some(power) if power > 0.0 => projectile.write("detonation_power", power),
        Some(_) => notes.push(DefinitionImportNote::of_key(
          name,
          Self::DETONATION_KEY,
          "is not above 0, so no blast sets it off",
        )),
        None => {}
      }

      projectile.start_part("fuse");
      projectile.write("time", fuse / 1000.0);
      references.add(definition_name, "projectile", definition_name);
      text.push(definition_name, &projectile.finish());
    }

    text
  }

  /// Reads the flight of a launched projectile, which the first thing it hits ends.
  fn read_launched(section: ConfigSection<'_>, notes: &mut Vec<DefinitionImportNote>) -> WrittenDefinition {
    let mut projectile: DefinitionWriter = DefinitionWriter::new::<ProjectileDefinition>();

    if let Some(visual) = section.get("visual").map(str::trim).filter(|visual| !visual.is_empty()) {
      projectile.write("visual", visual);
    }

    projectile.write("radius", Self::RADIUS);
    projectile.write("is_facing_flight", true);
    projectile.start_part("fuse");

    if let Some(fuse) = section.get_f32("force_explode_time").filter(|fuse| *fuse > 0.0) {
      projectile.write("time", fuse / 1000.0);
    }

    projectile.write("on_contact", true);

    if section.get_bool("engine_present") == Some(true) {
      let [time, force, lift] =
        ["engine_work_time", "engine_impulse", "engine_impulse_up"].map(|key| section.get_f32(key).unwrap_or(0.0));

      if time > 0.0 && force > 0.0 {
        projectile.start_part("engine");
        projectile.write("time", time / 1000.0);
        projectile.write("acceleration", force / Self::LAUNCHED_MASS);
        projectile.write("lift", (lift / Self::LAUNCHED_MASS).max(0.0));
      } else {
        notes.push(DefinitionImportNote::of_key(
          section.get_name(),
          "engine_present",
          "is on without a time and an impulse above 0, so it has no engine",
        ));
      }
    }

    projectile.finish()
  }
}
