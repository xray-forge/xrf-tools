use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_config::SectionNames;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_weapons::{HudMotion, WeaponHudDefinition};

use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::config_vector::ConfigVector;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::weapon::firearm_class::FirearmClass;
use crate::weapon::hud_model_motions::HudModelMotions;
use crate::weapon::weapon_hud_look::WeaponHudLook;
use crate::weapon::weapon_hud_use::WeaponHudUse;

/// Import of one look of a hud section, read as `hud_item_measures::load` and `player_hud_motion_container::load` do.
pub(crate) struct WeaponHudImport<'a> {
  /// Name of the section.
  name: &'a str,
  section: ConfigSection<'a>,
  /// Class of the firearm it draws; `None` for a weapon that is no gun.
  class: Option<FirearmClass>,
  look: WeaponHudLook,
  models: &'a HudModelMotions,
  hud: DefinitionWriter,
  notes: &'a mut Vec<DefinitionImportNote>,
}

impl<'a> WeaponHudImport<'a> {
  /// File for huds, under a tree's `definitions`.
  const PATH: &'static str = "weapons/huds.ltx";

  /// Bone used when `fire_bone` is empty.
  const FIRE_BONE: &'static str = "wpn_body";

  /// Motions of a firearm by the part that holds them, each with its field and the key it is read from.
  const MOTIONS: [(&'static str, &'static [(&'static str, &'static str)]); 3] = [
    (
      "motions",
      &[
        ("draw", "anm_show"),
        ("holster", "anm_hide"),
        ("idle", "anm_idle"),
        ("aim", "anm_idle_aim"),
        ("aim_start", "anm_idle_aim_start"),
        ("aim_end", "anm_idle_aim_end"),
        ("shot", "anm_shots"),
        ("shot_aimed", "anm_shots_aim"),
        ("reload", "anm_reload"),
        ("reload_jammed", "anm_reload_misfire"),
        ("switch_mode", "anm_switch_mode"),
        ("open", "anm_open"),
        ("add_cartridge", "anm_add_cartridge"),
        ("close", "anm_close"),
      ],
    ),
    (
      "empty_motions",
      &[
        ("draw", "anm_show_empty"),
        ("holster", "anm_hide_empty"),
        ("idle", "anm_idle_empty"),
        ("aim", "anm_idle_aim_empty"),
        ("aim_start", "anm_idle_aim_start_empty"),
        ("aim_end", "anm_idle_aim_end_empty"),
        ("reload", "anm_reload_empty"),
        ("switch_mode", "anm_switch_mode_empty"),
        ("close", "anm_close_empty"),
      ],
    ),
    (
      "last_round_motions",
      &[("shot", "anm_shot_l"), ("shot_aimed", "anm_shots_aim_l")],
    ),
  ];

  /// The same of a gun with a launcher under its barrel (`CWeaponMagazinedWGrenade`).
  const WITH_LAUNCHER_MOTIONS: [(&'static str, &'static [(&'static str, &'static str)]); 2] = [
    (
      "motions",
      &[
        ("draw", "anm_show_w_gl"),
        ("holster", "anm_hide_w_gl"),
        ("idle", "anm_idle_w_gl"),
        ("aim", "anm_idle_w_gl_aim"),
        ("aim_start", "anm_idle_aim_start"),
        ("aim_end", "anm_idle_aim_end"),
        ("shot", "anm_shots_w_gl"),
        ("reload", "anm_reload_w_gl"),
        ("reload_jammed", "anm_reload_misfire_w_gl"),
        ("switch_mode", "anm_switch_mode"),
        ("switch_attack", "anm_switch"),
      ],
    ),
    (
      "empty_motions",
      &[
        ("aim_start", "anm_idle_aim_start_empty"),
        ("aim_end", "anm_idle_aim_end_empty"),
        ("reload", "anm_reload_empty_w_gl"),
        ("switch_mode", "anm_switch_mode_empty"),
      ],
    ),
  ];

  /// The same of the launcher.
  const LAUNCHER_MOTIONS: [(&'static str, &'static [(&'static str, &'static str)]); 1] = [(
    "motions",
    &[
      ("draw", "anm_show_g"),
      ("holster", "anm_hide_g"),
      ("idle", "anm_idle_g"),
      ("aim", "anm_idle_g_aim"),
      ("shot", "anm_shots_g"),
      ("reload", "anm_reload_g"),
      ("switch_attack", "anm_switch_g"),
    ],
  )];

  /// The same of a weapon that is thrown (`CMissile`).
  const THROWN_MOTIONS: [(&'static str, &'static [(&'static str, &'static str)]); 1] = [(
    "motions",
    &[
      ("draw", "anm_show"),
      ("holster", "anm_hide"),
      ("idle", "anm_idle"),
      ("throw_start", "anm_throw_begin"),
      ("throw_hold", "anm_throw_idle"),
      ("throw", "anm_throw"),
    ],
  )];

  /// The same of a knife (`CWeaponKnife`). Configs name the motions that draw it back in two ways.
  const MELEE_MOTIONS: [(&'static str, &'static [(&'static str, &'static str)]); 1] = [(
    "motions",
    &[
      ("draw", "anm_show"),
      ("holster", "anm_hide"),
      ("idle", "anm_idle"),
      ("strike", "anm_attack"),
      ("strike_end", "anm_attack_end"),
      ("strike_end", "anm_attack_e"),
      ("secondary_strike", "anm_attack2"),
      ("secondary_strike_end", "anm_attack2_end"),
      ("secondary_strike_end", "anm_attack2_e"),
    ],
  )];

  /// The same of a double barrel, whose keys end in the rounds loaded.
  const BARREL_MOTIONS: [(&'static str, &'static [(&'static str, &'static str)]); 3] = [
    (
      "motions",
      &[
        ("draw", "anm_show_2"),
        ("holster", "anm_hide_2"),
        ("idle", "anm_idle_2"),
        ("aim", "anm_idle_aim_2"),
        ("aim_start", "anm_idle_aim_start"),
        ("aim_end", "anm_idle_aim_end"),
        ("shot", "anm_shot_2"),
        ("reload", "anm_reload_2"),
        ("reload_one", "anm_reload_1"),
        ("switch_mode", "anm_switch_mode"),
        ("open", "anm_open"),
        ("add_cartridge", "anm_add_cartridge"),
        ("close", "anm_close"),
      ],
    ),
    (
      "empty_motions",
      &[
        ("draw", "anm_show_0"),
        ("holster", "anm_hide_0"),
        ("idle", "anm_idle_0"),
        ("aim", "anm_idle_aim_0"),
        ("aim_start", "anm_idle_aim_start_empty"),
        ("aim_end", "anm_idle_aim_end_empty"),
        ("switch_mode", "anm_switch_mode_empty"),
        ("close", "anm_close_empty"),
      ],
    ),
    (
      "last_round_motions",
      &[
        ("draw", "anm_show_1"),
        ("holster", "anm_hide_1"),
        ("idle", "anm_idle_1"),
        ("aim", "anm_idle_aim_1"),
        ("shot", "anm_shot_1"),
      ],
    ),
  ];

  /// Reads the looks of the sections named in `huds`, in the config's order. `models` has the motions of the
  /// models they name.
  pub(crate) fn read_all(
    config: &ConfigReader<'_>,
    huds: &BTreeMap<String, WeaponHudUse>,
    models: &HudModelMotions,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);
    let mut names: BTreeSet<String> = BTreeSet::new();

    for (name, _) in config.get_system() {
      let Some(used) = huds.get(name) else {
        continue;
      };
      let Some(section) = config.find(name) else {
        continue;
      };

      let definition_name: String = SectionNames::get_name(name).into_owned();

      for look in &used.looks {
        let written_name: String = look.get_name(&definition_name);

        if names.insert(written_name.clone()) {
          let hud: WrittenDefinition = WeaponHudImport {
            name,
            section,
            class: used.class,
            look: *look,
            models,
            hud: DefinitionWriter::new::<WeaponHudDefinition>(),
            notes,
          }
          .read();

          text.push(&written_name, &hud);
        } else {
          notes.push(DefinitionImportNote::of_section(
            name,
            "takes the name of a hud written before it, so it is left out",
          ));
        }
      }
    }

    text
  }

  fn read(mut self) -> WrittenDefinition {
    match self.get_model() {
      Some(visual) => {
        self.hud.write("visual", visual);

        if let Some(error) = self.models.find_error(visual) {
          self.note(
            HudModelMotions::MODEL_KEY,
            format!("names a model whose motions do not all read ({error}), so none it lacks is written as `idle`"),
          );
        }
      }
      None => self.note(
        HudModelMotions::MODEL_KEY,
        "is missing, so the game refuses it until its `visual` is written",
      ),
    }

    self.hud.write(
      "is_full_shot_motion",
      self.section.get_bool("rpm_anim_fix") != Some(false),
    );
    self.write_placement();

    // A launcher without a point of its own fires from the gun's.
    let (bone_key, point_key) = if self.look == WeaponHudLook::Launcher && self.section.contains_key("fire_bone2") {
      ("fire_bone2", "fire_point2")
    } else {
      ("fire_bone", "fire_point")
    };

    if let Some(bone) = self.section.get(bone_key) {
      let offset: ConfigVector = self.read_required(point_key, point_key);

      self.hud.start_part("fire_point");
      self
        .hud
        .write("bone", if bone.is_empty() { Self::FIRE_BONE } else { bone });
      self.hud.write("offset", offset);
    }

    self.write_motions();

    self.hud.finish()
  }

  /// Returns the first-person model as the config names it.
  fn get_model(&self) -> Option<&'a str> {
    self
      .section
      .get(HudModelMotions::MODEL_KEY)
      .filter(|model| !model.is_empty())
  }

  /// Writes the placement of the hands and the weapon, preferring the widescreen lines.
  fn write_placement(&mut self) {
    self.hud.start_part("placement");

    let (aim_position, aim_rotation) = if self.look == WeaponHudLook::Launcher {
      ("gl_hud_offset_pos", "gl_hud_offset_rot")
    } else {
      ("aim_hud_offset_pos", "aim_hud_offset_rot")
    };
    let is_aimed: bool = !matches!(self.look, WeaponHudLook::Thrown | WeaponHudLook::Melee);

    for (field, key, is_required) in [
      ("hands.position", "hands_position", true),
      ("hands.orientation", "hands_orientation", true),
      ("item.position", "item_position", true),
      ("item.orientation", "item_orientation", true),
      ("rest_offset.position", "base_hud_offset_pos", false),
      ("rest_offset.rotation", "base_hud_offset_rot", false),
      ("aim_offset.position", aim_position, is_aimed),
      ("aim_offset.rotation", aim_rotation, is_aimed),
    ] {
      let widescreen: String = format!("{key}_16x9");
      let plain: Option<&str> = self.section.get(key);
      let source: &str = if self.section.contains_key(&widescreen) {
        &widescreen
      } else {
        key
      };

      if !is_required && source == key && plain.is_none() {
        continue;
      }

      let value: ConfigVector = self.read_required(source, key);

      self.hud.write(field, value);
    }

    self
      .hud
      .write("anchor", self.section.get("attach_place_idx").unwrap_or("0"));
  }

  /// Writes each motion the game plays. A double barrel names one for every count of rounds, so those that are the same
  /// as with both barrels loaded are left out.
  fn write_motions(&mut self) {
    let is_double_barrel: bool = self.class == Some(FirearmClass::DoubleBarrel);
    let parts: &[(&str, &[(&str, &str)])] = match self.look {
      WeaponHudLook::WithLauncher => &Self::WITH_LAUNCHER_MOTIONS,
      WeaponHudLook::Launcher => &Self::LAUNCHER_MOTIONS,
      WeaponHudLook::Thrown => &Self::THROWN_MOTIONS,
      WeaponHudLook::Melee => &Self::MELEE_MOTIONS,
      WeaponHudLook::Bare if is_double_barrel => &Self::BARREL_MOTIONS,
      WeaponHudLook::Bare => &Self::MOTIONS,
    };
    let mut full: BTreeMap<&str, &str> = BTreeMap::new();

    for (index, (part, motions)) in parts.iter().enumerate() {
      self.hud.start_part(part);

      for (field, key) in *motions {
        let Some(line) = self.section.get(key) else {
          continue;
        };

        if is_double_barrel && full.get(field) == Some(&line) {
          continue;
        }

        // The first of a field's keys counts.
        if index == 0 && !line.is_empty() && full.insert(field, line).is_some() {
          continue;
        }

        self.write_motion(field, key, line);
      }
    }
  }

  /// Writes the motion of `line` as `field`: the hands' motion, the weapon's when it plays another, its speed and its
  /// early end. X-Ray plays the idle motion of a weapon without the hands' one, which the text then says.
  fn write_motion(&mut self, field: &str, key: &str, line: &str) {
    let items: Vec<&str> = line.split(',').map(str::trim).collect();
    let motion: &str = items.first().copied().unwrap_or_default();

    if motion.is_empty() {
      self.note(key, "names no motion, so it is left out");

      return;
    }

    self.hud.write(&format!("{field}.motion"), motion);

    let item_motion: Option<&str> = match items.get(1).filter(|item| !item.is_empty() && **item != motion) {
      Some(item_motion) => Some(item_motion),
      None => self
        .get_model()
        .filter(|model| self.models.is_idle_during(model, motion))
        .map(|_| HudMotion::ITEM_FALLBACK),
    };

    if let Some(item_motion) = item_motion {
      self.hud.write(&format!("{field}.item_motion"), item_motion);
    }

    for (part, index, default) in [("speed", 2, 1.0), ("early_end", 3, 0.0)] {
      let number: f32 = items
        .get(index)
        .filter(|number| !number.is_empty())
        .map_or(0.0, |number| self.section.read_item_f32(key, number));

      if number < 0.0 {
        self.note(
          key,
          format!("has a `{part}` of {number}, below 0, so it is written as {default}"),
        );
      }

      // 0 means the default, for the speed and the early end alike.
      self
        .hud
        .write(&format!("{field}.{part}"), if number > 0.0 { number } else { default });
    }
  }

  /// Returns the numbers of `source`, or zeroes with a note on `key` when they are missing.
  fn read_required(&mut self, source: &str, key: &str) -> ConfigVector {
    ConfigVector::read(self.section, source).unwrap_or_else(|| {
      self.note(key, "is no three numbers, so it is written as nothing");

      ConfigVector::default()
    })
  }

  fn note(&mut self, key: &str, message: impl Into<String>) {
    self.notes.push(DefinitionImportNote::of_key(self.name, key, message));
  }
}
