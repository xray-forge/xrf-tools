use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

use crate::monster::attack_jump::AttackJump;

/// Order to attack a target, given at tick `since`, from which the attack periods count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct AttackOrder {
  #[state(required)]
  pub target: ObjectId,
  pub since: u64,
  /// Last leap made under the order, or `None` before the first.
  pub jump: Option<AttackJump>,
}

impl AttackOrder {
  /// Ticks between two presses of the trigger or two strikes.
  pub const PERIOD: u64 = 50;

  /// Creates an order to attack `target`, given at tick `since`.
  pub fn new(target: ObjectId, since: u64) -> Self {
    Self {
      target,
      since,
      jump: None,
    }
  }

  /// Returns the number of periods since the order was given when one begins at `tick`, or `None` between them.
  pub(crate) fn find_turn(&self, tick: u64) -> Option<usize> {
    let ticks: u64 = tick.saturating_sub(self.since);

    (ticks.is_multiple_of(Self::PERIOD)).then(|| usize::try_from(ticks / Self::PERIOD).unwrap_or_default())
  }
}
