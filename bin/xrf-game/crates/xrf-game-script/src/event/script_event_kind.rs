use xrf_game_definition::{DefinitionChoice, DefinitionValue};
use xrf_game_expression::ExpressionRole;

/// Kind of an event the game tells, which rules name in `when.event` and scripts handle.
///
/// A save keeps the callbacks of an object by the order here, so a new kind goes last.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, Ord, PartialEq, PartialOrd)]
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
  /// A creature jumped. It is the subject.
  Jumped,
  /// A creature landed after a jump or a fall, even when dead: a body that falls lands each time it bounces. It is the
  /// subject.
  Landed,
  /// A script refused a hit on a creature, which took no harm. The creature is the subject, and `attacker` who struck.
  HitRefused,
}

impl ScriptEventKind {
  pub const LIST: [Self; 11] = [
    Self::Hit,
    Self::Death,
    Self::WeaponFired,
    Self::WeaponJammed,
    Self::ItemAdded,
    Self::ItemRemoved,
    Self::VolumeEntered,
    Self::VolumeExited,
    Self::Jumped,
    Self::Landed,
    Self::HitRefused,
  ];

  /// Returns the names of the parts that entities play in its events, that of whom or what they are about first.
  pub(crate) fn get_role_names(self) -> &'static [&'static str] {
    match self {
      Self::Hit | Self::HitRefused => &[ExpressionRole::SUBJECT, "attacker"],
      Self::Death => &[ExpressionRole::SUBJECT, "killer"],
      Self::WeaponFired | Self::WeaponJammed | Self::Jumped | Self::Landed => &[ExpressionRole::SUBJECT],
      Self::ItemAdded | Self::ItemRemoved => &[ExpressionRole::SUBJECT, "item"],
      Self::VolumeEntered | Self::VolumeExited => &[ExpressionRole::SUBJECT, "volume"],
    }
  }

  /// Returns when it happens and whom it concerns, for a person.
  pub fn get_help(self) -> &'static str {
    Self::describe()
      .get_choices()
      .iter()
      .find(|word| word.name == self.get_name())
      .map_or("", |word| word.help)
  }
}
