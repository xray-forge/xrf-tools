use std::time::Duration;

use xrf_game_expression::{Condition, ConditionTermReport, ExpressionContext, ExpressionRoles};
use xrf_game_objects::ObjectId;
use xrf_random::RandomAddress;

use crate::api::game_object_api::GameObjectApi;
use crate::api::game_query_context::GameQueryContext;
use crate::event::script_event_kind::ScriptEventKind;
use crate::event::script_object_event::ScriptObjectEvent;
use crate::logic::rule::declared_rule::DeclaredRule;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::rule::rule_id::RuleId;
use crate::logic::rule::rule_trigger::RuleTrigger;
use crate::logic::state::rule_states::RuleStates;
use crate::logic::trace::rule_cause::RuleCause;
use crate::logic::trace::rule_firing::RuleFiring;
use crate::logic::trace::rule_trace::RuleTrace;

/// Step of the world's logic: wakes the rules whose trigger the tick brought, then runs them one by one.
///
/// The woken rules are fixed before any runs, in name order and for one rule in the order its events were told. Each
/// is judged on what those before it left, so of two rules guarded by one fact, which each clears, one runs. A fact
/// they set wakes rules on the next tick, so no chain runs within a tick.
pub struct LogicStep<'s> {
  pub rules: &'s RuleDefinitions,
  pub states: &'s mut RuleStates,
  pub trace: &'s mut RuleTrace,
  /// Events of the tick, in the order told.
  pub events: &'s [ScriptObjectEvent],
  /// Simulated time of a tick.
  pub step: Duration,
}

/// Rule woken by the tick, before its condition is judged.
struct WokenRule {
  rule: RuleId,
  cause: RuleCause,
  roles: ExpressionRoles,
}

impl LogicStep<'_> {
  /// Random domain of the draws of rules' conditions.
  const RANDOM_DOMAIN: u64 = RandomAddress::domain("logic.rules");

  /// Runs the tick's rules on the game `api` lends, and ends its yield.
  pub fn run(mut self, mut api: GameObjectApi<'_>) {
    for woken in self.wake(&mut api) {
      self.judge(&mut api, &woken);
    }

    api.close();
  }

  /// Returns the rules the tick wakes, in the order they run.
  fn wake(&mut self, api: &mut GameObjectApi<'_>) -> Vec<WokenRule> {
    let tick: u64 = api.get_tick();
    let mut woken: Vec<WokenRule> = Vec::new();
    let mut add = |rules: &[RuleId], cause: RuleCause, roles: ExpressionRoles| {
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
        .is_some_and(|rule| matches!(rule.trigger, RuleTrigger::Facts(_)))
    });
    add(&met, RuleCause::Start, ExpressionRoles::default());

    for fact in api.context.facts.take_changed() {
      add(
        self.rules.list_by_fact(fact),
        RuleCause::Fact(fact),
        ExpressionRoles::default(),
      );
    }

    for rule in self.rules.list_intervals() {
      if self.is_due(*rule, tick) {
        add(&[*rule], RuleCause::Interval, ExpressionRoles::default());
      }
    }

    for told in self.events {
      let kind: ScriptEventKind = told.event.get_kind();

      add(self.rules.list_by_event(kind), RuleCause::Event(kind), told.get_roles());
    }

    woken.sort_by_key(|woken| woken.rule);
    // Several facts of one rule may change in a tick, which wake it once.
    woken.dedup_by(|next, kept| next.rule == kept.rule && next.roles.subject.is_none());

    woken
  }

  /// Returns whether an interval of `rule` ends at `tick`. They are counted from the start of the game, so nothing of
  /// them is saved.
  fn is_due(&self, rule: RuleId, tick: u64) -> bool {
    let Some(DeclaredRule {
      trigger: RuleTrigger::Interval(interval),
      ..
    }) = self.rules.get(rule)
    else {
      return false;
    };
    let step: u128 = self.step.as_nanos().max(1);
    // Rounded, as the seconds of a definition are an `f32`, often just below what is written.
    let ticks: u128 = ((interval.as_nanos() + step / 2) / step).max(1);

    tick > 0 && u128::from(tick).is_multiple_of(ticks)
  }

  /// Runs the actions of `woken` when its condition holds now.
  fn judge(&mut self, api: &mut GameObjectApi<'_>, woken: &WokenRule) {
    let WokenRule { rule: id, cause, roles } = *woken;
    let Some(rule) = self.rules.get(id) else {
      return;
    };

    if rule.is_once && self.states.is_spent(id) {
      return;
    }

    let Some(terms) = Self::find_terms(api, rule, woken) else {
      return;
    };

    if rule.is_once {
      self.states.spend(id);
    }

    api.enter(roles.subject.unwrap_or(api.context.player));

    let taken: Vec<bool> = rule.actions.iter().map(|action| action.run(api, &roles)).collect();

    self.trace.push(RuleFiring {
      tick: api.get_tick(),
      rule: id,
      cause,
      roles,
      terms,
      taken,
    });
  }

  /// Returns the terms of the condition of `rule` while it holds, none without a condition, or `None` when it does not
  /// hold.
  fn find_terms(api: &GameObjectApi<'_>, rule: &DeclaredRule, woken: &WokenRule) -> Option<Vec<ConditionTermReport>> {
    let Some(condition) = &rule.condition else {
      return Some(Vec::new());
    };
    let condition: &Condition = condition;
    let values: GameQueryContext<'_> = api.get_query_context();
    let context: ExpressionContext<'_> = ExpressionContext {
      values: &values,
      roles: woken.roles,
      seed: api.context.random.get_seed(),
      address: RandomAddress {
        domain: Self::RANDOM_DOMAIN,
        entity: woken.roles.subject.map_or(0, ObjectId::get_raw),
        step: api.get_tick(),
        ordinal: u64::from(woken.rule.get_number()),
      },
    };

    // Reported apart, as most rules woken do not hold and a report writes texts.
    condition.holds(&context).then(|| condition.report(&context).terms)
  }
}
