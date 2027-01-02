use std::cmp::Reverse;

use serde::Serialize;
use xrf_collections::{BTreeMap, BTreeSet, OrderedMap};

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::quest::quest_reward::QuestReward;
use crate::logic::quest::quest_template::QuestTemplate;
use crate::logic::quest::written::rewards_definition::RewardsDefinition;
use crate::logic::state_machine::declared::declared_state::DeclaredState;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::state_machine_form::StateMachineForm;
use crate::logic::state_machine::declared::transition_trigger::TransitionTrigger;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;
use crate::logic::state_machine::written::transition_definition::TransitionDefinition;

/// State machine of a game, a quest among them.
#[derive(Debug, Serialize)]
pub struct DeclaredStateMachine {
  pub name: String,
  /// Kind of definition it is written as.
  pub form: StateMachineForm,
  /// State it starts in, one of `states`.
  pub initial: String,
  /// Whether it starts with the game.
  pub is_autostart: bool,
  /// Whether it runs for a subject, and for several at once.
  pub has_subject: bool,
  /// States, by name.
  pub states: Vec<DeclaredState>,
  /// Transitions, in the order they are evaluated: by priority, then those of each state as written, then those out of
  /// every state.
  pub transitions: Vec<DeclaredTransition>,
  /// States that a quest had before, each with the one that a save in it goes on in. Empty for what is no quest.
  pub former: BTreeMap<String, String>,
  /// What a quest with parameters is read from for each that is started; `None` for one without, and for one started.
  #[serde(skip)]
  pub template: Option<QuestTemplate>,
}

impl DeclaredStateMachine {
  /// Returns whether `transition` starts a quest with parameters: the action that starts one asks it, and nothing wakes
  /// it later.
  pub(crate) fn is_asked_once(&self, transition: &DeclaredTransition) -> bool {
    self.template.is_some() && transition.from.as_ref() == Some(&self.initial)
  }

  /// Creates the state machine `name` from its `definition`, which is written in the `form`, or adds to `failures`
  /// why a transition waits for nothing sound, with its path.
  pub(crate) fn new(
    failures: &mut Vec<(String, String)>,
    name: String,
    form: StateMachineForm,
    definition: StateMachineDefinition,
  ) -> Option<Self> {
    let StateMachineDefinition {
      initial,
      autostart: is_autostart,
      subject: has_subject,
      states: written,
      transitions: shared,
    } = definition;
    let mut states: Vec<DeclaredState> = Vec::with_capacity(written.len());
    let mut transitions: Vec<Option<DeclaredTransition>> = Vec::new();
    let mut declare = |from: Option<&str>, written: OrderedMap<String, TransitionDefinition>| {
      for (transition_name, transition) in written {
        let TransitionDefinition {
          on,
          changed,
          after,
          after_game,
          every,
          every_game,
          r#if: condition,
          to,
          priority,
          rewards,
          r#do: actions,
        } = transition;

        transitions.push(
          match TransitionTrigger::read(on, changed, after, after_game, every, every_game) {
            Ok(trigger) => Some(DeclaredTransition {
              name: transition_name,
              from: from.map(String::from),
              spared: (form == StateMachineForm::Quest && from.is_none()).then(|| initial.clone()),
              objective: None,
              to,
              trigger,
              condition,
              priority,
              rewards: rewards.map(RewardsDefinition::into_rewards),
              actions,
            }),
            Err(problem) => {
              let path: String = form.get_transitions_path(from);

              failures.push((format!("{path}.{transition_name}"), problem));

              None
            }
          },
        );
      }
    };

    for (state, definition) in written {
      declare(Some(&state), definition.transitions);
      states.push(DeclaredState {
        name: state,
        enter: definition.enter,
        is_final: definition.r#final,
        rewards: Vec::new(),
        target: None,
        objectives: Vec::new(),
      });
    }

    declare(None, shared);

    let mut state_machine: Self = Self {
      name,
      form,
      initial,
      is_autostart,
      has_subject,
      states,
      transitions: transitions.into_iter().collect::<Option<_>>()?,
      former: BTreeMap::new(),
      template: None,
    };

    state_machine.sort_transitions();

    Some(state_machine)
  }

  /// Puts its transitions in the order they are evaluated.
  pub(crate) fn sort_transitions(&mut self) {
    // Stable, so those of one priority stay as written.
    self.transitions.sort_by_key(|transition| Reverse(transition.priority));
  }

  /// Returns the state `name`.
  pub fn find_state(&self, name: &str) -> Option<&DeclaredState> {
    self
      .states
      .binary_search_by(|state| state.name.as_str().cmp(name))
      .ok()
      .map(|index| &self.states[index])
  }

  /// Returns the transitions out of `state`, in the order they are evaluated; none out of a final one.
  pub fn list_transitions(&self, state: &DeclaredState) -> impl Iterator<Item = &DeclaredTransition> {
    self
      .transitions
      .iter()
      .filter(|transition| !state.is_final && transition.leaves(&state.name))
  }

  /// Returns what taking `transition` pays.
  pub fn get_rewards<'r>(&'r self, transition: &'r DeclaredTransition) -> &'r [QuestReward] {
    match &transition.rewards {
      Some(rewards) => rewards,
      None => self.find_state(&transition.to).map_or(&[], |state| &state.rewards),
    }
  }

  /// Returns everything that it may pay.
  pub fn list_rewards(&self) -> impl Iterator<Item = &QuestReward> {
    self
      .states
      .iter()
      .flat_map(|state| &state.rewards)
      .chain(self.transitions.iter().filter_map(|it| it.rewards.as_ref()).flatten())
  }

  /// Returns the names of the state machines whose state its conditions ask for, sorted.
  pub fn list_read(&self) -> BTreeSet<&str> {
    self
      .transitions
      .iter()
      .filter_map(|transition| transition.condition.as_ref())
      .flat_map(ConditionReads::list_state_machines)
      .collect()
  }

  /// Returns the actions of its states, then those of its transitions.
  pub fn list_actions(&self) -> impl Iterator<Item = &GameActionCall> {
    self
      .states
      .iter()
      .flat_map(|state| &state.enter)
      .chain(self.transitions.iter().flat_map(|transition| &transition.actions))
  }

  /// Returns the names of the state machines its actions start.
  pub fn list_started(&self) -> impl Iterator<Item = &str> {
    self.list_actions().filter_map(GameActionCall::get_started)
  }
}
