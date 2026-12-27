use serde::{Deserialize, Serialize};
use xrf_game_definition::DefinitionChoice;
use xrf_game_expression::ExpressionRole;

use crate::callback::callback_kind::CallbackKind;

/// Kind of an event the game tells, which rules name in `when.event` and scripts set a callback for.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptEventKind {
  /// A creature was hit, by each bullet of a shot, whatever the harm and even when dead. It is the subject, and
  /// `attacker` who struck it: itself in a fall.
  Hit,
  /// A creature died. It is the subject, and `killer` who hit it last since it came online, also when it then bled out
  /// or a rule killed it: itself after a fall, nobody when never hit.
  Death,
  /// A creature fired a round. It is the subject.
  WeaponFired,
  /// A creature's weapon jammed. The creature is the subject.
  WeaponJammed,
  /// An object came to hold an item: picked up, traded, given or made there. The holder is the subject, and `item` what
  /// it holds.
  ItemAdded,
  /// An object no longer holds an item: dropped, traded, taken or used up. Who held it is the subject, and `item` what
  /// it held, which is gone from the game when used up.
  ItemRemoved,
  /// A creature entered a volume, such as a quest zone or a smart terrain. The creature is the subject, and `volume`
  /// what it entered.
  VolumeEntered,
  /// A creature exited a volume, also by going offline. The creature is the subject, and `volume` what it exited.
  VolumeExited,
}

impl ScriptEventKind {
  pub const LIST: [Self; 8] = [
    Self::Hit,
    Self::Death,
    Self::WeaponFired,
    Self::WeaponJammed,
    Self::ItemAdded,
    Self::ItemRemoved,
    Self::VolumeEntered,
    Self::VolumeExited,
  ];

  /// Returns the roles that the entities of its events have.
  pub fn get_roles(self) -> &'static [ExpressionRole] {
    match self {
      Self::Hit => &[ExpressionRole::Subject, ExpressionRole::Attacker],
      Self::Death => &[ExpressionRole::Subject, ExpressionRole::Killer],
      Self::WeaponFired | Self::WeaponJammed => &[ExpressionRole::Subject],
      Self::ItemAdded | Self::ItemRemoved => &[ExpressionRole::Subject, ExpressionRole::Item],
      Self::VolumeEntered | Self::VolumeExited => &[ExpressionRole::Subject, ExpressionRole::Volume],
    }
  }

  /// Returns the role of who or what its events concern beside their subject, if anyone.
  pub fn get_other_role(self) -> Option<ExpressionRole> {
    self
      .get_roles()
      .iter()
      .copied()
      .find(|role| *role != ExpressionRole::Subject)
  }

  /// Returns the kind of the callbacks that hear it.
  pub fn get_callback(self) -> CallbackKind {
    match self {
      Self::Hit => CallbackKind::Hit,
      Self::Death => CallbackKind::Death,
      Self::WeaponFired => CallbackKind::WeaponFired,
      Self::WeaponJammed => CallbackKind::WeaponJammed,
      Self::ItemAdded => CallbackKind::ItemTake,
      Self::ItemRemoved => CallbackKind::ItemDrop,
      Self::VolumeEntered => CallbackKind::ZoneEnter,
      Self::VolumeExited => CallbackKind::ZoneExit,
    }
  }

  /// Returns the word that definitions name it by.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Hit => "hit",
      Self::Death => "death",
      Self::WeaponFired => "weapon_fired",
      Self::WeaponJammed => "weapon_jammed",
      Self::ItemAdded => "item_added",
      Self::ItemRemoved => "item_removed",
      Self::VolumeEntered => "volume_entered",
      Self::VolumeExited => "volume_exited",
    }
  }
}
