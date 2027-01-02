use std::time::Duration;

use serde::Serialize;
use xrf_collections::BTreeMap;
use xrf_game_expression::{Condition, ExpressionFields};
use xrf_game_inventory::Loadouts;
use xrf_game_loop::{LoopStepper, LoopTime};
use xrf_game_script::{
  DeclaredStateMachine, GameActionCall, LogicClock, LogicId, LogicMoment, LogicTime, QuestTemplate, StateMachineForm,
  StateMachineId, StateMachineInstance, StateMachineInstanceId, TransitionInstanceId, TransitionTrigger,
};
use xrf_game_state::{GameState, GameTime};

use crate::read::logic::game_condition_text::GameConditionText;
use crate::read::logic::game_logic_text::GameLogicText;
use crate::read::logic::state_machine::game_quest_objective_reading::GameQuestObjectiveReading;
use crate::read::logic::state_machine::game_quest_target_reading::GameQuestTargetReading;
use crate::read::logic::state_machine::game_state_machine_list_row::GameStateMachineListRow;
use crate::read::logic::state_machine::game_state_machine_subject::GameStateMachineSubject;
use crate::read::logic::state_machine::game_state_reading::GameStateReading;
use crate::read::logic::state_machine::game_transition_reading::GameTransitionReading;

/// One state machine as a graph, with where it stands in it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStateMachineReading {
  #[serde(flatten)]
  pub row: GameStateMachineListRow,
  /// State it starts in.
  pub initial: String,
  /// Whether it starts with the game.
  pub is_autostart: bool,
  /// States, by name.
  pub states: Vec<GameStateReading>,
  /// Transitions, in the order they are evaluated.
  pub transitions: Vec<GameTransitionReading>,
  /// State machines whose state it asks for.
  pub reads: Vec<String>,
  /// State machines it starts.
  pub starts: Vec<String>,
}

impl GameStateMachineReading {
  /// Reads the state machine `id`, which `declared` declares. A quest started with parameters is read with its values.
  pub(crate) fn read(
    stepper: &LoopStepper<GameState>,
    id: StateMachineInstanceId,
    declared: &DeclaredStateMachine,
  ) -> Self {
    let state: &GameState = stepper.get_state();
    let declared: &DeclaredStateMachine = state.started_quests.get(id).unwrap_or(declared);
    let row: GameStateMachineListRow = Self::read_row(stepper, id, declared);
    let list_texts =
      |actions: &[GameActionCall]| actions.iter().map(|action| String::from(action.get_text())).collect();
    let instance: Option<&StateMachineInstance> = state.progress.state_machines.get(id);
    let fields: ExpressionFields = instance.map_or_else(|| id.to_fields(), StateMachineInstance::to_fields);
    let loadouts: &Loadouts = &state.get_inventory().config.loadouts;
    // Until the quest is read with values, what reads a parameter is shown as it is written.
    let template: Option<&QuestTemplate> = declared.template.as_ref();
    let mut transitions: Vec<GameTransitionReading> = Vec::new();
    // What completes an objective is shown with it, by its state and name.
    let mut completions: Vec<GameTransitionReading> = Vec::new();

    for ((number, _), transition) in state
      .static_data
      .state_machines
      .iter_transitions(id.state_machine)
      .zip(&declared.transitions)
    {
      let is_waiting: bool = !row.is_finished
        && row.state.as_deref().is_some_and(|state| transition.leaves(state))
        && !instance.is_some_and(|instance| instance.has_done(transition));
      let reading: GameTransitionReading = GameTransitionReading {
        name: transition.name.clone(),
        from: transition.from.clone(),
        to: transition.to.clone(),
        waits: GameLogicText::describe_wait(
          transition,
          template.and_then(|template| {
            template.find_read(
              &transition.get_path(declared.form),
              &["after", "after_game", "every", "every_game"],
            )
          }),
        ),
        condition: transition.condition.as_ref().map(Condition::get_text).map(String::from),
        rewards: match template {
          Some(template) => template.list_rewards(declared, transition),
          None => GameLogicText::list_rewards(declared.get_rewards(transition), loadouts),
        },
        actions: list_texts(&transition.actions),
        is_waiting,
        due_in_s: instance
          .filter(|_| is_waiting)
          .and_then(|instance| Self::find_due(stepper, &transition.trigger, instance)),
        failing: match (&transition.condition, &transition.trigger) {
          (Some(condition), trigger) if is_waiting && !matches!(trigger, TransitionTrigger::Event(_)) => {
            GameConditionText::list(stepper, condition, &fields)
          }
          _ => Vec::new(),
        },
        failed: state
          .logic_trace
          .get(LogicId::Transition(TransitionInstanceId::new(number, id)))
          .and_then(|entry| entry.failed.as_ref())
          .filter(|failed| is_waiting && instance.is_some_and(|instance| failed.tick >= instance.entered))
          .map(|failed| GameConditionText::describe(failed, state)),
      };

      if transition.objective.is_some() {
        completions.push(reading);
      } else {
        transitions.push(reading);
      }
    }

    Self {
      initial: declared.initial.clone(),
      is_autostart: declared.is_autostart,
      states: declared
        .states
        .iter()
        .map(|declared| GameStateReading {
          name: declared.name.clone(),
          is_final: declared.is_final,
          is_current: row.state.as_ref() == Some(&declared.name),
          // Shown with what leads to the state.
          rewards: match template {
            Some(_) => Vec::new(),
            None => GameLogicText::list_rewards(&declared.rewards, loadouts),
          },
          enter: list_texts(&declared.enter),
          target: declared
            .target
            .as_ref()
            .map(|target| GameQuestTargetReading::read(target, state)),
          objectives: declared
            .objectives
            .iter()
            .filter_map(|objective| {
              let completion: usize = completions
                .iter()
                .position(|it| it.name == objective.name && it.from.as_ref() == Some(&declared.name))?;

              Some(GameQuestObjectiveReading {
                name: objective.name.clone(),
                target: objective
                  .target
                  .as_ref()
                  .map(|target| GameQuestTargetReading::read(target, state)),
                is_done: instance.is_some_and(|instance| {
                  instance.state == declared.name && instance.done_objectives.contains(&objective.name)
                }),
                completion: completions.swap_remove(completion),
              })
            })
            .collect(),
        })
        .collect(),
      transitions,
      reads: declared.list_read().into_iter().map(String::from).collect(),
      starts: declared.list_started().map(String::from).collect(),
      row,
    }
  }

  /// Reads where `state_machine` stands, which `declared` declares, for each subject it runs for. A single row for one
  /// that runs for none, or for nobody yet.
  pub(crate) fn list_rows(
    stepper: &LoopStepper<GameState>,
    state_machine: StateMachineId,
    declared: &DeclaredStateMachine,
  ) -> Vec<GameStateMachineListRow> {
    let instances: &[StateMachineInstance] = stepper
      .get_state()
      .progress
      .state_machines
      .list_instances(state_machine);

    if instances.is_empty() {
      let id: StateMachineInstanceId = StateMachineInstanceId {
        state_machine,
        subject: None,
        number: None,
      };

      return vec![Self::read_row(stepper, id, declared)];
    }

    instances
      .iter()
      .map(|instance| Self::read_row(stepper, instance.id, declared))
      .collect()
  }

  /// Reads where the state machine `id` stands, which `declared` declares.
  fn read_row(
    stepper: &LoopStepper<GameState>,
    id: StateMachineInstanceId,
    declared: &DeclaredStateMachine,
  ) -> GameStateMachineListRow {
    let state: &GameState = stepper.get_state();
    let instance: Option<&StateMachineInstance> = state.progress.state_machines.get(id);
    let objectives: Option<usize> = instance
      .and_then(|instance| declared.find_state(&instance.state))
      .map(|state| state.objectives.len())
      .filter(|count| *count > 0);

    GameStateMachineListRow {
      name: id.write_name(&declared.name),
      is_quest: declared.form == StateMachineForm::Quest,
      subject: id.subject.map(|subject| GameStateMachineSubject {
        id: subject.get_raw(),
        name: state
          .world
          .objects
          .get_records()
          .get(subject)
          .map(|record| record.name.clone())
          .unwrap_or_default(),
      }),
      subjects: declared
        .has_subject
        .then(|| state.progress.state_machines.list_instances(id.state_machine).len()),
      state: instance.map(|instance| instance.state.clone()),
      is_finished: instance
        .and_then(|instance| declared.find_state(&instance.state))
        .is_some_and(|state| state.is_final),
      in_state_s: instance.map(|instance| Self::count_seconds_in_state(stepper, instance)),
      objectives,
      objectives_done: objectives.and(instance).map(|instance| instance.done_objectives.len()),
      values: match (instance, &declared.template) {
        (Some(instance), _) => GameLogicText::list_values(&instance.values, state),
        (None, Some(template)) => template
          .parameters
          .iter()
          .map(|parameter| (String::from(parameter.get_name()), parameter.describe_type()))
          .collect(),
        (None, None) => BTreeMap::new(),
      },
    }
  }

  /// Describes the state machine: where it stands, each state with its actions, and each transition, those it waits for
  /// marked `>`.
  pub(crate) fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = vec![self.row.describe_title()];

    for (label, names) in [("reads", &self.reads), ("starts", &self.starts)] {
      if !names.is_empty() {
        lines.push(format!("{label} {}", names.join(", ")));
      }
    }

    for state in &self.states {
      let kind: &str = match (state.is_final, state.name == self.initial) {
        (true, _) => " (final)",
        (false, true) => " (initial)",
        (false, false) => "",
      };

      lines.push(format!("state {}{kind}", state.name));
      lines.extend(
        state
          .target
          .iter()
          .map(|target| format!("    to {}", target.describe())),
      );
      lines.extend(state.rewards.iter().map(|reward| format!("    reward {reward}")));
      lines.extend(state.enter.iter().map(|action| format!("    do {action}")));
      lines.extend(
        state
          .objectives
          .iter()
          .map(|objective| format!("    {}", objective.describe())),
      );
    }

    for transition in &self.transitions {
      let mark: &str = if transition.is_waiting { ">" } else { " " };

      lines.push(format!("{mark} {}", transition.describe()));
      lines.extend(transition.rewards.iter().map(|reward| format!("    reward {reward}")));
      lines.extend(transition.actions.iter().map(|action| format!("    do {action}")));
    }

    lines
  }

  /// Returns the seconds of play until time next evaluates a transition of `instance` that waits for `trigger`, at the
  /// game clock's present speed. `None` once its time has passed, and while the game clock it waits by stands still.
  fn find_due(
    stepper: &LoopStepper<GameState>,
    trigger: &TransitionTrigger,
    instance: &StateMachineInstance,
  ) -> Option<f64> {
    let (TransitionTrigger::After(period) | TransitionTrigger::Deadline(period) | TransitionTrigger::Interval(period)) =
      trigger
    else {
      return None;
    };
    let LoopTime { tick, step } = *stepper.get_time();
    let LogicMoment {
      tick: since,
      game_time: since_game,
    } = instance.get_origin(trigger);
    // Counted as the clock does, in ticks or game milliseconds, up to the last tick run.
    let (passed, unit, in_tick): (u64, Duration, u64) = match period.clock {
      LogicClock::Play => (tick.saturating_sub(since + 1), step, 1),
      LogicClock::Game => {
        let time: &GameTime = &stepper.get_state().progress.time;

        (
          time.get_elapsed().saturating_sub(since_game),
          Duration::from_millis(1),
          time.get_elapsed_per_tick(),
        )
      }
    };
    let length: u64 = LogicTime::count_ticks(period.length, unit);
    let left: u64 = match trigger {
      TransitionTrigger::Interval(_) => length - passed % length,
      _ => length.saturating_sub(passed),
    };

    (left > 0 && in_tick > 0).then_some(left as f64 / in_tick as f64 * step.as_secs_f64())
  }

  /// Returns the seconds of play since `instance` entered its state.
  fn count_seconds_in_state(stepper: &LoopStepper<GameState>, instance: &StateMachineInstance) -> f64 {
    let ticks: u64 = stepper.get_time().tick.saturating_sub(instance.entered);

    ticks as f64 * stepper.get_time().step.as_secs_f64()
  }
}
