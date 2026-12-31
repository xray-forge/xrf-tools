use xrf_game_objects::{EntityName, ObjectId, ObjectMagazine};
use xrf_game_serialization::StateSerialize;

use crate::state::weapon_attack::WeaponAttack;
use crate::state::weapon_hand_strike::WeaponHandStrike;
use crate::state::weapon_hand_throw::WeaponHandThrow;
use crate::state::weapon_motion_play::WeaponMotionPlay;
use crate::state::weapon_reload_stage::WeaponReloadStage;
use crate::state::weapon_state::WeaponState;
use crate::state::weapon_zoom::WeaponZoom;

/// Weapon a holder has drawn and its current action, as X-Ray's `CWeaponMagazined`, `CWeaponShotgun` and `CMissile`
/// keep it between frames.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct WeaponHand {
  /// Weapon in hand. One that was thrown and is used up is no object any more.
  #[state(required)]
  pub item: ObjectId,
  /// Entity of the weapon, which names its config.
  #[state(required)]
  pub entity: EntityName,
  /// Attack that the trigger fires.
  pub attack: WeaponAttack,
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
  /// Throw that the weapon is in; `None` for one that is not being thrown.
  pub throw: Option<WeaponHandThrow>,
  /// Strike that the weapon makes; `None` for one that is not striking.
  pub strike: Option<WeaponHandStrike>,
}

impl WeaponHand {
  /// Creates the state of a weapon just taken in hand, before it is shown.
  pub fn new(item: ObjectId, entity: EntityName) -> Self {
    Self {
      item,
      entity,
      attack: WeaponAttack::Primary,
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
      throw: None,
      strike: None,
    }
  }

  /// Returns whether the weapon has left the hand, whose motion still plays to its end.
  pub fn has_thrown(&self) -> bool {
    self.throw.is_some_and(|throw| throw.has_left)
  }

  /// Returns whether the weapon is readied for a throw and still in the hand.
  pub(crate) fn is_readied(&self) -> bool {
    self.throw.is_some_and(|throw| !throw.has_left)
  }

  /// Returns the magazine that the attack fires from.
  pub fn get_magazine(&self) -> ObjectMagazine {
    ObjectMagazine {
      item: self.get_source(),
      is_secondary: self.attack == WeaponAttack::BuiltIn,
    }
  }

  /// Returns the item whose condition and magazine the attack has: the weapon, or the attachment with that attack.
  pub fn get_source(&self) -> ObjectId {
    self.attack.get_source(self.item)
  }

  /// Returns the item whose attachments act on the attack, as a scope or a silencer does; `None` for a built in one,
  /// which nothing is fitted to.
  pub fn get_fitted_item(&self) -> Option<ObjectId> {
    self.attack.get_fitted_item(self.item)
  }
}
