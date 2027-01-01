use xrf_collections::BTreeMap;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_weapons::WeaponDefinition;
use xrf_weapon::{WeaponAddonKind, WeaponAddonStatus};

use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::object_sections::ObjectSections;
use crate::weapon::launched_projectiles::LaunchedProjectiles;
use crate::weapon::weapon_import::WeaponImport;
use crate::weapon::weapon_mount_import::WeaponMountImport;
use crate::weapon::weapon_sound_import::WeaponSoundImport;

/// Import of the grenade launchers under the barrels of guns, read as `CWeaponMagazinedWGrenade` does.
///
/// X-Ray keeps a launcher in the section of each gun, one that is fitted too. Here a launcher is a weapon of its own,
/// which a gun has built in or an attachment brings. A fitted one is written by the first gun that takes it, and any
/// other gun names what it changes of it.
pub(crate) struct WeaponLauncherImport<'a> {
  pub(crate) config: &'a ConfigReader<'a>,
  pub(crate) items: &'a ObjectSections<'a>,
  pub(crate) mounts: &'a WeaponMountImport,
  pub(crate) projectiles: &'a LaunchedProjectiles,
  /// Launcher of each gun, built in or fitted, by its definition name.
  launchers: BTreeMap<String, WrittenDefinition>,
  /// Sounds of each fitted launcher, by the field of each.
  sounds: BTreeMap<String, Vec<(&'static str, String)>>,
}

impl<'a> WeaponLauncherImport<'a> {
  /// Key of the rounds of a gun's launcher.
  const AMMO: &'static str = "grenade_class";

  /// Key of the speed of a launch, in the section of the gun for a launcher built in, else of the launcher.
  const SPEED: &'static str = "grenade_vel";

  pub(crate) fn new(
    config: &'a ConfigReader<'a>,
    items: &'a ObjectSections<'a>,
    mounts: &'a WeaponMountImport,
    projectiles: &'a LaunchedProjectiles,
  ) -> Self {
    Self {
      config,
      items,
      mounts,
      projectiles,
      launchers: BTreeMap::new(),
      sounds: BTreeMap::new(),
    }
  }

  /// Returns the launcher that the gun of `section`, named `name`, has built in or takes, `None` for a gun without one
  /// or without rounds for it.
  pub(crate) fn find_status(&self, name: &str, section: ConfigSection<'_>) -> Option<WeaponAddonStatus> {
    self
      .mounts
      .find_status(name, WeaponAddonKind::GrenadeLauncher)
      .filter(|status| *status != WeaponAddonStatus::Disabled)
      .filter(|_| section.get(Self::AMMO).is_some_and(|ammo| !ammo.trim().is_empty()))
  }

  /// Writes the second attack of `gun`, of the definition name `name`, whose hud is written as `hud`.
  pub(crate) fn write(
    &mut self,
    gun: &mut WeaponImport<'_>,
    name: &str,
    status: WeaponAddonStatus,
    fitted_huds: Option<(String, String)>,
  ) {
    let sounds: Vec<(&'static str, String)> = WeaponSoundImport {
      name: gun.name,
      section: gun.section,
      config: self.config,
      is_suppressible: false,
      is_double_barrel: false,
      has_launcher: true,
    }
    .list_launcher(gun.sounds, gun.notes);

    if status == WeaponAddonStatus::Permanent {
      let launcher: String = self.items.find_unique_name(&format!("{name}_launcher"));
      let written: WrittenDefinition = self.read(gun, gun.section, &sounds, fitted_huds.map(|(_, hud)| hud));

      self.launchers.insert(launcher.clone(), written);
      gun.weapon.start_part("");
      gun.weapon.write("secondary", launcher);

      return;
    }

    let launchers: Vec<String> = self.mounts.list_items_on(name, WeaponAddonKind::GrenadeLauncher);

    for launcher in &launchers {
      let Some(item) = self.items.find(launcher) else {
        continue;
      };

      match (self.launchers.get(launcher), self.sounds.get(launcher)) {
        (Some(written), Some(own)) => {
          if self.read(gun, item.section, own, None) != *written {
            gun.note(
              Self::AMMO,
              format!(
                "fires from '{launcher}' as from the first gun that takes it, so what differs here of its rounds, \
                 flame, rate, dispersion and recoil is left out"
              ),
            );
          }
        }
        _ => {
          let written: WrittenDefinition = self.read(gun, item.section, &sounds, None);

          self.launchers.insert(launcher.clone(), written);
          self.sounds.insert(launcher.clone(), sounds.clone());
        }
      }
    }

    gun.weapon.start_part("fitted_secondary");

    if let Some((hud, secondary_hud)) = fitted_huds {
      gun.weapon.write("hud", hud);
      gun.weapon.write("secondary_hud", secondary_hud);
    }

    for (event, sound) in &sounds {
      let is_changed: bool = launchers
        .iter()
        .filter_map(|launcher| self.sounds.get(launcher))
        .any(|own| !own.iter().any(|(other, played)| other == event && played == sound));

      if is_changed {
        gun.weapon.write(&format!("sounds.{event}"), sound);
      }
    }
  }

  /// Returns the launcher as `gun` fires it, which `speed` gives the speed of.
  fn read(
    &self,
    gun: &mut WeaponImport<'_>,
    speed: ConfigSection<'_>,
    sounds: &[(&'static str, String)],
    hud: Option<String>,
  ) -> WrittenDefinition {
    let mut launcher: WeaponImport<'_> = WeaponImport {
      name: gun.name,
      section: gun.section,
      class: gun.class,
      silencer: None,
      scope: None,
      weapon: DefinitionWriter::new::<WeaponDefinition>(),
      sounds: gun.sounds,
      notes: gun.notes,
    };

    if let Some(hud) = hud {
      launcher.weapon.write("hud", hud);
    }

    launcher.weapon.start_part("gun");

    for round in launcher.write_ammo(self.items, Self::AMMO) {
      if self.projectiles.find(round).is_none() {
        launcher.note(
          Self::AMMO,
          format!("names '{round}', which launches nothing, so the game refuses it until its projectile is written"),
        );
      }
    }

    // `CWeaponMagazinedWGrenade::PerformSwitchGL` leaves a launcher one round.
    launcher.weapon.write("magazine_size", 1);

    launcher.weapon.start_part("gun.fire");
    launcher.write_rate();
    launcher.weapon.write("modes", "single");
    launcher.weapon.start_part("gun.reload");
    launcher.weapon.write("is_automatic", true);
    launcher.weapon.start_part("gun.launch");

    let velocity: f32 = speed.get_f32(Self::SPEED).unwrap_or_else(|| {
      launcher.notes.push(DefinitionImportNote::of_key(
        speed.get_name(),
        Self::SPEED,
        "is missing, so its grenades are written to fall from the barrel",
      ));

      0.0
    });

    launcher.weapon.write("speed", velocity);
    launcher.weapon.write("is_drop_compensated", true);
    launcher.write_dispersion();
    launcher.weapon.start_part("gun.recoil");
    launcher.write_recoil();
    launcher.weapon.start_part("gun.misfire");
    launcher.weapon.write("start_condition", 1);
    launcher.weapon.write("end_probability", 0);
    launcher.weapon.start_part("gun.wear");
    launcher.weapon.write("first_shot", 0);

    if let Some(flame) = launcher
      .section
      .get("grenade_flame_particles")
      .filter(|flame| !flame.is_empty())
    {
      launcher.weapon.start_part("gun.muzzle");
      launcher.weapon.write("flame", flame);
    }

    launcher.weapon.start_part("sounds");

    for (event, sound) in sounds {
      launcher.weapon.write(event, sound);
    }

    launcher.weapon.finish()
  }

  /// Returns the launchers written, by definition name.
  pub(crate) fn take(self) -> BTreeMap<String, WrittenDefinition> {
    self.launchers
  }
}
