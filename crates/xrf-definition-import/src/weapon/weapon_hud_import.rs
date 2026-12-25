use std::fmt::Display;

use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, Section};

use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::weapon::config_vector::ConfigVector;

/// One hud section being read, as `hud_item_measures::load` and `player_hud_motion_container::load` read it.
pub(crate) struct WeaponHudImport<'a> {
  /// The section's name.
  name: &'a str,
  section: &'a Section,
  text: &'a mut DefinitionText,
  notes: &'a mut Vec<DefinitionImportNote>,
}

impl WeaponHudImport<'_> {
  /// The file huds are written to, under a tree's `definitions`.
  const PATH: &'static str = "weapons/huds.ltx";

  /// The bone a `fire_bone` line naming none fires from.
  const FIRE_BONE: &'static str = "wpn_body";

  /// Each motion's field and the key it is read from.
  const MOTIONS: [(&'static str, &'static str); 41] = [
    ("draw", "anm_show"),
    ("draw_empty", "anm_show_empty"),
    ("draw_0", "anm_show_0"),
    ("draw_1", "anm_show_1"),
    ("draw_2", "anm_show_2"),
    ("holster", "anm_hide"),
    ("holster_empty", "anm_hide_empty"),
    ("holster_0", "anm_hide_0"),
    ("holster_1", "anm_hide_1"),
    ("holster_2", "anm_hide_2"),
    ("idle", "anm_idle"),
    ("idle_empty", "anm_idle_empty"),
    ("idle_0", "anm_idle_0"),
    ("idle_1", "anm_idle_1"),
    ("idle_2", "anm_idle_2"),
    ("aim", "anm_idle_aim"),
    ("aim_empty", "anm_idle_aim_empty"),
    ("aim_0", "anm_idle_aim_0"),
    ("aim_1", "anm_idle_aim_1"),
    ("aim_2", "anm_idle_aim_2"),
    ("aim_start", "anm_idle_aim_start"),
    ("aim_start_empty", "anm_idle_aim_start_empty"),
    ("aim_end", "anm_idle_aim_end"),
    ("aim_end_empty", "anm_idle_aim_end_empty"),
    ("shot", "anm_shots"),
    ("shot_aimed", "anm_shots_aim"),
    ("last_shot", "anm_shot_l"),
    ("last_shot_aimed", "anm_shots_aim_l"),
    ("shot_1", "anm_shot_1"),
    ("shot_2", "anm_shot_2"),
    ("reload", "anm_reload"),
    ("reload_empty", "anm_reload_empty"),
    ("reload_jammed", "anm_reload_misfire"),
    ("reload_1", "anm_reload_1"),
    ("reload_2", "anm_reload_2"),
    ("switch_mode", "anm_switch_mode"),
    ("switch_mode_empty", "anm_switch_mode_empty"),
    ("open", "anm_open"),
    ("add_cartridge", "anm_add_cartridge"),
    ("close", "anm_close"),
    ("close_empty", "anm_close_empty"),
  ];

  /// Reads each of the sections `huds` in the order of `system`; no file where there is none.
  ///
  /// # Errors
  ///
  /// Returns an error when a value would not read back from the file as it is.
  pub(crate) fn read_all(
    system: &Ltx,
    huds: &BTreeSet<String>,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> XrfResult<Option<DefinitionImportFile>> {
    let mut text: DefinitionText = DefinitionText::default();
    let mut names: BTreeSet<String> = BTreeSet::new();

    for (name, section) in system {
      if !huds.contains(name) {
        continue;
      }

      if names.insert(DefinitionText::get_name(name)) {
        WeaponHudImport {
          name,
          section,
          text: &mut text,
          notes,
        }
        .write();
      } else {
        notes.push(DefinitionImportNote::of_section(
          name,
          "takes the name of a hud written before it, so it is left out",
        ));
      }
    }

    if names.is_empty() {
      return Ok(None);
    }

    text.into_file(Self::PATH).map(Some)
  }

  /// Writes the hud, leaving out what stands at the game's default.
  fn write(&mut self) {
    let name: String = DefinitionText::get_name(self.name);

    self.text.push_header(&format!("weapon_hud.{name}"));

    match self.section.get("item_visual").filter(|visual| !visual.is_empty()) {
      Some(visual) => self.text.push_field("visual", visual),
      None => self.note(
        "item_visual",
        "is missing, so the game refuses it until its `visual` is written",
      ),
    }

    if self.section.get_bool("rpm_anim_fix") == Some(false) {
      self.text.push_field("is_full_shot_motion", false);
    }

    self.write_placement(&name);

    if let Some(bone) = self.section.get("fire_bone") {
      let offset: ConfigVector = self.read_required("fire_point", "fire_point");

      self.text.push_part(&format!("weapon_hud.{name}.fire_point"));

      if !bone.is_empty() && bone != Self::FIRE_BONE {
        self.text.push_field("bone", bone);
      }

      self.text.push_field("offset", offset);
    }

    self.write_motions(&name);
  }

  /// Writes where the hands and the weapon stand, by the widescreen lines where the section has them.
  fn write_placement(&mut self, name: &str) {
    let mut fields: Vec<(&str, String)> = Vec::new();

    for (field, key, is_required) in [
      ("hands.position", "hands_position", true),
      ("hands.orientation", "hands_orientation", true),
      ("item.position", "item_position", true),
      ("item.orientation", "item_orientation", true),
      ("rest_offset.position", "base_hud_offset_pos", false),
      ("rest_offset.rotation", "base_hud_offset_rot", false),
      ("aim_offset.position", "aim_hud_offset_pos", true),
      ("aim_offset.rotation", "aim_hud_offset_rot", true),
    ] {
      let widescreen: String = format!("{key}_16x9");
      let source: &str = if self.section.get(&widescreen).is_some() {
        &widescreen
      } else {
        key
      };

      if !is_required && self.section.get(source).is_none() {
        continue;
      }

      let value: ConfigVector = self.read_required(source, key);

      if !value.is_zero() {
        fields.push((field, value.to_string()));
      }
    }

    if let Some(anchor) = self.section.get("attach_place_idx").filter(|anchor| *anchor != "0") {
      fields.push(("anchor", String::from(anchor)));
    }

    if !fields.is_empty() {
      self.text.push_part(&format!("weapon_hud.{name}.placement"));

      for (field, value) in fields {
        self.text.push_field(field, value);
      }
    }
  }

  /// Writes each motion the game plays: the hands', the weapon's where it differs, and how fast and how early it ends.
  fn write_motions(&mut self, name: &str) {
    self.text.push_part(&format!("weapon_hud.{name}.motions"));

    for (field, key) in Self::MOTIONS {
      let Some(line) = self.section.get(key) else {
        continue;
      };
      let items: Vec<&str> = line.split(',').map(str::trim).collect();
      let motion: &str = items.first().copied().unwrap_or_default();

      if motion.is_empty() {
        self.note(key, "names no motion, so it is left out");

        continue;
      }

      self.text.push_field(&format!("{field}.motion"), motion);

      if let Some(item_motion) = items.get(1).filter(|item| !item.is_empty() && **item != motion) {
        self.text.push_field(&format!("{field}.item_motion"), item_motion);
      }

      for (part, index, default) in [("speed", 2, 1.0), ("early_end", 3, 0.0)] {
        let number: Option<f32> = items.get(index).and_then(|number| number.parse().ok());

        // 0 leaves the motion as it is, for its speed as for its end.
        if let Some(number) = number.filter(|number| *number != 0.0 && *number != default) {
          self.text.push_field(&format!("{field}.{part}"), number);
        }
      }
    }
  }

  /// Returns the numbers of `source`; none, noted as `key`, where they are missing.
  fn read_required(&mut self, source: &str, key: &str) -> ConfigVector {
    ConfigVector::read(self.section, source).unwrap_or_else(|| {
      self.note(key, "is no three numbers, so it is written as nothing");

      ConfigVector::default()
    })
  }

  fn note(&mut self, key: &str, message: impl Display) {
    self.notes.push(DefinitionImportNote {
      section: String::from(self.name),
      key: Some(String::from(key)),
      message: message.to_string(),
    });
  }
}
