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

  /// Returns the rules `tick` wakes, in the order they run.
  pub(crate) fn wake(&mut self, tick: &LogicTick) -> Vec<WokenRule> {
    let mut woken: Vec<WokenRule> = Vec::new();
    let mut add = |rules: &[RuleId], cause: &LogicCause, roles: ExpressionRoles| {
      woken.extend(rules.iter().map(|rule| WokenRule {
        rule: *rule,
        cause: cause.clone(),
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
    add(&met, &LogicCause::Start, ExpressionRoles::default());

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

    for rule in self.rules.list_intervals() {
      if self.is_due(*rule, tick) {
        add(&[*rule], &LogicCause::Interval, ExpressionRoles::default());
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

  /// Returns whether an interval of `rule` ends at `tick`. They are counted from the start of the game, so nothing of
  /// them is saved.
  fn is_due(&self, rule: RuleId, tick: &LogicTick) -> bool {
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
  fn evaluate(&mut self, api: &mut GameObjectApi<'_>, woken: WokenRule, trace: &mut LogicTrace) {
    let WokenRule { rule: id, cause, roles } = woken;
    let Some(rule) = self.rules.get(id) else {
      return;
    };

    if rule.is_once && self.states.is_spent(id) {
      return;
    }

    let tick: u64 = api.get_tick();
    let ConditionReport { holds, terms } = api.evaluate(
      rule.condition.as_ref(),
      &roles,
      Self::RANDOM_DOMAIN,
      u64::from(id.get_number()),
    );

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
