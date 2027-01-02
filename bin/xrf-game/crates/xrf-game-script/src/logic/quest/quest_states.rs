use xrf_collections::BTreeMap;
use xrf_game_definition::DefinitionFieldIssue;
use xrf_game_expression::ExpressionScope;
use xrf_game_facts::FactDefinitions;

use crate::logic::quest::quest_ending::QuestEnding;
use crate::logic::quest::quest_objectives::QuestObjectives;
use crate::logic::quest::quest_template::QuestTemplate;
use crate::logic::quest::written::deadline_definition::DeadlineDefinition;
use crate::logic::quest::written::quest_definition::QuestDefinition;
use crate::logic::quest::written::rewards_definition::RewardsDefinition;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::state_machine_form::StateMachineForm;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::written::state_definition::StateDefinition;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;
use crate::logic::wake::logic_clock::LogicClock;
use crate::logic::wake::logic_period::LogicPeriod;

/// States that every quest has, and its definition as that of the state machine it runs as.
pub struct QuestStates;

impl QuestStates {
  /// State of a quest until one of its starts is taken.
  pub const WAITING: &'static str = "waiting";

  /// Creates the quest `name` from its `definition`, read in `scope`, whose facts `facts` declares. It is the one that
  /// `template` writes, if it has parameters and none of them a value.
  ///
  /// # Errors
  ///
  /// Returns what is wrong with the fields that its parts do not check by themselves.
  pub(crate) fn create_quest(
    name: &str,
    mut definition: QuestDefinition,
    scope: ExpressionScope<'_>,
    facts: &FactDefinitions,
    template: Option<QuestTemplate>,
  ) -> Result<DeclaredStateMachine, Vec<DefinitionFieldIssue>> {
    let mut failures: Vec<(String, String)> = Vec::new();
    let former: BTreeMap<String, String> = std::mem::take(&mut definition.former.0);
    let rewards: Option<RewardsDefinition> = definition.rewards.take();
    let deadline: Option<DeadlineDefinition> = definition.deadline.take();
    let quest: Option<DeclaredStateMachine> = Self::create_state_machine(&mut failures, definition, template.is_none())
      .and_then(|(definition, objectives)| {
        let mut quest: DeclaredStateMachine =
          DeclaredStateMachine::new(&mut failures, String::from(name), StateMachineForm::Quest, definition)?;

        quest.former = former;
        quest.template = template;

        if let Some(rewards) = rewards
          && let Some(done) = quest
            .states
            .iter_mut()
            .find(|state| state.name == QuestEnding::Done.get_state())
        {
          done.rewards = rewards.into_rewards();
        }

        for objectives in objectives {
          objectives.add(&mut failures, &mut quest, scope, facts);
        }

        if let Some(deadline) = deadline {
          match Self::create_deadline(deadline) {
            Ok(transition) => quest.transitions.push(transition),
            Err((path, problem)) => failures.push((String::from(path), problem)),
          }
        }

        quest.sort_transitions();

        Some(quest)
      });

    quest.filter(|_| failures.is_empty()).ok_or_else(|| {
      failures
        .into_iter()
        .map(|(path, message)| DefinitionFieldIssue { path, message })
        .collect()
    })
  }

  /// Returns the transition that ends a quest at its `deadline`.
  ///
  /// # Errors
  ///
  /// Returns the reason that it has no one time, or leads to no ending, with the path of the field.
  fn create_deadline(deadline: DeadlineDefinition) -> Result<DeclaredTransition, (&'static str, String)> {
    let DeadlineDefinition { after, after_game, to } = deadline;
    let (clock, seconds): (LogicClock, f32) = match (after, after_game) {
      (Some(seconds), None) => (LogicClock::Play, seconds),
      (None, Some(seconds)) => (LogicClock::Game, seconds),
      _ => {
        return Err((
          TransitionTrigger::DEADLINE,
          String::from("needs one time: write either 'after' or 'after_game'"),
        ));
      }
    };
    let period: LogicPeriod =
      LogicPeriod::read(clock, seconds).map_err(|problem| (TransitionTrigger::DEADLINE, problem))?;

    if QuestEnding::find(&to).is_none() {
      return Err((
        "deadline.to",
        format!("leads to '{to}', and a deadline ends the quest: write 'failed', 'cancelled' or 'done'"),
      ));
    }

    Ok(DeclaredTransition {
      name: String::from(TransitionTrigger::DEADLINE),
      from: None,
      spared: Some(String::from(Self::WAITING)),
      objective: None,
      to,
      trigger: TransitionTrigger::Deadline(period),
      condition: None,
      priority: 0,
      rewards: None,
      actions: Vec::new(),
    })
  }

  /// Returns the state machine that a quest is, with the objectives to add to it, or adds to `failures` that it writes
  /// `waiting` itself.
  fn create_state_machine(
    failures: &mut Vec<(String, String)>,
    definition: QuestDefinition,
    is_autostart: bool,
  ) -> Option<(StateMachineDefinition, Vec<QuestObjectives>)> {
    let QuestDefinition {
      starts,
      states: written,
      transitions,
      parameters: _,
      deadline: _,
      rewards: _,
      former: _,
    } = definition;

    if written.contains_key(Self::WAITING) {
      failures.push((
        format!("states.{}", Self::WAITING),
        String::from("is a state that every quest has before it starts: write what leaves it under 'starts'"),
      ));

      return None;
    }

    let mut objectives: Vec<QuestObjectives> = Vec::new();
    let mut states: BTreeMap<String, StateDefinition> = written
      .into_iter()
      .map(|(state, definition)| {
        let is_final: bool = QuestEnding::find(&state).is_some();

        objectives.push(QuestObjectives {
          state: state.clone(),
          target: definition.target,
          objectives: definition.objectives,
          next: definition.next,
        });

        (
          state,
          StateDefinition {
            enter: definition.enter,
            r#final: is_final,
            transitions: definition.transitions,
          },
        )
      })
      .collect();

    states.insert(
      String::from(Self::WAITING),
      StateDefinition {
        enter: Vec::new(),
        r#final: false,
        transitions: starts,
      },
    );

    for ending in QuestEnding::LIST {
      states
        .entry(String::from(ending.get_state()))
        .or_insert_with(|| StateDefinition {
          enter: Vec::new(),
          r#final: true,
          transitions: Default::default(),
        });
    }

    let definition: StateMachineDefinition = StateMachineDefinition {
      initial: String::from(Self::WAITING),
      autostart: is_autostart,
      subject: false,
      states,
      transitions,
    };

    Some((definition, objectives))
  }
}
