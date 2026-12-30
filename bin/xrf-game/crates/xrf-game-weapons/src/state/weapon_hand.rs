use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_serialization::StateSerialize;

use crate::state::weapon_motion_play::WeaponMotionPlay;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;
use crate::state::weapon_zoom::WeaponZoom;

/// Firearm a holder has drawn and its current action, as X-Ray's `CWeaponMagazined` and `CWeaponShotgun` keep it
/// between frames.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct WeaponHand {
  #[state(required)]
  pub item: ObjectId,
  /// Entity of the weapon, which names its config.
  #[state(required)]
  pub entity: EntityName,
  #[state(required)]
  pub state: WeaponState,
  pub motion: Option<WeaponMotionPlay>,
  /// Whether a motion blocks every other action (`SetPending`).
  pub is_pending: bool,
  /// Whether the holder aims down the sights (`m_zoom_params.m_bIsZoomModeNow`).
  pub is_aiming: bool,
  pub zoom: WeaponZoom,
  /// Whether the trigger is held (`bWorking`).
  pub is_working: bool,
  /// Whether the first shot of a pull is still due after the trigger was released (`m_bFireSingleShot`).
  pub is_single_shot: bool,
  /// Seconds until the next shot may go. Below zero it may go now (`fShotTimeCounter`).
  pub shot_timer: f32,
  /// Shots of the current pull (`m_iShotNum`).
  pub shots: u32,
  /// Whether the reload has yet to fill the magazine (`m_needReload`).
  pub needs_reload: bool,
  /// Ammo type the next reload loads (`m_set_next_ammoType_on_reload`).
  pub next_ammo_type: Option<u8>,
  /// Whether the reload only clears a jam (`bClearJamOnly`).
  pub is_clearing_jam: bool,
  pub reload_stage: WeaponReloadStage,
  /// Whether a reload by single cartridges began on an empty tube (`BeginReloadWasEmpty`).
  pub was_empty: bool,
  /// Whether the pending mode switch goes forward (`m_nextFireMode`).
  pub is_next_mode: bool,
}

impl WeaponHand {
  /// Creates the state of a weapon just taken in hand, before it is shown.
  pub fn new(item: ObjectId, entity: EntityName) -> Self {
    Self {
      item,
      entity,
      state: WeaponState::Showing,
      motion: None,
      is_pending: false,
      is_aiming: false,
      zoom: WeaponZoom::default(),
      is_working: false,
      is_single_shot: false,
      shot_timer: 0.0,
      shots: 0,
      needs_reload: false,
      next_ammo_type: None,
      is_clearing_jam: false,
      reload_stage: WeaponReloadStage::Open,
      was_empty: false,
      is_next_mode: false,
    }
  }
}
