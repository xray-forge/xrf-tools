use xrf_collections::OrderedMap;
use xrf_game_definition::DefinitionLoader;
use xrf_game_facts::FactDefinitions;

use crate::logic::quest::declared_objective::DeclaredObjective;
use crate::logic::quest::quest_ending::QuestEnding;
use crate::logic::quest::quest_target::QuestTarget;
use crate::logic::quest::written::objective_definition::ObjectiveDefinition;
use crate::logic::quest::written::quest_definition::QuestDefinition;
use crate::logic::quest::written::trigger_definition::TriggerDefinition;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;

/// Target and objectives that a state of a quest is written with.
pub(crate) struct QuestObjectives {
  pub(crate) state: String,
  pub(crate) target: Option<String>,
  pub(crate) objectives: OrderedMap<String, ObjectiveDefinition>,
  pub(crate) next: Option<String>,
}

impl QuestObjectives {
  /// Gives its state of `quest` the target and the objectives, or reports to `loader` why it cannot have them.
  ///
  /// Each objective becomes a transition that leaves the quest in the state, and `next` one that waits for them all.
  /// Both come after the written transitions of their priority, so of those that one event or change wakes, one that
  /// leaves the state early is taken first.
  pub(crate) fn add(self, loader: &mut DefinitionLoader, quest: &mut DeclaredStateMachine, facts: &FactDefinitions) {
    let Self {
      state,
      target,
      objectives,
      next,
    } = self;
    let mut failures: Vec<(String, String)> = Vec::new();
    let mut declared: Vec<DeclaredObjective> = Vec::with_capacity(objectives.len());

    if QuestEnding::find(&state).is_some() {
      for (path, is_written) in [
        ("target", target.is_some()),
        ("objectives", !objectives.is_empty()),
        ("next", next.is_some()),
      ] {
        if is_written {
          loader.push_failure::<QuestDefinition>(
            &quest.name,
            &format!("states.{state}.{path}"),
            String::from("is of an ending, which asks nothing more of the player"),
          );
        }
      }

      return;
    }

    if target.is_some() && !objectives.is_empty() {
      failures.push((
        String::from("target"),
        String::from("stands beside 'objectives', each of which has a target of its own: leave it out"),
      ));
    }

    if next.is_some() && objectives.is_empty() {
      failures.push((
        String::from("next"),
        String::from("waits for objectives, and the state has none: write a transition"),
      ));
    }

    let mut read_target = |path: String, target: Option<String>| -> Option<QuestTarget> {
      match QuestTarget::read(&target?, facts) {
        Ok(target) => Some(target),
        Err(problem) => {
          failures.push((path, problem));

          None
        }
      }
    };
    let target: Option<QuestTarget> = read_target(String::from("target"), target);
    let mut triggers: Vec<(String, TriggerDefinition)> = Vec::with_capacity(objectives.len());

    for (name, ObjectiveDefinition { target, done }) in objectives {
      declared.push(DeclaredObjective {
        target: read_target(format!("objectives.{name}.target"), target),
        name: name.clone(),
      });
      triggers.push((name, done));
    }

    for (name, done) in triggers {
      let TriggerDefinition {
        on,
        changed,
        after,
        after_game,
        every,
        every_game,
        r#if: condition,
      } = done;
      let path: String = format!("objectives.{name}.done");

      match TransitionTrigger::read(on, changed, after, after_game, every, every_game) {
        Ok(TransitionTrigger::Condition) if condition.is_none() => {
          failures.push((
            path,
            String::from("waits for nothing: write an 'if', or what it waits for"),
          ));
        }
        Ok(trigger) => quest.transitions.push(DeclaredTransition {
          objective: Some(name.clone()),
          name,
          from: Some(state.clone()),
          spared: None,
          to: state.clone(),
          trigger,
          condition,
          priority: 0,
          rewards: None,
          actions: Vec::new(),
        }),
        Err(problem) => failures.push((path, problem)),
      }
    }

    quest.transitions.extend(next.map(|next| DeclaredTransition {
      name: String::from("next"),
      from: Some(state.clone()),
      spared: None,
      objective: None,
      to: next,
      trigger: TransitionTrigger::Objectives,
      condition: None,
      priority: 0,
      rewards: None,
      actions: Vec::new(),
    }));

    if let Some(state) = quest.states.iter_mut().find(|declared| declared.name == state) {
      state.target = target;
      state.objectives = declared;
    }

    for (path, problem) in failures {
      loader.push_failure::<QuestDefinition>(&quest.name, &format!("states.{state}.{path}"), problem);
    }
  }
}
