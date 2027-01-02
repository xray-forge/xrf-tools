use xrf_random::RandomAddress;

use crate::logic::rule::rule_id::RuleId;
use crate::logic::state_machine::run::transition_instance_id::TransitionInstanceId;

/// Identity of a rule or a transition, which a change wakes and whose condition is then evaluated.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LogicId {
  Rule(RuleId),
  /// Transition of a state machine, for one subject.
  Transition(TransitionInstanceId),
}

impl LogicId {
  /// Random domain of the draws of rules' conditions.
  const RULES_DOMAIN: u64 = RandomAddress::domain("logic.rules");

  /// Random domain of the draws of transitions' conditions.
  const STATE_MACHINES_DOMAIN: u64 = RandomAddress::domain("logic.state_machines");

  /// Bit of the addresses of quests by their numbers.
  const QUESTS: u64 = 1 << 63;

  /// Returns the address of the draw of its condition at `tick`, for the event at the place `event` of those of the
  /// tick, if it is for one. Two subjects draw apart, two quests of one definition too, and so do two hits of one
  /// creature.
  pub(crate) fn get_draw_address(self, tick: u64, event: Option<u64>) -> RandomAddress {
    let (domain, number, entity): (u64, u32, u64) = match self {
      Self::Rule(rule) => (Self::RULES_DOMAIN, rule.get_number(), 0),
      Self::Transition(TransitionInstanceId {
        transition,
        subject,
        number,
      }) => {
        let entity: u64 = match (subject, number) {
          (Some(subject), _) => subject.get_raw().saturating_add(1),
          // Apart from every object.
          (None, Some(number)) => Self::QUESTS | u64::from(number),
          (None, None) => 0,
        };

        (Self::STATE_MACHINES_DOMAIN, transition.0, entity)
      }
    };
    let place: u64 = event.map_or(0, |place| place.saturating_add(1));

    RandomAddress {
      domain,
      entity,
      step: tick,
      // No tick has events past the half this leaves for their place.
      ordinal: (place << u32::BITS) | u64::from(number),
    }
  }
}
