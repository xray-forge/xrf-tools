use xrf_game_expression::ExpressionRoles;
use xrf_random::RandomAddress;

use crate::api::game_object_api::GameObjectApi;
use crate::event::script_event_kind::ScriptEventKind;
use crate::logic::logic_tick::LogicTick;
use crate::logic::rule::declared_rule::DeclaredRule;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::rule::rule_id::RuleId;
use crate::logic::rule::rule_trigger::RuleTrigger;
use crate::logic::state::rule_states::RuleStates;
use crate::logic::trace::logic_action_outcome::LogicActionOutcome;
use crate::logic::trace::logic_cause::LogicCause;
use crate::logic::trace::logic_firing::LogicFiring;
use crate::logic::trace::logic_source::LogicSource;
use crate::logic::trace::logic_trace::LogicTrace;

/// Step of the rules: they run one by one, in name order and for one rule in the order its events were told.
pub(crate) struct RuleStep<'s> {
  pub(crate) rules: &'s RuleDefinitions,
  pub(crate) states: &'s mut RuleStates,
}

/// Rule woken by the tick, before its condition is judged.
pub(crate) struct WokenRule {
  rule: RuleId,
  cause: LogicCause,
  roles: ExpressionRoles,
}

impl RuleStep<'_> {
  /// Random domain of the draws of rules' conditions.
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("logic.rules");

  /// Returns the rules `tick` wakes, in the order they run.
  pub(crate) fn wake(&mut self, tick: &LogicTick<'_>) -> Vec<WokenRule> {
    let mut woken: Vec<WokenRule> = Vec::new();
    let mut add = |rules: &[RuleId], cause: LogicCause, roles: ExpressionRoles| {
      woken.extend(rules.iter().map(|rule| WokenRule {
        rule: *rule,
        cause,
        roles,
      }));
    };

    let mut met: Vec<RuleId> = self.states.meet(self.rules);

    met.retain(|rule| {
      self
        .rules
        .get(*rule)
        .is_some_and(|rule| matches!(rule.trigger, RuleTrigger::Reads(_)))
    });
    add(&met, LogicCause::Start, ExpressionRoles::default());

    for fact in &tick.facts {
      add(
        self.rules.list_by_fact(*fact),
        LogicCause::Fact(*fact),
        ExpressionRoles::default(),
      );
    }

    for state_machine in &tick.state_machines {
      add(
        self.rules.list_by_state_machine(*state_machine),
        LogicCause::StateMachine(*state_machine),
        ExpressionRoles::default(),
      );
    }

    for rule in self.rules.list_intervals() {
      if self.is_due(*rule, tick) {
        add(&[*rule], LogicCause::Interval, ExpressionRoles::default());
      }
    }

    for told in tick.events {
      let kind: ScriptEventKind = told.event.get_kind();

      add(
        self.rules.list_by_event(kind),
        LogicCause::Event(kind),
        told.get_roles(),
      );
    }

    woken.sort_by_key(|woken| woken.rule);
    // Several facts of one rule may change in a tick, which wake it once.
    woken.dedup_by(|next, kept| next.rule == kept.rule && next.roles.subject.is_none());

    woken
  }

  /// Runs the rules of `woken` whose condition holds, and tells `trace` of each.
  pub(crate) fn run(&mut self, api: &mut GameObjectApi<'_>, woken: Vec<WokenRule>, trace: &mut LogicTrace) {
    for woken in woken {
      if let Some(firing) = self.judge(api, &woken) {
        trace.push(firing);
      }
    }
  }

  /// Returns whether an interval of `rule` ends at `tick`. They are counted from the start of the game, so nothing of
  /// them is saved.
  fn is_due(&self, rule: RuleId, tick: &LogicTick<'_>) -> bool {
    let Some(DeclaredRule {
      trigger: RuleTrigger::Interval(interval),
      ..
    }) = self.rules.get(rule)
    else {
      return false;
    };

    tick.number > 0 && tick.number.is_multiple_of(tick.count_ticks(*interval))
  }

  /// Runs the actions of `woken` when its condition holds now.
  fn judge(&mut self, api: &mut GameObjectApi<'_>, woken: &WokenRule) -> Option<LogicFiring> {
    let WokenRule { rule: id, cause, roles } = *woken;
    let rule: &DeclaredRule = self.rules.get(id)?;

    if rule.is_once && self.states.is_spent(id) {
      return None;
    }

    let terms = api.judge(
      rule.condition.as_ref(),
      &roles,
      Self::RANDOM_DOMAIN,
      u64::from(id.get_number()),
    )?;

    if rule.is_once {
      self.states.spend(id);
    }

    let actions: Vec<LogicActionOutcome> = api.run_actions(&rule.actions, &roles);

    Some(LogicFiring {
      tick: api.get_tick(),
      source: LogicSource::Rule(id),
      cause,
      roles,
      terms,
      actions,
    })
  }
}
