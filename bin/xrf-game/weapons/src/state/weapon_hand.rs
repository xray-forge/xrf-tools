use xrf_game_objects::{ObjectId, StateDigest, StateHasher};

use crate::state::weapon_motion_play::WeaponMotionPlay;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;

/// The firearm the player has drawn and what it is doing, as `CWeaponMagazined` and `CWeaponShotgun` keep it between
/// frames.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponHand {
  pub item: ObjectId,
  /// The weapon's section, which names its config.
  pub section: String,
  pub state: WeaponState,
  pub motion: Option<WeaponMotionPlay>,
  /// Busy with a motion that takes no other action (`SetPending`).
  pub is_pending: bool,
  /// Aiming down the sights (`m_zoom_params.m_bIsZoomModeNow`).
  pub is_zoomed: bool,
  /// The trigger held (`bWorking`).
  pub is_working: bool,
  /// A queue's first shot still owed though the trigger was let go (`m_bFireSingleShot`).
  pub is_single_shot: bool,
  /// Seconds until the next shot may go; below zero it may (`fShotTimeCounter`).
  pub shot_timer: f32,
  /// Shots of the current pull (`m_iShotNum`).
  pub shots: u32,
  /// The reload still owes the magazine its fill (`m_needReload`).
  pub needs_reload: bool,
  /// The ammo type the next reload loads (`m_set_next_ammoType_on_reload`).
  pub next_ammo_type: Option<u8>,
  /// A misfire reload that only clears the jam (`bClearJamOnly`).
  pub is_clearing_jam: bool,
  pub reload_stage: WeaponReloadStage,
  /// A shotgun's reload began on an empty tube (`BeginReloadWasEmpty`).
  pub was_empty: bool,
  /// The pending mode switch turns forward (`m_nextFireMode`).
  pub is_next_mode: bool,
}

impl WeaponHand {
  /// A weapon just taken in hand, about to show.
  pub fn new(item: ObjectId, section: String) -> Self {
    Self {
      item,
      section,
      state: WeaponState::Showing,
      motion: None,
      is_pending: false,
      is_zoomed: false,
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

impl StateDigest for WeaponHand {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      item,
      section,
      state,
      motion,
      is_pending,
      is_zoomed,
      is_working,
      is_single_shot,
      shot_timer,
      shots,
      needs_reload,
      next_ammo_type,
      is_clearing_jam,
      reload_stage,
      was_empty,
      is_next_mode,
    } = self;

    item.digest(hasher);
    section.digest(hasher);
    state.digest(hasher);
    motion.digest(hasher);
    is_pending.digest(hasher);
    is_zoomed.digest(hasher);
    is_working.digest(hasher);
    is_single_shot.digest(hasher);
    shot_timer.digest(hasher);
    shots.digest(hasher);
    needs_reload.digest(hasher);
    next_ammo_type.digest(hasher);
    is_clearing_jam.digest(hasher);
    reload_stage.digest(hasher);
    was_empty.digest(hasher);
    is_next_mode.digest(hasher);
  }
}
