use xray_spawn::AlifeClass;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_config::SectionNames;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_weapons::WeaponDefinition;
use xrf_weapon::{WeaponAddonKind, WeaponAddonStatus};

use crate::entity::imported_references::ImportedReferences;
use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::config_vector::ConfigVector;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_section::ObjectSection;
use crate::import::object_sections::ObjectSections;
use crate::sound::sound_definition_import::SoundDefinitionImport;
use crate::weapon::firearm_class::FirearmClass;
use crate::weapon::launched_projectiles::LaunchedProjectiles;
use crate::weapon::weapon_hud_look::WeaponHudLook;
use crate::weapon::weapon_hud_use::WeaponHudUse;
use crate::weapon::weapon_launcher_import::WeaponLauncherImport;
use crate::weapon::weapon_mount_import::WeaponMountImport;
use crate::weapon::weapon_sight_import::WeaponSightImport;
use crate::weapon::weapon_sound_import::WeaponSoundImport;
use crate::weapon::weapon_strike_import::WeaponStrikeImport;

/// Import of one firearm section, read as `CWeapon::Load`, `CShootingObject::Load` and the firearm classes do.
pub(crate) struct WeaponImport<'a> {
  /// Name of the section.
  pub(crate) name: &'a str,
  pub(crate) section: ConfigSection<'a>,
  pub(crate) class: FirearmClass,
  /// Whether a silencer is built in or may be fitted.
  pub(crate) silencer: Option<WeaponAddonStatus>,
  /// Whether a scope is built in or may be fitted.
  pub(crate) scope: Option<WeaponAddonStatus>,
  pub(crate) weapon: DefinitionWriter,
  pub(crate) sounds: &'a mut SoundDefinitionImport,
  pub(crate) notes: &'a mut Vec<DefinitionImportNote>,
}

impl WeaponImport<'_> {
  /// File for firearms, under a tree's `definitions`.
  const PATH: &'static str = "weapons/firearms.ltx";

  /// Keys of a firearm's bullets.
  const BULLET_KEYS: [&'static str; 6] = [
    "bullet_speed",
    "fire_distance",
    "hit_power",
    "hit_impulse",
    "ap_modifier",
    "hit_probability_gd_novice",
  ];

  /// Rate used when a section's is missing or not above 0, in rounds a minute.
  const FALLBACK_RATE: f32 = 600.0;

  /// Default first-person field of view, as a share of [`LENS_DEGREES`](Self::LENS_DEGREES).
  const LENS_SHARE: f32 = 0.45;

  /// Vertical first-person field of view at a share of one, in degrees.
  const LENS_DEGREES: f32 = 83.0;

  /// Reads every firearm of `items`, whose attachments are in `mounts` and whose rounds launch `projectiles`, with the
  /// launchers under their barrels. Returns what they need of each hud section, the file and the names of the
  /// launchers, and adds each firearm to `references`.
  pub(crate) fn read_all(
    config: &ConfigReader<'_>,
    items: &ObjectSections<'_>,
    mounts: &WeaponMountImport,
    projectiles: &LaunchedProjectiles,
    references: &mut ImportedReferences,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> (BTreeMap<String, WeaponHudUse>, DefinitionText, BTreeSet<String>) {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);
    let mut huds: BTreeMap<String, WeaponHudUse> = BTreeMap::new();
    let mut launchers: WeaponLauncherImport<'_> = WeaponLauncherImport::new(config, items, mounts, projectiles);

    for ObjectSection {
      name,
      definition_name,
      section,
      class,
      alife_class,
    } in items.iter()
    {
      let Some(firearm_class) = section.get("class").and_then(FirearmClass::read) else {
        if alife_class.is_weapon() && !WeaponStrikeImport::is_knife(class) && section.get("ammo_class").is_some() {
          notes.push(DefinitionImportNote::of_section(
            name,
            "is no firearm the game fires yet, so it is written as an item alone",
          ));
        }

        continue;
      };

      let weapon: WrittenDefinition = WeaponImport {
        name,
        section: *section,
        class: firearm_class,
        silencer: mounts.find_status(definition_name, WeaponAddonKind::Silencer),
        scope: mounts.find_status(definition_name, WeaponAddonKind::Scope),
        weapon: DefinitionWriter::new::<WeaponDefinition>(),
        sounds: &mut references.sounds,
        notes,
      }
      .read(definition_name, &mut launchers, &mut huds);

      references.add(definition_name, "weapon", definition_name);
      text.push(definition_name, &weapon);
    }

    let launchers: BTreeMap<String, WrittenDefinition> = launchers.take();

    for (name, launcher) in &launchers {
      text.push(name, launcher);
    }

    (huds, text, launchers.into_keys().collect())
  }

  /// Reads the firearm of the definition name `name`, and adds its launcher to `launchers` and its hud section to
  /// `huds`.
  fn read(
    mut self,
    name: &str,
    launchers: &mut WeaponLauncherImport<'_>,
    huds: &mut BTreeMap<String, WeaponHudUse>,
  ) -> WrittenDefinition {
    let config: &ConfigReader<'_> = launchers.config;
    let projectiles: &LaunchedProjectiles = launchers.projectiles;
    let launcher: Option<WeaponAddonStatus> = launchers.find_status(name, self.section);

    let hud: Option<String> = self.write_hud(config, launcher, huds);

    self.weapon.start_part("gun");
    self
      .weapon
      .write("is_suppressed", self.silencer == Some(WeaponAddonStatus::Permanent));
    let rounds: Vec<&str> = self.write_ammo(launchers.items, "ammo_class");
    let launching: usize = rounds.iter().filter(|round| projectiles.find(round).is_some()).count();

    self.write_magazine_size();

    self.weapon.start_part("gun.fire");
    self.write_fire();
    self.write_reload();

    if launching == 0 || launching < rounds.len() {
      self.weapon.start_part("gun.bullet");
      self.write_bullet();
    } else {
      self.section.skip(&Self::BULLET_KEYS);
    }

    if launching > 0 {
      self.weapon.start_part("gun.launch");
      self.write_required("speed", "launch_speed", 0.0);
      self
        .weapon
        .write("is_drop_compensated", self.class == FirearmClass::GrenadeLauncher);
    }

    self.write_dispersion();
    self.weapon.start_part("gun.recoil");
    self.write_recoil();
    self.weapon.start_part("gun.misfire");
    self.write_required("start_condition", "misfire_start_condition", 1.0);
    self.write_optional("end_condition", "misfire_end_condition", 0.0);
    self.write_optional("start_probability", "misfire_start_prob", 0.0);
    self.write_required("end_probability", "misfire_end_prob", 0.0);
    self.weapon.start_part("gun.wear");
    self.write_required("first_shot", "condition_shot_dec", 0.0);

    if let Some(next_shot) = self.section.get_f32("condition_queue_shot_dec")
      && self.section.get_f32("condition_shot_dec") != Some(next_shot)
    {
      self.weapon.write("next_shot", next_shot);
    }

    self.write_aim();

    if self.section.get_bool("zoom_enabled") == Some(true) {
      WeaponSightImport {
        section: self.section,
        is_scope: self.scope == Some(WeaponAddonStatus::Permanent),
        // `CWeaponRPG7::Load` gives its built-in scope a key of its own.
        key: if self.class == FirearmClass::RocketLauncher {
          "max_zoom_factor"
        } else {
          WeaponSightImport::KEY
        },
      }
      .write(&mut self.weapon, self.notes);
    }

    self.write_muzzle("gun.muzzle", "");

    let is_suppressible: bool = matches!(
      self.silencer,
      Some(WeaponAddonStatus::Permanent | WeaponAddonStatus::Attachable)
    );

    if is_suppressible {
      self.write_suppressed_muzzle();
    }

    WeaponSoundImport {
      name: self.name,
      section: self.section,
      config,
      is_suppressible,
      is_double_barrel: self.class == FirearmClass::DoubleBarrel,
      has_launcher: launcher.is_some(),
    }
    .write(&mut self.weapon, self.sounds, self.notes);

    if let Some(status) = launcher {
      let huds: Option<(String, String)> = hud.map(|hud| {
        (
          WeaponHudLook::WithLauncher.get_name(&hud),
          WeaponHudLook::Launcher.get_name(&hud),
        )
      });

      launchers.write(&mut self, name, status, huds);
    }

    self.weapon.finish()
  }

  /// Writes the hud and the first-person field of view of a gun whose launcher is `launcher`, and returns the
  /// definition name of its hud section.
  fn write_hud(
    &mut self,
    config: &ConfigReader<'_>,
    launcher: Option<WeaponAddonStatus>,
    huds: &mut BTreeMap<String, WeaponHudUse>,
  ) -> Option<String> {
    let own: WeaponHudLook = if launcher == Some(WeaponAddonStatus::Permanent) {
      WeaponHudLook::WithLauncher
    } else {
      WeaponHudLook::Bare
    };
    let hud: &str = self.section.get("hud").unwrap_or_default();

    let name: Option<String> = config
      .find(hud)
      .map(|hud| SectionNames::get_name(hud.get_name()).into_owned());

    if let (Some(hud), Some(name)) = (config.find(hud), &name) {
      let hud: &str = hud.get_name();
      let used: &mut WeaponHudUse = huds.entry(String::from(hud)).or_insert_with(|| WeaponHudUse {
        class: Some(self.class),
        looks: BTreeSet::new(),
      });
      let first: Option<FirearmClass> = used.class;

      used.looks.insert(own);

      if launcher.is_some() {
        used
          .looks
          .extend([WeaponHudLook::WithLauncher, WeaponHudLook::Launcher]);
      }

      if let Some(first) = first
        && (first == FirearmClass::DoubleBarrel) != (self.class == FirearmClass::DoubleBarrel)
      {
        self.note(
          "hud",
          format!(
            "[{hud}] is read for {first:?}, a gun before this one, so motions of this one's class may be missing"
          ),
        );
      }

      self.weapon.write("hud", own.get_name(name));
    } else {
      self.note(
        "hud",
        "names no hud section, so the game refuses it until its `hud` is written",
      );
    }

    self
      .weapon
      .write("hud_field_of_view", Self::get_hud_field_of_view(self.section));

    name
  }

  /// Returns the first-person field of view of the weapon of `section`, in degrees. In `CHudItem::GetBaseHudFov` a
  /// share of 0 means the default, and the modifier is added to either.
  pub(crate) fn get_hud_field_of_view(section: ConfigSection<'_>) -> f32 {
    let share: f32 = section
      .get_f32("hud_fov")
      .filter(|share| *share != 0.0)
      .unwrap_or(Self::LENS_SHARE)
      + section.get_f32("hud_fov_addition_modifier").unwrap_or(0.0);

    share * Self::LENS_DEGREES
  }

  /// Writes the dispersion of the shots and its growth by what the holder does.
  pub(crate) fn write_dispersion(&mut self) {
    self.weapon.start_part("gun.dispersion");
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
  }

  /// Writes the aiming fields.
  fn write_aim(&mut self) {
    self.weapon.start_part("aim");
    self
      .weapon
      .write("is_enabled", self.section.get_bool("zoom_enabled") == Some(true));
    self.write_optional("hands_time", "zoom_rotate_time", 0.25);
  }

  /// Writes the muzzle effects of a suppressed shot.
  ///
  /// Without a silenced sound X-Ray shows the ordinary effects (`CWeaponMagazined::InitAddons`).
  fn write_suppressed_muzzle(&mut self) {
    let start: &str = if self.section.get(WeaponSoundImport::SUPPRESSED_SHOT).is_some() {
      "silencer_"
    } else {
      ""
    };

    self.write_muzzle("gun.suppressed_muzzle", start);
  }

  /// Writes the particles and flash of the muzzle as the part `part`, from the keys that begin with `start`, leaving
  /// out missing ones.
  fn write_muzzle(&mut self, part: &str, start: &str) {
    self.weapon.start_part(part);

    for (field, key) in [("flame", "flame_particles"), ("smoke", "smoke_particles")] {
      if let Some(particles) = self
        .section
        .get(&format!("{start}{key}"))
        .filter(|particles| !particles.is_empty())
      {
        self.weapon.write(field, particles);
      }
    }

    if self.section.get_bool("light_disabled") != Some(true) {
      let color: ConfigVector = ConfigVector::read(self.section, &format!("{start}light_color")).unwrap_or_else(|| {
        self.note(
          &format!("{start}light_color"),
          "is no three numbers, so it is written as 0",
        );

        ConfigVector::default()
      });

      self.weapon.write("light.color", color);
      self.write_required("light.range", &format!("{start}light_range"), 0.0);
      self.write_required("light.time", &format!("{start}light_time"), 0.0);
      self.write_optional("light.color_spread", &format!("{start}light_var_color"), 0.0);
      self.write_optional("light.range_spread", &format!("{start}light_var_range"), 0.0);
    }
  }

  /// Writes the ammo of `key`, leaving out undefined ammo with a note, and returns it.
  pub(crate) fn write_ammo<'b>(&mut self, items: &'b ObjectSections<'_>, key: &str) -> Vec<&'b str> {
    let mut taken: Vec<&'b str> = Vec::new();
    let sections = self.section.get(key).unwrap_or_default().split(',').map(str::trim);

    for section in sections.filter(|section| !section.is_empty()) {
      match items.find(section) {
        Some(item) if item.alife_class == AlifeClass::CseAlifeItemAmmo => taken.push(&item.definition_name),
        _ => self.note(key, format!("'{section}' is no ammo section, so it is left out")),
      }
    }

    if taken.is_empty() {
      self.note(key, "names no ammo, so the game refuses it until its `ammo` is written");
    } else {
      self.weapon.write("ammo", taken.join(", "));
    }

    taken
  }

  fn write_magazine_size(&mut self) {
    let size: f32 = self.section.get_f32("ammo_mag_size").unwrap_or(0.0).trunc();

    if size < 1.0 {
      self.note("ammo_mag_size", "holds no round, so it is written with one");
    }

    self.weapon.write("magazine_size", size.clamp(1.0, f32::from(u16::MAX)));
  }

  /// Writes the rate of fire and returns it.
  pub(crate) fn write_rate(&mut self) -> f32 {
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

    self.weapon.write("rate", rate);

    rate
  }

  /// Writes the rates and modes of fire.
  fn write_fire(&mut self) {
    let rate: f32 = self.write_rate();

    if let Some(burst_rate) = self
      .section
      .get_f32("rpm_mode_2")
      .filter(|burst_rate| *burst_rate > 0.0 && *burst_rate != rate)
    {
      self.weapon.write("burst_rate", burst_rate);
    }

    let modes: String = self.read_modes();

    self.weapon.write("modes", modes);
    self
      .weapon
      .write("is_burst_rate_first", self.section.get_bool("cycle_down") == Some(true));
  }

  /// Writes the reload fields.
  fn write_reload(&mut self) {
    let is_by_round: bool = self.class.may_load_by_round() && self.section.get_bool("tri_state_reload") == Some(true);

    self.weapon.start_part("gun.reload");

    for (field, is_set) in [
      ("is_by_round", is_by_round),
      (
        "is_empty_close",
        is_by_round && self.section.get_bool("bas_state_reload") == Some(true),
      ),
      ("has_round_bones", self.section.get("bullet_bones").is_some()),
    ] {
      self.weapon.write(field, is_set);
    }

    if let Some(mark) = self.section.get("motion_mark_reload").filter(|mark| !mark.is_empty()) {
      self.weapon.write("mark", mark);
    }
  }

  /// Returns the definition's word for each of `fire_modes`. Without any the firearm is automatic, and a class that
  /// fires one round a pull has that mode alone.
  fn read_modes(&mut self) -> String {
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

    if self.class.is_single_shot() {
      if modes.iter().any(|mode| mode != "single") {
        self.note(
          "fire_modes",
          "names more than one shot a pull, which its class never fires, so it is written as single",
        );
      }

      return String::from("single");
    }

    if modes.is_empty() {
      return String::from("automatic");
    }

    modes.join(", ")
  }

  fn write_bullet(&mut self) {
    self.write_required("speed", "bullet_speed", 0.0);
    self.write_required("distance", "fire_distance", 0.0);

    let power: f32 = Self::read_hit_power(self.name, self.section, "hit_power", self.notes);

    self.weapon.write("hit_power", power);
    self.write_required("impulse", "hit_impulse", 0.0);
    self.write_optional("armor_piercing_factor", "ap_modifier", 1.0);
    // X-Ray has a key for each difficulty but always uses the novice's (`CWeapon::hit_probability`).
    self.write_optional("hit_probability", "hit_probability_gd_novice", 1.0);
  }

  /// Returns the hit power at `key` of the weapon section `name`, which has a value for each difficulty from the
  /// hardest, with a note where they differ. 0 with a note when it is missing.
  pub(crate) fn read_hit_power(
    name: &str,
    section: ConfigSection<'_>,
    key: &str,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> f32 {
    let Some(line) = section.get(key) else {
      notes.push(DefinitionImportNote::of_key(
        name,
        key,
        "is missing, so it is written as 0",
      ));

      return 0.0;
    };
    let line: &str = line.trim_end();
    // X-Ray counts no item after a last comma.
    let powers: Vec<f32> = line
      .strip_suffix(',')
      .unwrap_or(line)
      .split(',')
      .map(str::trim)
      .map(|power| section.read_item_f32(key, power))
      .collect();
    let power: f32 = powers.first().copied().unwrap_or(0.0);

    if powers.iter().any(|other| *other != power) {
      notes.push(DefinitionImportNote::of_key(
        name,
        key,
        format!("differs by difficulty, and the hardest one's {power} is written for all"),
      ));
    }

    power
  }

  /// Writes the recoil from the hip, then the values that differ when aiming.
  pub(crate) fn write_recoil(&mut self) {
    self.write_magnitude("relax_speed", "cam_relax_speed");
    self.write_required("dispersion", "cam_dispersion", 0.0);
    self.write_optional("dispersion_increment", "cam_dispersion_inc", 0.0);

    self.weapon.write(
      "dispersion_fraction",
      self.section.get_f32("cam_dispersion_frac").map_or(0.7, f32::abs),
    );
    self.write_magnitude("max_vertical", "cam_max_angle");
    self.write_magnitude("max_horizontal", "cam_max_angle_horz");
    self.write_required("step_horizontal", "cam_step_angle_horz", 0.0);

    self.weapon.write(
      "is_returning",
      self.section.get_f32("cam_return").is_none_or(|it| it.trunc() == 1.0),
    );
    self.weapon.start_part("gun.aim_recoil");

    for (field, key, is_magnitude) in [
      ("relax_speed", "cam_relax_speed", true),
      ("dispersion", "cam_dispersion", false),
      ("dispersion_increment", "cam_dispersion_inc", false),
      ("dispersion_fraction", "cam_dispersion_frac", true),
      ("max_vertical", "cam_max_angle", true),
      ("max_horizontal", "cam_max_angle_horz", true),
      ("step_horizontal", "cam_step_angle_horz", false),
    ] {
      let zoom: Option<f32> = self.section.get_f32(&format!("zoom_{key}"));

      if let Some(zoom) = zoom.filter(|_| zoom != self.section.get_f32(key)) {
        self.weapon.write(field, if is_magnitude { zoom.abs() } else { zoom });
      }
    }
  }

  /// Writes the number of `key` as `field`, or `fallback` with a note. X-Ray requires the key.
  fn write_required(&mut self, field: &str, key: &str, fallback: f32) {
    let value: f32 = self.section.get_f32(key).unwrap_or_else(|| {
      self.note(key, format!("is missing, so it is written as {fallback}"));

      fallback
    });

    self.weapon.write(field, value);
  }

  /// Writes the absolute number of `key` as `field`, or 0 with a note. X-Ray requires the key and ignores its sign.
  fn write_magnitude(&mut self, field: &str, key: &str) {
    if self.section.get_f32(key).is_none() {
      self.note(key, "is missing, so it is written as 0");
    }

    self.weapon.write(field, self.section.get_f32(key).unwrap_or(0.0).abs());
  }

  /// Writes the number of `key` as `field`, or X-Ray's `default` when it is missing.
  fn write_optional(&mut self, field: &str, key: &str, default: f32) {
    self.weapon.write(field, self.section.get_f32(key).unwrap_or(default));
  }

  pub(crate) fn note(&mut self, key: &str, message: impl Into<String>) {
    self.notes.push(DefinitionImportNote::of_key(self.name, key, message));
  }
}
