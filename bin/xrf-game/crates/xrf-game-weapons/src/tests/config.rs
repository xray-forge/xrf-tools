use xrf_math::glam::Vec3;

use crate::config::ammo_config::AmmoConfig;
use crate::config::weapon_addon_status::WeaponAddonStatus;
use crate::config::weapon_ballistics::WeaponBallistics;
use crate::config::weapon_bone_visibility::WeaponBoneVisibility;
use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_configs::WeaponConfigs;
use crate::config::weapon_difficulty::WeaponDifficulty;
use crate::config::weapon_kind::WeaponKind;
use crate::config::weapon_light::WeaponLight;
use crate::config::weapon_misfire::WeaponMisfire;
use crate::config::weapon_sound::WeaponSound;
use crate::config::weapon_sound_variant::WeaponSoundVariant;
use crate::hud::weapon_fire_point::WeaponFirePoint;
use crate::hud::weapon_hud_placement::WeaponHudPlacement;
use crate::tests::fixtures::{AP, BUCK, PUMP, RIFLE, RIFLE_HUD, SHOTGUN, configs};

#[test]
fn firearms_read_by_their_class_and_others_do_not() {
  let configs: WeaponConfigs = configs();

  assert_eq!(configs.len(), 3, "binoculars are no firearm here");
  assert_eq!(configs.get(SHOTGUN).map(|it| it.kind), Some(WeaponKind::DoubleBarrel));
  assert_eq!(configs.get(PUMP).map(|it| it.is_tri_state_reload), Some(true));
  assert_eq!(configs.get_ammo(AP).impair, 2.0);
  assert_eq!(*configs.get_ammo("ammo_unknown"), AmmoConfig::default());
  assert!(configs.get("wpn_binoc").is_none());
  assert!(configs.get_hud(RIFLE_HUD).is_some());
  assert!(
    configs.get_hud("wpn_toz34_hud").is_none(),
    "a missing hud section is an issue"
  );
}

#[test]
fn a_rifle_reads_its_rates_modes_magazine_and_flash() {
  let configs: WeaponConfigs = configs();
  let rifle: &WeaponConfig = configs.get(RIFLE).expect("read");

  assert_eq!(rifle.kind, WeaponKind::Magazined);
  assert_eq!(rifle.hud, RIFLE_HUD);
  assert!((rifle.shot_time - 0.1).abs() < 1e-6);
  assert!((rifle.mode_shot_time - 0.05).abs() < 1e-6);
  assert_eq!(rifle.fire_modes, [1, 3, -1]);
  assert_eq!(rifle.magazine_size, 30);
  assert_eq!(rifle.ammo_classes, ["ammo_5.45x39_fmj", "ammo_5.45x39_ap"]);
  assert_eq!(rifle.condition_queue_shot_dec, rifle.condition_shot_dec);
  assert_eq!(rifle.scope_status, WeaponAddonStatus::Attachable);
  assert_eq!(rifle.grenade_launcher_status, WeaponAddonStatus::Disabled);
  assert!(rifle.is_zoom_enabled);
  // A line the classes load is kept; any other `snd_*` key is not.
  assert_eq!(
    rifle.sounds.keys().map(String::as_str).collect::<Vec<&str>>(),
    [
      "snd_draw",
      "snd_empty",
      "snd_reload",
      "snd_reload_empty",
      "snd_shoot",
      "snd_shoot_actor_first"
    ]
  );
  assert_eq!(
    rifle.sounds.get("snd_shoot"),
    Some(&WeaponSound {
      layers: vec![
        vec![
          WeaponSoundVariant {
            reference: String::from("weapons\\ak74_shot"),
            volume: 1.0,
          },
          WeaponSoundVariant {
            reference: String::from("weapons\\ak74_shot1"),
            volume: 0.8,
          },
        ],
        vec![WeaponSoundVariant {
          reference: String::from("weapons\\ak74_tail"),
          volume: 0.5,
        }],
      ],
    })
  );
  assert_eq!(
    rifle.sounds.get("snd_shoot_actor_first"),
    Some(&WeaponSound {
      layers: vec![vec![WeaponSoundVariant {
        reference: String::from("weapons\\ak74_first"),
        volume: 0.9,
      }]],
    })
  );
  assert_eq!(
    rifle.light,
    Some(WeaponLight {
      color: Vec3::new(0.6, 0.5, 0.3),
      range: 3.0,
      color_spread: 0.05,
      range_spread: 0.5,
      time: 0.2,
    })
  );
  assert_eq!(rifle.flame_particles.as_deref(), Some("weapons\\generic_weapon05"));
  assert_eq!(rifle.smoke_particles.as_deref(), Some("weapons\\generic_shoot_00"));
}

// The hud section's fire point stands in its `fire_bone`'s space; a section naming no bone has none.
#[test]
fn a_rifle_reads_its_fire_point_and_a_shotgun_naming_no_bone_has_none() {
  let configs: WeaponConfigs = configs();

  assert_eq!(
    configs.get_hud(RIFLE_HUD).expect("read").fire_point,
    Some(WeaponFirePoint {
      bone: String::from("wpn_body"),
      offset: Vec3::new(0.0, 0.042, 0.684),
    })
  );
  assert_eq!(configs.get_hud("wpn_spas12_hud").expect("read").fire_point, None);
}

// The hud section stands the hands by its widescreen line where it gives one, the rest at nothing; the weapon section
// widens the default first-person lens by its modifier.
#[test]
fn a_rifle_reads_where_its_hud_stands_the_hands_and_the_weapon() {
  let configs: WeaponConfigs = configs();
  let rifle: &WeaponConfig = configs.get(RIFLE).expect("read");
  let placement: &WeaponHudPlacement = &configs.get_hud(RIFLE_HUD).expect("read").placement;

  assert!((rifle.zoom_rotate_time - 0.2).abs() < 1e-6);
  assert!((rifle.hud_fov - (WeaponConfig::DEFAULT_HUD_FOV + 0.05)).abs() < 1e-6);
  assert_eq!(
    *placement,
    WeaponHudPlacement {
      hands_position: Vec3::new(0.02, -0.01, 0.15),
      hands_orientation: Vec3::new(2.0, 1.0, 0.0),
      item_position: Vec3::new(-0.003, 0.011, 0.008),
      item_orientation: Vec3::new(-0.5, 0.7, 0.0),
      anchor: 0,
      rest_offset: (Vec3::ZERO, Vec3::ZERO),
      aim_offset: (Vec3::new(-0.07, 0.05, -0.19), Vec3::new(0.03, 0.02, 0.0)),
    }
  );
}

#[test]
fn modes_start_at_the_last_and_bursts_fire_at_the_burst_rate() {
  let configs: WeaponConfigs = configs();
  let rifle: &WeaponConfig = configs.get(RIFLE).expect("read");
  let shotgun: &WeaponConfig = configs.get(SHOTGUN).expect("read");

  assert_eq!(rifle.get_start_fire_mode(), 2);
  assert_eq!(rifle.get_queue_size(0), 1);
  assert_eq!(rifle.get_queue_size(2), -1);
  assert_eq!(rifle.get_shot_time(3, 0), rifle.mode_shot_time);
  assert_eq!(rifle.get_shot_time(-1, 0), rifle.shot_time);
  assert_eq!(shotgun.get_queue_size(0), -1, "no modes fire an endless queue");
  assert_eq!(shotgun.get_wear(1), 0.002);
  assert_eq!(shotgun.get_wear(2), 0.004);
  assert_eq!(shotgun.light, None);
}

#[test]
fn a_cycled_down_weapon_opens_at_the_burst_rate() {
  let rifle: WeaponConfig = WeaponConfig {
    is_cycle_down: true,
    ..configs().get(RIFLE).expect("read").clone()
  };

  assert_eq!(rifle.get_shot_time(-1, 0), rifle.mode_shot_time);
  assert_eq!(rifle.get_shot_time(-1, 1), rifle.mode_shot_time);
  assert_eq!(rifle.get_shot_time(-1, 2), rifle.shot_time);
}

fn shown(bone: &'static str) -> WeaponBoneVisibility {
  WeaponBoneVisibility { bone, is_visible: true }
}

fn hidden(bone: &'static str) -> WeaponBoneVisibility {
  WeaponBoneVisibility {
    bone,
    is_visible: false,
  }
}

// A disabled addon's bone is hidden, a permanent one's shown, and an attachable one's hidden while weapons carry no
// attached addons.
#[test]
fn a_rifle_hides_the_bones_of_addons_it_does_not_carry() {
  let configs: WeaponConfigs = configs();
  let rifle: &WeaponConfig = configs.get(RIFLE).expect("read");
  let permanent: WeaponConfig = WeaponConfig {
    scope_status: WeaponAddonStatus::Permanent,
    grenade_launcher_status: WeaponAddonStatus::Permanent,
    ..rifle.clone()
  };

  assert!(!rifle.is_modular_attachments);
  assert_eq!(
    rifle.list_addon_bones(),
    [hidden("wpn_scope"), hidden("wpn_silencer"), hidden("wpn_launcher")]
  );
  assert_eq!(
    permanent.list_addon_bones(),
    [shown("wpn_scope"), hidden("wpn_silencer"), shown("wpn_launcher")]
  );
}

// A modular rifle always hides its scope bone, and without a scope shows what it shows unscoped.
#[test]
fn a_modular_rifle_hides_its_scope_bone_and_swaps_its_scoped_pair() {
  let modular: WeaponConfig = WeaponConfig {
    is_modular_attachments: true,
    ..configs().get(RIFLE).expect("read").clone()
  };
  let fixed: WeaponConfig = WeaponConfig {
    scope_status: WeaponAddonStatus::Permanent,
    ..modular.clone()
  };

  assert_eq!(
    modular.list_addon_bones(),
    [
      hidden("wpn_scope"),
      shown("wpn_scoped_hide"),
      hidden("wpn_scoped_unhide"),
      hidden("wpn_silencer"),
      hidden("wpn_launcher"),
    ]
  );
  assert_eq!(
    fixed.list_addon_bones()[..2],
    [hidden("wpn_scope"), hidden("wpn_silencer")]
  );
}

// Hit power lists the master's first, a missing difficulty taking the master's; the round's keys scale the weapon's.
#[test]
fn a_rifle_reads_its_ballistics_and_a_round_its_factors() {
  let configs: WeaponConfigs = configs();
  let ballistics: &WeaponBallistics = &configs.get(RIFLE).expect("read").ballistics;

  assert!((ballistics.dispersion_base - 0.5_f32.to_radians()).abs() < 1e-6);
  assert_eq!(ballistics.hit_powers, [0.6, 0.4, 0.5, 0.6]);
  assert_eq!(ballistics.get_hit_power(WeaponDifficulty::Stalker), 0.4);
  assert_eq!(ballistics.get_hit_power(WeaponDifficulty::Master), 0.6);
  assert_eq!(ballistics.bullet_speed, 900.0);
  assert_eq!(ballistics.armor_piercing_factor, 1.5);
  assert_eq!(ballistics.pdm.base, 2.0);
  assert_eq!(ballistics.pdm.buckshot, 1.0, "no buckshot factor given");
  assert_eq!(
    *configs.get_ammo(AP),
    AmmoConfig {
      distance_factor: 1.2,
      dispersion_factor: 0.8,
      camera_dispersion_factor: 2.0,
      hit_factor: 1.1,
      impulse_factor: 1.0,
      speed_factor: 1.05,
      armor_piercing: 0.3,
      pellets: 1,
      impair: 2.0,
      is_ricochet_allowed: true,
      can_be_unlimited: true,
    }
  );
  assert_eq!(configs.get_ammo(BUCK).pellets, 8);
  assert!(!configs.get_ammo(BUCK).is_ricochet_allowed);
  assert!(!configs.get_ammo(BUCK).can_be_unlimited);
  assert!((configs.get_accuracy().aim - 0.1_f32.to_radians()).abs() < 1e-6);
  assert_eq!(configs.get_accuracy().crouch_still_factor, -0.5);
}

#[test]
fn misfire_rises_in_a_line_between_its_conditions() {
  let misfire: WeaponMisfire = WeaponMisfire {
    start_condition: 0.7,
    end_condition: 0.1,
    start_probability: 0.0,
    end_probability: 0.6,
  };

  assert_eq!(misfire.get_probability(0.9), 0.0);
  assert!((misfire.get_probability(0.4) - 0.3).abs() < 1e-6);
  assert_eq!(misfire.get_probability(0.05), 0.6);
}
