use xrf_game_definition::{DefinitionChoice, DefinitionValue};
use xrf_game_expression::{ExpressionField, ExpressionType};

use crate::event::script_event_field::ScriptEventField;
use crate::value::script_object_type::ScriptObjectType;

/// Kind of an event the game tells, which rules name in `on` and scripts handle.
#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, Ord, PartialEq, PartialOrd)]
pub enum ScriptEventKind {
  /// A creature was hit, by each bullet of a shot, whatever the harm and even when dead. It is the subject,
  /// `attacker` who struck it: itself in a fall, `amount` the power of the hit and `bone` where it struck, if known.
  Hit,
  /// A creature died. It is the subject, and `killer` who hit it last since it came online, also when it then bled out
  /// or a rule killed it: itself after a fall, nobody when never hit.
  Death,
  /// A creature fired a round. It is the subject, `weapon` what it fired and `rounds` how many are left in the
  /// magazine.
  WeaponFired,
  /// A creature's weapon jammed. The creature is the subject, and `weapon` what jammed.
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
  /// subject, and `speed` how fast it fell, in metres per second.
  Landed,
  /// A script refused a hit on a creature, which took no harm. The creature is the subject, and
  /// `attacker`, `amount` and `bone` are those of a hit. `handler` is who refused it.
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

  /// Returns what its events tell, whom or what they are about first.
  pub fn list_fields(self) -> Vec<ScriptEventField> {
    let object = ScriptEventField::of_object;
    let number = |name: &str| ScriptEventField::of_value(ExpressionField::new(name, ExpressionType::Number));
    let creature: ScriptEventField = object(ExpressionField::SUBJECT, ScriptObjectType::Creature);
    let holder: ScriptEventField = object(ExpressionField::SUBJECT, ScriptObjectType::GameObject);
    let attacker: ScriptEventField = object("attacker", ScriptObjectType::GameObject);
    let bone: ScriptEventField = ScriptEventField::of_value(ExpressionField::optional("bone", ExpressionType::Text));

    match self {
      Self::Hit => vec![creature, attacker, number("amount"), bone],
      Self::Death => vec![
        creature,
        ScriptEventField {
          field: ExpressionField::optional("killer", ExpressionType::Object),
          object_type: Some(ScriptObjectType::GameObject),
        },
      ],
      Self::WeaponFired => vec![creature, object("weapon", ScriptObjectType::Weapon), number("rounds")],
      Self::WeaponJammed => vec![creature, object("weapon", ScriptObjectType::Weapon)],
      Self::ItemAdded | Self::ItemRemoved => vec![holder, object("item", ScriptObjectType::Item)],
      Self::VolumeEntered | Self::VolumeExited => vec![creature, object("volume", ScriptObjectType::Volume)],
      Self::Jumped => vec![creature],
      Self::Landed => vec![creature, number("speed")],
      Self::HitRefused => vec![
        creature,
        attacker,
        number("amount"),
        bone,
        ScriptEventField::of_value(ExpressionField::new("handler", ExpressionType::Text)),
      ],
    }
  }

  /// Returns whether handlers are also asked before it happens, and may change or refuse it.
  pub fn has_before_stage(self) -> bool {
    self == Self::Hit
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
