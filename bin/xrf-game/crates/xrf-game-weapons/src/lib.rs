#![doc = include_str!("../README.md")]

pub(crate) mod config;
pub(crate) mod event;
pub(crate) mod hooks;
pub(crate) mod hud;
pub(crate) mod state;
pub(crate) mod system;

#[cfg(test)]
mod tests;

pub use crate::config::ammo_config::AmmoConfig;
pub use crate::config::camera_recoil::CameraRecoil;
pub use crate::config::shooter_accuracy::ShooterAccuracy;
pub use crate::config::weapon_addon_status::WeaponAddonStatus;
pub use crate::config::weapon_ballistics::WeaponBallistics;
pub use crate::config::weapon_bone_visibility::WeaponBoneVisibility;
pub use crate::config::weapon_config::WeaponConfig;
pub use crate::config::weapon_configs::WeaponConfigs;
pub use crate::config::weapon_difficulty::WeaponDifficulty;
pub use crate::config::weapon_kind::WeaponKind;
pub use crate::config::weapon_light::WeaponLight;
pub use crate::config::weapon_misfire::WeaponMisfire;
pub use crate::config::weapon_pdm::WeaponPdm;
pub use crate::config::weapon_sound::WeaponSound;
pub use crate::config::weapon_sound_variant::WeaponSoundVariant;
pub use crate::event::weapon_event::WeaponEvent;
pub use crate::event::weapon_event_kind::WeaponEventKind;
pub use crate::hooks::weapon_hooks::{WeaponHooks, WeaponListener, WeaponMisfireModifier};
pub use crate::hud::hands_motion::HandsMotion;
pub use crate::hud::hands_motions::HandsMotions;
pub use crate::hud::hud_motion::HudMotion;
pub use crate::hud::hud_motion_alias::HudMotionAlias;
pub use crate::hud::hud_motions::HudMotions;
pub use crate::hud::weapon_fire_point::WeaponFirePoint;
pub use crate::hud::weapon_hud_config::WeaponHudConfig;
pub use crate::hud::weapon_hud_placement::WeaponHudPlacement;
pub use crate::state::weapon_command::WeaponCommand;
pub use crate::state::weapon_dispersion::WeaponDispersion;
pub use crate::state::weapon_hand::WeaponHand;
pub use crate::state::weapon_holder::WeaponHolder;
pub use crate::state::weapon_intent::WeaponIntent;
pub use crate::state::weapon_item::WeaponItem;
pub use crate::state::weapon_motion_play::WeaponMotionPlay;
pub use crate::state::weapon_recoil::WeaponRecoil;
pub use crate::state::weapon_reload_stage::WeaponReloadStage;
pub use crate::state::weapon_state::WeaponState;
pub use crate::state::weapon_stores::WeaponStores;
pub use crate::system::weapon_shooter::WeaponShooter;
pub use crate::system::weapons::Weapons;
pub use crate::system::weapons_context::WeaponsContext;
