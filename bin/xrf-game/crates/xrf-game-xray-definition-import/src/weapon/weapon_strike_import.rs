use xray_spawn::ClsId;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_config::SectionNames;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_weapons::WeaponDefinition;
use xrf_math::glam::Vec3;

use crate::damage::hit_type::HitType;
use crate::damage::imported_reach::ImportedReach;
use crate::entity::imported_references::ImportedReferences;
use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::config_vector::ConfigVector;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_section::ObjectSection;
use crate::import::object_sections::ObjectSections;
use crate::sound::sound_line_import::SoundLineImport;
use crate::weapon::strike_sphere::StrikeSphere;
use crate::weapon::weapon_hud_look::WeaponHudLook;
use crate::weapon::weapon_hud_use::WeaponHudUse;
use crate::weapon::weapon_import::WeaponImport;

/// Import of the two strikes of each knife (`CWeaponKnife::Load`), the second as the knife's second attack.
///
/// X-Ray fires a short bullet at each creature in a sphere ahead of the eye. The reach written is the distance to the
/// sphere's far side and the angles that hold it.
pub(crate) struct WeaponStrikeImport<'a> {
  /// Name of the knife's section.
  name: &'a str,
  section: ConfigSection<'a>,
  notes: &'a mut Vec<DefinitionImportNote>,
}

impl<'a> WeaponStrikeImport<'a> {
  /// File for weapons that strike, under a tree's `definitions`.
  const PATH: &'static str = "weapons/melee.ltx";

  /// Angle to each side, up and down of a strike that X-Ray makes by one bullet, in radians.
  const STRAIGHT_ANGLE: f32 = 0.1;

  /// Most targets of one strike that a definition holds.
  const MOST_TARGETS: f32 = u8::MAX as f32;

  /// Returns whether sections of `class` are knives.
  pub(crate) fn is_knife(class: &ClsId) -> bool {
    matches!(class, ClsId::WpKnife)
  }

  /// Reads the strikes of every knife of `items`, and adds each to `references` and its hud section to `huds`. One
  /// that cannot be held stays an item alone.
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
      ..
    } in items.iter().filter(|item| Self::is_knife(&item.class))
    {
      let Some(hud) = config.find(section.get("hud").unwrap_or_default()) else {
        notes.push(DefinitionImportNote::of_key(
          name,
          "hud",
          "names no hud section, so nobody holds it",
        ));

        continue;
      };

      huds
        .entry(String::from(hud.get_name()))
        .or_insert_with(|| WeaponHudUse {
          class: None,
          looks: BTreeSet::new(),
        })
        .looks
        .insert(WeaponHudLook::Melee);

      let lines: SoundLineImport<'_> = SoundLineImport {
        name,
        section: *section,
        config,
      };
      let [draw, holster, strike] =
        ["snd_draw", "snd_holster", "snd_shoot"].map(|key| lines.add(key, &mut references.sounds, notes));
      let mut import: WeaponStrikeImport<'_> = WeaponStrikeImport {
        name,
        section: *section,
        notes,
      };
      let mut weapon: DefinitionWriter = DefinitionWriter::new::<WeaponDefinition>();
      let stab: Option<String> = section
        .contains_key("hit_power_2")
        .then(|| items.find_unique_name(&format!("{definition_name}_stab")));

      weapon.write("hud", SectionNames::get_name(hud.get_name()));
      weapon.write("hud_field_of_view", WeaponImport::get_hud_field_of_view(*section));

      if let Some(stab) = &stab {
        weapon.write("secondary", stab);
      }

      import.write_slash(&mut weapon);
      Self::write_sounds(
        &mut weapon,
        [("draw", &draw), ("holster", &holster), ("strike", &strike)],
      );

      let weapon: WrittenDefinition = weapon.finish();

      references.add(definition_name, "weapon", definition_name);
      text.push(definition_name, &weapon);

      if let Some(name) = stab {
        let mut weapon: DefinitionWriter = DefinitionWriter::new::<WeaponDefinition>();

        import.write_stab(&mut weapon);
        Self::write_sounds(&mut weapon, [("strike", &strike)]);
        text.push(&name, &weapon.finish());
      }
    }

    text
  }

  /// Writes the first strike, which spreads its hits over the creatures in its sphere.
  fn write_slash(&mut self, weapon: &mut DefinitionWriter) {
    let sphere: Option<StrikeSphere> = self.read_sphere(1);
    let hits: f32 = self.read_count(sphere, "splash1_pervictim_hcount");
    let targets: f32 = (self.read_count(sphere, "splash1_hits_count") / hits).ceil();
    let reach: ImportedReach = self.read_reach(sphere);

    self.write_hit(weapon, "", hits);
    reach.write(weapon, "reach");
    if targets > Self::MOST_TARGETS {
      self.notes.push(DefinitionImportNote::of_key(
        self.name,
        "splash1_hits_count",
        format!("strikes {targets} at once, and {} are written", Self::MOST_TARGETS),
      ));
    }

    weapon.write("max_targets", targets.min(Self::MOST_TARGETS));
    // A knife without a sphere keeps the share it gives, and needs none.
    let share: f32 = self
      .section
      .get_f32("splash_hit_divide_factor")
      .unwrap_or_else(|| self.read_spread(sphere, "splash_hit_divide_factor"));

    weapon.write("next_target_share", share.clamp(0.0, 1.0));
  }

  /// Writes the second strike, whose hits are all of one creature.
  fn write_stab(&mut self, weapon: &mut DefinitionWriter) {
    let sphere: Option<StrikeSphere> = self.read_sphere(2);
    let hits: f32 = self.read_count(sphere, "splash2_hits_count");
    let reach: ImportedReach = self.read_reach(sphere);

    self.write_hit(weapon, "_2", hits);
    reach.write(weapon, "reach");
  }

  /// Writes the hit of the strike whose keys end in `suffix`, as one hit in place of `hits` of them.
  fn write_hit(&mut self, weapon: &mut DefinitionWriter, suffix: &str, hits: f32) {
    let power: f32 = WeaponImport::read_hit_power(self.name, self.section, &format!("hit_power{suffix}"), self.notes);
    let impulse: f32 = self.read_required(&format!("hit_impulse{suffix}"), "is missing, so it pushes nobody");
    let key: String = format!("hit_type{suffix}");
    let hit_type: HitType = self.section.get(&key).and_then(HitType::find).unwrap_or_else(|| {
      self.notes.push(DefinitionImportNote::of_key(
        self.name,
        &key,
        format!("names no hit type, so it is written as {}", HitType::WOUND.damage_type),
      ));

      HitType::WOUND
    });

    weapon.start_part("strike");
    weapon.write("hit.damage_type", hit_type.damage_type);
    weapon.write("hit.power", power * hits);
    weapon.write("hit.impulse", impulse * hits);
    weapon.write("hit.direction", ConfigVector::of(Vec3::Z));
  }

  /// Returns the sphere of strike `index`, or `None` for a knife without spheres, which X-Ray has strike by one bullet
  /// along the aim. One with a part of the keys alone, which X-Ray refuses, is read as without.
  fn read_sphere(&mut self, index: u8) -> Option<StrikeSphere> {
    // X-Ray's own keys lack a letter, and its trees may have either.
    let [distance, radius]: [Option<f32>; 2] = ["dist", "radius"].map(|key| {
      ["spash", "splash"]
        .iter()
        .find_map(|splash| self.section.get_f32(&format!("{splash}{index}_{key}")))
        .filter(|length| *length > 0.0)
    });

    match (distance, radius) {
      (Some(distance), Some(radius)) => Some(StrikeSphere {
        direction: self.read_direction(&format!("splash{index}_direction")),
        distance,
        radius,
      }),
      (None, None) => None,
      _ => {
        self.notes.push(DefinitionImportNote::of_key(
          self.name,
          &format!("spash{index}_{}", if distance.is_none() { "dist" } else { "radius" }),
          "is missing, so the strike reaches straight ahead over the `fire_distance`",
        ));

        None
      }
    }
  }

  /// Returns the direction at `key` from the eye to a sphere, or straight ahead with a note when it gives none.
  fn read_direction(&mut self, key: &str) -> Vec3 {
    ConfigVector::read(self.section, key)
      .and_then(|direction| Vec3::from_array(direction.get()).try_normalize())
      .unwrap_or_else(|| {
        self.notes.push(DefinitionImportNote::of_key(
          self.name,
          key,
          "gives no direction, so the strike reaches straight ahead",
        ));

        Vec3::Z
      })
  }

  /// Returns the reach that holds `sphere`, or the way of the bullet for a knife without spheres.
  fn read_reach(&mut self, sphere: Option<StrikeSphere>) -> ImportedReach {
    let Some(sphere) = sphere else {
      return ImportedReach {
        distance: self.read_required("fire_distance", "is missing, so the strike reaches nobody"),
        yaw: [-Self::STRAIGHT_ANGLE, Self::STRAIGHT_ANGLE],
        pitch: [-Self::STRAIGHT_ANGLE, Self::STRAIGHT_ANGLE],
      };
    };

    ImportedReach {
      distance: sphere.distance + sphere.radius,
      yaw: sphere.get_yaw().map(Self::round),
      pitch: sphere.get_pitch().map(Self::round),
    }
  }

  /// Returns the count at `key` as [`Self::read_spread`] does, at least 1.
  fn read_count(&mut self, sphere: Option<StrikeSphere>, key: &str) -> f32 {
    self.read_spread(sphere, key).trunc().max(1.0)
  }

  /// Returns the number at `key` that tells how a strike spreads in its `sphere`, or 1 with a note that it is missing.
  /// A knife without one strikes once, whatever its numbers.
  fn read_spread(&mut self, sphere: Option<StrikeSphere>, key: &str) -> f32 {
    if sphere.is_none() {
      return 1.0;
    }

    self.section.get_f32(key).unwrap_or_else(|| {
      self.notes.push(DefinitionImportNote::of_key(
        self.name,
        key,
        "is missing, so it is read as 1",
      ));

      1.0
    })
  }

  /// Returns the number at `key`, or 0 with a note that it `is_missing`.
  fn read_required(&mut self, key: &str, is_missing: &str) -> f32 {
    self.section.get_f32(key).unwrap_or_else(|| {
      self
        .notes
        .push(DefinitionImportNote::of_key(self.name, key, is_missing));

      0.0
    })
  }

  /// Rounds `angle` to a thousandth of a radian.
  fn round(angle: f32) -> f32 {
    (angle * 1000.0).round() / 1000.0
  }

  fn write_sounds<const COUNT: usize>(weapon: &mut DefinitionWriter, sounds: [(&'static str, &Option<String>); COUNT]) {
    weapon.start_part("sounds");

    for (event, sound) in sounds {
      if let Some(sound) = sound {
        weapon.write(event, sound);
      }
    }
  }
}
