use serde::Serialize;
use xrf_game_definition::DefinitionChoice;
use xrf_game_expression::ExpressionRole;

use crate::callback::callback_kind::CallbackKind;

/// Kind of an event the game tells, which rules name in `when.event` and scripts set a callback for.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, Ord, PartialEq, PartialOrd, Serialize)]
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
}

impl ScriptEventKind {
  pub const LIST: [Self; 4] = [Self::Hit, Self::Death, Self::WeaponFired, Self::WeaponJammed];

  /// Returns the roles that the entities of its events have.
  pub fn get_roles(self) -> &'static [ExpressionRole] {
    match self {
      Self::Hit => &[ExpressionRole::Subject, ExpressionRole::Attacker],
      Self::Death => &[ExpressionRole::Subject, ExpressionRole::Killer],
      Self::WeaponFired | Self::WeaponJammed => &[ExpressionRole::Subject],
    }
  }

  /// Returns the kind of the callbacks that hear it.
  pub fn get_callback(self) -> CallbackKind {
    match self {
      Self::Hit => CallbackKind::Hit,
      Self::Death => CallbackKind::Death,
      Self::WeaponFired => CallbackKind::WeaponFired,
      Self::WeaponJammed => CallbackKind::WeaponJammed,
    }
  }

  /// Returns the word that definitions name it by.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Hit => "hit",
      Self::Death => "death",
      Self::WeaponFired => "weapon_fired",
      Self::WeaponJammed => "weapon_jammed",
    }
  }
}
