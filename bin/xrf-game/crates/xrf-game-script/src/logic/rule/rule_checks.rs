use xrf_game_definition::DefinitionLoader;

use crate::event::declaration::event_definitions::EventDefinitions;
use crate::function::action::game_action_call::GameActionCall;
use crate::logic::rule::declared_rule::DeclaredRule;
use crate::logic::rule::rule_definition::RuleDefinition;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::rule::rule_trigger::RuleTrigger;

/// Checks of the rules against each other.
pub(crate) struct RuleChecks<'d> {
  pub(crate) rules: &'d RuleDefinitions,
  pub(crate) events: &'d EventDefinitions,
}

impl<'d> RuleChecks<'d> {
  /// Reports rules that run each other by their events for ever.
  pub(crate) fn check(&self, loader: &mut DefinitionLoader) {
    let Some(round) = self.find_round() else {
      return;
    };

    loader.push_failure::<RuleDefinition>(
      round[0],
      "do",
      format!(
        "emits events without end, as nothing stops the round of '{}': write an 'if' that comes to fail, or \
         'once = true', in one of the rules",
        round.join("', '")
      ),
    );
  }

  /// Returns the names of rules that each emit the event the next one runs at, and the last that of the first, if any
  /// do so whatever holds.
  fn find_round(&self) -> Option<Vec<&'d str>> {
    let led_to: Vec<Vec<usize>> = self.rules.iter().map(|(_, rule)| self.list_led_to(rule)).collect();
    let mut led_from: Vec<Vec<usize>> = vec![Vec::new(); led_to.len()];

    for (rule, next) in led_to.iter().enumerate() {
      for next in next {
        led_from[*next].push(rule);
      }
    }

    // Rules that lead nowhere are taken away one by one, so those of a round and those that lead to one are left.
    let mut counts: Vec<usize> = led_to.iter().map(Vec::len).collect();
    let mut ended: Vec<usize> = (0..counts.len()).filter(|rule| counts[*rule] == 0).collect();

    while let Some(rule) = ended.pop() {
      for from in &led_from[rule] {
        counts[*from] -= 1;

        if counts[*from] == 0 {
          ended.push(*from);
        }
      }
    }

    let mut passed: Vec<usize> = vec![counts.iter().position(|count| *count > 0)?];

    loop {
      let next: usize = *led_to[*passed.last()?].iter().find(|next| counts[**next] > 0)?;

      if let Some(start) = passed.iter().position(|rule| *rule == next) {
        let names: Vec<&str> = self.rules.iter().map(|(_, rule)| rule.name.as_str()).collect();

        return Some(passed[start..].iter().map(|rule| names[*rule]).collect());
      }

      passed.push(next);
    }
  }

  /// Returns the places of the rules that an event of `rule` always runs at once, none for one that may not run itself.
  fn list_led_to(&self, rule: &DeclaredRule) -> Vec<usize> {
    if !Self::always_runs(rule) {
      return Vec::new();
    }

    rule
      .actions
      .iter()
      .filter_map(GameActionCall::get_emitted)
      // A delayed one is a timer, which may well repeat.
      .filter(|emitted| emitted.delay == 0.0)
      .filter_map(|emitted| self.events.find(emitted.event.get_name()))
      .flat_map(|event| self.rules.list_by_event(event))
      .filter(|next| self.rules.get(**next).is_some_and(Self::always_runs))
      .map(|next| next.get_index())
      .collect()
  }

  /// Returns whether `rule` runs at every event it waits for.
  fn always_runs(rule: &DeclaredRule) -> bool {
    matches!(rule.trigger, RuleTrigger::Event(_)) && rule.condition.is_none() && !rule.is_once
  }
}
