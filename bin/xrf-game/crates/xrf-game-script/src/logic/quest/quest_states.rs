use xrf_collections::BTreeMap;
use xrf_game_definition::DefinitionLoader;

use crate::logic::quest::quest_ending::QuestEnding;
use crate::logic::quest::quest_objectives::QuestObjectives;
use crate::logic::quest::written::quest_definition::QuestDefinition;
use crate::logic::state_machine::written::state_definition::StateDefinition;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;

/// States that every quest has, and its definition as that of the state machine it runs as.
pub struct QuestStates;

impl QuestStates {
  /// State of a quest until one of its starts is taken.
  pub const WAITING: &'static str = "waiting";

  /// Returns the state machine that the quest `name` is, with the objectives to add to it, or reports to `loader` that
  /// it writes `waiting` itself.
  pub(crate) fn create_state_machine(
    loader: &mut DefinitionLoader,
    name: &str,
    definition: QuestDefinition,
  ) -> Option<(StateMachineDefinition, Vec<QuestObjectives>)> {
    let QuestDefinition {
      starts,
      states: written,
      transitions,
      rewards: _,
      former: _,
    } = definition;

    if written.contains_key(Self::WAITING) {
      loader.push_failure::<QuestDefinition>(
        name,
        &format!("states.{}", Self::WAITING),
        "is a state that every quest has before it starts: write what leaves it under 'starts'",
      );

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
      autostart: true,
      subject: false,
      states,
      transitions,
    };

    Some((definition, objectives))
  }
}
