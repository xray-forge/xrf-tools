use std::fmt::Display;

use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, Section};
use xrf_spawn::{AlifeClass, ClsId};
use xrf_weapon::{WeaponAddon, WeaponAddonKind, WeaponAddonStatus, WeaponAddons};

use crate::import::definition_import_file::DefinitionImportFile;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// One firearm section being read, as `CWeapon::Load`, `CShootingObject::Load` and the firearm classes' loads read it.
pub(crate) struct WeaponImport<'a> {
  /// The section's name.
  name: &'a str,
  section: &'a Section,
  /// How it loads, by the word the game knows it by.
  kind: &'static str,
  text: &'a mut DefinitionText,
  notes: &'a mut Vec<DefinitionImportNote>,
}

impl WeaponImport<'_> {
  /// The file firearms are written to, under a tree's `definitions`.
  const PATH: &'static str = "weapons/firearms.ltx";

  const MAGAZINED: &'static str = "magazined";

  /// Rounds a minute standing in for a rate that is missing or not above nothing.
  const FALLBACK_RATE: f32 = 600.0;

  /// Reads every firearm section of `system` in its order, those taking ammo of `ammo`, the names defined; no file
  /// where there is none.
  ///
  /// # Errors
  ///
  /// Returns an error when a value would not read back from the file as it is.
  pub(crate) fn read_all(
    system: &Ltx,
    ammo: &BTreeSet<String>,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> XrfResult<Option<DefinitionImportFile>> {
    let mut text: DefinitionText = DefinitionText::default();
    let mut names: BTreeSet<String> = BTreeSet::new();

    for (name, section) in system {
      let Some(class) = section.get("class").and_then(ClsId::from_class_name) else {
        continue;
      };
      let Some(kind) = Self::get_kind(&class) else {
        if AlifeClass::from_cls_id(&class).is_weapon() && section.get("ammo_class").is_some() {
          notes.push(DefinitionImportNote::of_section(
            name,
            "is no firearm the game fires yet, so it is written as an item alone",
          ));
        }

        continue;
      };

      // A name written before is told of with its item.
      if names.insert(DefinitionText::get_name(name)) {
        WeaponImport {
          name,
          section,
          kind,
          text: &mut text,
          notes,
        }
        .write(system, ammo);
      }
    }

    if names.is_empty() {
      return Ok(None);
    }

    text.into_file(Self::PATH).map(Some)
  }

  /// Returns the word for how a firearm of `class` loads; `None` for one the game does not fire.
  const fn get_kind(class: &ClsId) -> Option<&'static str> {
    match class {
      ClsId::WpAk74
      | ClsId::WpLR300
      | ClsId::WpPM
      | ClsId::WpHPSA
      | ClsId::WpSVD
      | ClsId::WpSVU
      | ClsId::WpVAL
      | ClsId::WpGroza => Some(Self::MAGAZINED),
      ClsId::WpAshTG => Some("shotgun"),
      ClsId::WpBM16 => Some("double_barrel"),
      _ => None,
    }
  }

  /// Writes the firearm, leaving out what stands at the game's default.
  fn write(&mut self, system: &Ltx, ammo: &BTreeSet<String>) {
    let name: String = DefinitionText::get_name(self.name);

    self.text.push_header(&format!("weapon.{name}"));
    self.text.push_field("kind", self.kind);
    self.write_ammo(ammo);
    self.write_magazine_size();
    self.push_part("fire");
    self.write_fire();
    self.write_reload();
    self.push_part("bullet");
    self.write_bullet();
    self.push_part("dispersion");
    self.write_required("base", "fire_dispersion_base", 0.0);
    self.write_optional("worn_factor", "fire_dispersion_condition_factor", 0.0);
    self.write_optional("crosshair_time", "crosshair_inertion", 5.91);

    for (field, key) in [
      ("holder.base", "PDM_disp_base"),
      ("holder.velocity", "PDM_disp_vel_factor"),
      ("holder.acceleration", "PDM_disp_accel_factor"),
      ("holder.crouch", "PDM_disp_crouch"),
      ("holder.crouch_still", "PDM_disp_crouch_no_acc"),
      ("holder.buckshot", "PDM_disp_buckshot"),
    ] {
      self.write_optional(field, key, 1.0);
    }

    self.push_part("recoil");
    self.write_recoil();
    self.push_part("misfire");
    self.write_required("start_condition", "misfire_start_condition", 1.0);
    self.write_optional("end_condition", "misfire_end_condition", 0.0);
    self.write_optional("start_probability", "misfire_start_prob", 0.0);
    self.write_required("end_probability", "misfire_end_prob", 0.0);
    self.push_part("wear");
    self.write_required("first_shot", "condition_shot_dec", 0.0);

    if let Some(next_shot) = self.section.get_f32("condition_queue_shot_dec")
      && self.section.get_f32("condition_shot_dec") != Some(next_shot)
    {
      self.text.push_field("next_shot", next_shot);
    }

    self.write_addons(system);
  }

  /// Writes the addons it takes, as `xrf-weapon` reads them for every viewer; nothing where it takes none.
  fn write_addons(&mut self, system: &Ltx) {
    let name: &str = self.name;
    let notes: &mut Vec<DefinitionImportNote> = self.notes;
    let addons: WeaponAddons = WeaponAddons::read(system, name, &mut |key, problem| {
      notes.push(DefinitionImportNote {
        section: String::from(name),
        key: Some(String::from(key)),
        message: format!("{problem}, so no addon is written of it"),
      });
    });
    let mut fields: Vec<(String, String)> = Vec::new();

    for slot in addons.slots {
      let field: &str = match slot.kind {
        WeaponAddonKind::Scope => "scope",
        WeaponAddonKind::Silencer => "silencer",
        WeaponAddonKind::GrenadeLauncher => "grenade_launcher",
      };

      if slot.status == WeaponAddonStatus::Permanent {
        fields.push((format!("{field}.is_built_in"), String::from("true")));
      }

      let items: Vec<WeaponAddon> = slot
        .addons
        .into_iter()
        .filter(|addon| self.is_addon_item(system, &addon.section))
        .collect();

      for (index, WeaponAddon { section, offset }) in items.into_iter().enumerate() {
        let fit: String = format!("{field}.fits.{}", index + 1);

        fields.push((format!("{fit}.item"), DefinitionText::get_name(&section)));

        for (axis, cells) in [("picture_x", offset.x), ("picture_y", offset.y)] {
          if cells != 0.0 {
            fields.push((format!("{fit}.{axis}"), cells.to_string()));
          }
        }
      }
    }

    if self.section.get_bool("modular_attachments") == Some(true) {
      fields.push((String::from("is_scope_own_model"), String::from("true")));
    }

    if !fields.is_empty() {
      self.push_part("addons");

      for (field, value) in fields {
        self.text.push_field(&field, value);
      }
    }
  }

  /// Returns whether `section` makes an item, noting one that makes none, as the game would refuse it.
  fn is_addon_item(&mut self, system: &Ltx, section: &str) -> bool {
    let is_item: bool = system
      .section(section)
      .and_then(|section| section.get("class"))
      .and_then(ClsId::from_class_name)
      .is_some_and(|class| AlifeClass::from_cls_id(&class).is_inventory_item());

    if !is_item {
      self.notes.push(DefinitionImportNote::of_section(
        self.name,
        &format!("takes the addon '{section}', which is no item, so it is left out"),
      ));
    }

    is_item
  }

  /// Writes the ammo it takes, but for that nothing defines.
  fn write_ammo(&mut self, ammo: &BTreeSet<String>) {
    let mut taken: Vec<String> = Vec::new();
    let sections = self
      .section
      .get("ammo_class")
      .unwrap_or_default()
      .split(',')
      .map(str::trim);

    for section in sections.filter(|section| !section.is_empty()) {
      let name: String = DefinitionText::get_name(section);

      if ammo.contains(&name) {
        taken.push(name);
      } else {
        self.note(
          "ammo_class",
          format!("'{section}' is no ammo section, so it is left out"),
        );
      }
    }

    if taken.is_empty() {
      self.note(
        "ammo_class",
        "names no ammo, so the game refuses it until its `ammo` is written",
      );
    } else {
      self.text.push_field("ammo", taken.join(", "));
    }
  }

  fn write_magazine_size(&mut self) {
    let size: f32 = self.section.get_f32("ammo_mag_size").unwrap_or(0.0).trunc();

    if size < 1.0 {
      self.note("ammo_mag_size", "holds no round, so it is written with one");
    }

    self
      .text
      .push_field("magazine_size", size.clamp(1.0, f32::from(u16::MAX)));
  }

  /// Writes how fast and in which modes it fires.
  fn write_fire(&mut self) {
    let rate: f32 = self
      .section
      .get_f32("rpm")
      .filter(|rate| *rate > 0.0)
      .unwrap_or_else(|| {
        self.note(
          "rpm",
          format!("fires nothing, so it is written as {}", Self::FALLBACK_RATE),
        );

        Self::FALLBACK_RATE
      });

    self.text.push_field("rate", rate);

    if let Some(burst_rate) = self
      .section
      .get_f32("rpm_mode_2")
      .filter(|burst_rate| *burst_rate > 0.0 && *burst_rate != rate)
    {
      self.text.push_field("burst_rate", burst_rate);
    }

    let modes: Vec<String> = self.read_modes();

    if !modes.is_empty() {
      self.text.push_field("modes", modes.join(", "));
    }

    if self.section.get_bool("cycle_down") == Some(true) {
      self.text.push_field("is_burst_rate_first", true);
    }
  }

  /// Writes how a shotgun loads, where not as the game's default.
  fn write_reload(&mut self) {
    let reload: Vec<&str> = [
      ("is_by_round", "tri_state_reload"),
      ("is_empty_close", "bas_state_reload"),
    ]
    .into_iter()
    .filter(|(_, key)| self.kind != Self::MAGAZINED && self.section.get_bool(key) == Some(true))
    .map(|(field, _)| field)
    .collect();

    if !reload.is_empty() {
      self.push_part("reload");

      for field in reload {
        self.text.push_field(field, true);
      }
    }
  }

  /// Returns the game's word for each of `fire_modes`.
  fn read_modes(&mut self) -> Vec<String> {
    let mut modes: Vec<String> = Vec::new();

    for mode in self
      .section
      .get("fire_modes")
      .unwrap_or_default()
      .split(',')
      .map(str::trim)
    {
      match mode.parse::<i8>() {
        Ok(-1) => modes.push(String::from("automatic")),
        Ok(1) => modes.push(String::from("single")),
        Ok(shots) if shots > 1 => modes.push(shots.to_string()),
        _ if mode.is_empty() => {}
        _ => self.note(
          "fire_modes",
          format!("'{mode}' is no count of shots, so it is left out"),
        ),
      }
    }

    modes
  }

  fn write_bullet(&mut self) {
    // The master's first, then the veteran's, the stalker's and the novice's.
    let powers: Vec<f32> = self
      .section
      .get("hit_power")
      .unwrap_or_default()
      .split(',')
      .map(|power| power.trim().parse::<f32>().unwrap_or(0.0))
      .collect();
    let master: f32 = powers.first().copied().unwrap_or(0.0);

    self.write_required("speed", "bullet_speed", 0.0);
    self.write_required("distance", "fire_distance", 0.0);

    if self.section.get("hit_power").is_none() {
      self.note("hit_power", "is missing, so it is written as 0");
    }

    self.text.push_field("hit_power", master);

    for (field, index) in [
      ("novice_hit_power", 3),
      ("stalker_hit_power", 2),
      ("veteran_hit_power", 1),
    ] {
      if let Some(power) = powers.get(index).filter(|power| **power != master) {
        self.text.push_field(field, power);
      }
    }

    self.write_required("impulse", "hit_impulse", 0.0);
    self.write_optional("armor_piercing_factor", "ap_modifier", 1.0);
    // X-Ray reads one for each difficulty and answers the novice's at every one (`CWeapon::hit_probability`).
    self.write_optional("hit_probability", "hit_probability_gd_novice", 1.0);
  }

  /// Writes the recoil from the hip, then what differs of it down the sights.
  fn write_recoil(&mut self) {
    self.write_magnitude("relax_speed", "cam_relax_speed");
    self.write_required("dispersion", "cam_dispersion", 0.0);
    self.write_optional("dispersion_increment", "cam_dispersion_inc", 0.0);

    if let Some(fraction) = self
      .section
      .get_f32("cam_dispersion_frac")
      .map(f32::abs)
      .filter(|it| *it != 0.7)
    {
      self.text.push_field("dispersion_fraction", fraction);
    }

    self.write_magnitude("max_vertical", "cam_max_angle");
    self.write_magnitude("max_horizontal", "cam_max_angle_horz");
    self.write_required("step_horizontal", "cam_step_angle_horz", 0.0);

    if self.section.get_f32("cam_return").is_some_and(|it| it.trunc() != 1.0) {
      self.text.push_field("is_returning", false);
    }

    let zoom: Vec<(&str, f32)> = [
      ("relax_speed", "cam_relax_speed", true),
      ("dispersion", "cam_dispersion", false),
      ("dispersion_increment", "cam_dispersion_inc", false),
      ("dispersion_fraction", "cam_dispersion_frac", true),
      ("max_vertical", "cam_max_angle", true),
      ("max_horizontal", "cam_max_angle_horz", true),
      ("step_horizontal", "cam_step_angle_horz", false),
    ]
    .into_iter()
    .filter_map(|(field, key, is_magnitude)| {
      let zoom: f32 = self.section.get_f32(&format!("zoom_{key}"))?;

      (self.section.get_f32(key) != Some(zoom)).then(|| (field, if is_magnitude { zoom.abs() } else { zoom }))
    })
    .collect();

    if !zoom.is_empty() {
      self.push_part("zoom_recoil");

      for (field, value) in zoom {
        self.text.push_field(field, value);
      }
    }
  }

  fn push_part(&mut self, part: &str) {
    self
      .text
      .push_part(&format!("weapon.{}.{part}", DefinitionText::get_name(self.name)));
  }

  /// Writes the number of `key`, which X-Ray requires, as `field`: `fallback`, noted, where it is missing.
  fn write_required(&mut self, field: &str, key: &str, fallback: f32) {
    let value: f32 = self.section.get_f32(key).unwrap_or_else(|| {
      self.note(key, format!("is missing, so it is written as {fallback}"));

      fallback
    });

    self.text.push_field(field, value);
  }

  /// Writes the number of `key`, which X-Ray requires and takes without its sign.
  fn write_magnitude(&mut self, field: &str, key: &str) {
    if self.section.get_f32(key).is_none() {
      self.note(key, "is missing, so it is written as 0");
    }

    self
      .text
      .push_field(field, self.section.get_f32(key).unwrap_or(0.0).abs());
  }

  /// Writes the number of `key` as `field`; nothing where it is missing or the game's `default`.
  fn write_optional(&mut self, field: &str, key: &str, default: f32) {
    if let Some(value) = self.section.get_f32(key).filter(|value| *value != default) {
      self.text.push_field(field, value);
    }
  }

  fn note(&mut self, key: &str, message: impl Display) {
    self.notes.push(DefinitionImportNote {
      section: String::from(self.name),
      key: Some(String::from(key)),
      message: message.to_string(),
    });
  }
}
