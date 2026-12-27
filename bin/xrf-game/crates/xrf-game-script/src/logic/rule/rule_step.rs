use xrf_game_expression::{ConditionReport, ExpressionRoles};
use xrf_random::RandomAddress;

use crate::api::game_object_api::GameObjectApi;
use crate::logic::logic_event::LogicEvent;
use crate::logic::logic_tick::LogicTick;
use crate::logic::rule::declared_rule::DeclaredRule;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::rule::rule_id::RuleId;
use crate::logic::rule::rule_trigger::RuleTrigger;
use crate::logic::state::rule_states::RuleStates;
use crate::logic::trace::failed_condition::FailedCondition;
use crate::logic::trace::logic_action_outcome::LogicActionOutcome;
use crate::logic::trace::logic_cause::LogicCause;
use crate::logic::trace::logic_firing::LogicFiring;
use crate::logic::trace::logic_id::LogicId;
use crate::logic::trace::logic_source::LogicSource;
use crate::logic::trace::logic_trace::LogicTrace;
use crate::logic::wake::logic_timers::LogicTimers;

/// Step of the rules: they run one by one, in name order and for one rule in the order its events were told.
pub(crate) struct RuleStep<'s> {
  pub(crate) rules: &'s RuleDefinitions,
  pub(crate) states: &'s mut RuleStates,
}

/// Rule woken by the tick, before its condition is evaluated.
pub(crate) struct WokenRule {
  rule: RuleId,
  cause: LogicCause,
  roles: ExpressionRoles,
}

impl RuleStep<'_> {
  /// Random domain of the draws of rules' conditions.
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("logic.rules");

  /// Queues in `timers` the next time of each rule that waits for one.
  pub(crate) fn queue_all(&self, timers: &mut LogicTimers, tick: &LogicTick) {
    for rule in self.rules.list_intervals() {
      timers.set(LogicId::Rule(*rule), self.find_deadline(*rule, tick, tick.number));
    }
  }

  /// Returns the rules `tick` wakes, in the order they run, and queues in `timers` the next time of those that are due.
  pub(crate) fn wake(&mut self, timers: &mut LogicTimers, tick: &LogicTick) -> Vec<WokenRule> {
    let mut woken: Vec<WokenRule> = Vec::new();
    let mut add = |rules: &[RuleId], cause: &LogicCause, roles: ExpressionRoles| {
      woken.extend(rules.iter().map(|rule| WokenRule {
        rule: *rule,
        cause: cause.clone(),
        roles,
      }));
    };

    let met: Vec<RuleId> = self.states.meet(self.rules);
    let redefined: Vec<RuleId> = self.states.take_redefined().into_iter().collect();

    for (mut rules, cause) in [(met, LogicCause::Start), (redefined, LogicCause::Redefined)] {
      rules.retain(|rule| {
        self
          .rules
          .get(*rule)
          .is_some_and(|rule| matches!(rule.trigger, RuleTrigger::Reads(_)))
      });
      add(&rules, &cause, ExpressionRoles::default());
    }

    for change in &tick.changes {
      add(
        self.rules.list_by_read(&change.read),
        &LogicCause::Changed(change.clone()),
        ExpressionRoles::default(),
      );
    }

    for LogicEvent { kind, roles } in &tick.events {
      add(self.rules.list_by_event(*kind), &LogicCause::Event(*kind), *roles);
    }

    for due in &tick.due {
      if let LogicId::Rule(rule) = due {
        add(&[*rule], &LogicCause::Interval, ExpressionRoles::default());
        timers.set(*due, self.find_deadline(*rule, tick, tick.number.saturating_add(1)));
      }
    }

    woken.sort_by_key(|woken| woken.rule);
    // Several things that one rule reads may change in a tick, which wake it once.
    woken.dedup_by(|next, kept| next.rule == kept.rule && next.roles.subject.is_none());

    woken
  }

  /// Runs the rules of `woken` whose condition holds, and tells `trace` what became of each.
  pub(crate) fn run(&mut self, api: &mut GameObjectApi<'_>, woken: Vec<WokenRule>, trace: &mut LogicTrace) {
    for woken in woken {
      trace.wake(LogicId::Rule(woken.rule));
      self.evaluate(api, woken, trace);
    }
  }

  /// Returns the first tick, `from` or later, at which an interval of `rule` ends. They are counted from the start of
  /// the game, so nothing of them is saved. `None` for a rule that waits for something else, or has run its once.
  fn find_deadline(&self, rule: RuleId, tick: &LogicTick, from: u64) -> Option<u64> {
    match self.rules.get(rule)?.trigger {
      RuleTrigger::Interval(interval) if !self.states.is_spent(rule) => Some(tick.find_interval_end(interval, 0, from)),
      _ => None,
    }
  }

  /// Evaluates the condition of `rule` as the game stands, for `roles`.
  fn evaluate_condition(
    api: &GameObjectApi<'_>,
    id: RuleId,
    rule: &DeclaredRule,
    roles: &ExpressionRoles,
  ) -> ConditionReport {
    api.evaluate(
      rule.condition.as_ref(),
      roles,
      Self::RANDOM_DOMAIN,
      u64::from(id.get_number()),
    )
  }

  /// Runs the actions of `woken` when its condition holds now. A rule that waits for its condition alone runs only when
  /// that did not hold before.
  fn evaluate(&mut self, api: &mut GameObjectApi<'_>, woken: WokenRule, trace: &mut LogicTrace) {
    let WokenRule { rule: id, cause, roles } = woken;
    let Some(rule) = self.rules.get(id) else {
      return;
    };

    if rule.is_once && self.states.is_spent(id) {
      return;
    }

    let tick: u64 = api.get_tick();
    let ConditionReport { holds, terms } = Self::evaluate_condition(api, id, rule, &roles);
    let is_waiting_for_condition: bool = matches!(rule.trigger, RuleTrigger::Reads(_));

    if is_waiting_for_condition {
      let was_holding: bool = self.states.is_holding(id);

      self.states.set_holding(id, holds);

      if holds && was_holding {
        trace.keep(LogicId::Rule(id));

        return;
      }
    }

    if !holds {
      trace.fail(
        LogicId::Rule(id),
        FailedCondition {
          tick,
          cause,
          roles,
          terms,
        },
      );

      return;
    }

    if rule.is_once {
      self.states.spend(id);
    }

    let actions: Vec<LogicActionOutcome> = api.run_actions(&rule.actions, &roles);

    // One that ended its own condition runs again as soon as that is true again, be it on the next tick.
    if is_waiting_for_condition {
      self
        .states
        .set_holding(id, Self::evaluate_condition(api, id, rule, &roles).holds);
    }

    trace.fire(
      LogicId::Rule(id),
      LogicFiring {
        tick,
        source: LogicSource::Rule(id),
        cause,
        roles,
        terms,
        actions,
      },
    );
  }
}
