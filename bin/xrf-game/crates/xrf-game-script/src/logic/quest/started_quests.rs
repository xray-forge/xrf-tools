use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_expression::ExpressionFields;

use crate::api::game_object_api::GameObjectApi;
use crate::logic::condition::condition_reads::ConditionReads;
use crate::logic::quest::started_quest::StartedQuest;
use crate::logic::state_machine::declared::declared_state_machine::DeclaredStateMachine;
use crate::logic::state_machine::declared::declared_transition::DeclaredTransition;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::run::state_machine_instance::StateMachineInstance;
use crate::logic::state_machine::run::state_machine_instance_id::StateMachineInstanceId;
use crate::logic::state_machine::run::transition_instance_id::TransitionInstanceId;
use crate::logic::trace::logic_trace::LogicTrace;
use crate::logic::wake::world_read::WorldRead;

/// Quests started with parameters, each as its definition reads with its own values.
///
/// They follow from the definitions and the values that the state machines keep: neither saved nor digested, and read
/// again after a load.
#[derive(Debug, Default)]
pub struct StartedQuests {
  quests: BTreeMap<StateMachineInstanceId, StartedQuest>,
  /// Transitions by what wakes each for its values alone. What wakes them whatever the values are is found by the
  /// definitions.
  waiting: BTreeMap<WorldRead, BTreeSet<TransitionInstanceId>>,
}

impl StartedQuests {
  /// Returns the quest `id`, or `None` for one that is not read yet and for what is started without parameters.
  pub fn get(&self, id: StateMachineInstanceId) -> Option<&DeclaredStateMachine> {
    self.quests.get(&id).map(|quest| &quest.declared)
  }

  /// Returns the transitions that a change of `read` wakes for their values.
  pub(crate) fn list_by_read(&self, read: &WorldRead) -> impl Iterator<Item = TransitionInstanceId> {
    self.waiting.get(read).into_iter().flatten().copied()
  }

  /// Reads each of `ids` that started or has other values than before, and forgets each that ended, also in `trace`.
  /// One that no longer reads, as its definition changed since the save, is cancelled.
  pub(crate) fn update(
    &mut self,
    api: &mut GameObjectApi<'_>,
    ids: impl IntoIterator<Item = StateMachineInstanceId>,
    trace: &mut LogicTrace,
  ) {
    let definitions: &StateMachineDefinitions = api.context.logic.definitions.state_machines;

    for id in ids {
      let Some(number) = id.number else {
        continue;
      };
      let values: Option<ExpressionFields> = api
        .context
        .logic
        .state_machines
        .get(id)
        .map(|row: &StateMachineInstance| row.values.clone());

      if let (Some(quest), Some(values)) = (self.quests.get(&id), &values)
        && quest.values == *values
      {
        continue;
      }

      self.remove(id);

      let Some(values) = values else {
        trace.forget_quest(number);

        continue;
      };
      let Some((template, written)) = definitions
        .get(id.state_machine)
        .and_then(|declared| Some((declared, declared.template.as_ref()?)))
      else {
        continue;
      };

      match written.create(
        &template.name,
        &values,
        api.context.fact_definitions,
        api.context.logic.event_definitions,
      ) {
        Ok(declared) => self.insert(definitions, id, values, declared),
        Err(problem) => {
          log::warn!(
            "Quest '{}' is cancelled, as it no longer reads with its values: {problem}",
            id.write_name(&template.name)
          );
          api.context.logic.state_machines.remove(id);
        }
      }
    }
  }

  fn insert(
    &mut self,
    definitions: &StateMachineDefinitions,
    id: StateMachineInstanceId,
    values: ExpressionFields,
    declared: DeclaredStateMachine,
  ) {
    let list_reads = |transition: &DeclaredTransition| -> BTreeSet<WorldRead> {
      transition
        .condition
        .as_ref()
        .filter(|_| transition.trigger.hears_changes())
        .map(|condition| ConditionReads::of(condition).tracked)
        .unwrap_or_default()
    };
    let mut reads: Vec<(WorldRead, TransitionInstanceId)> = Vec::new();

    for ((number, written), transition) in definitions
      .iter_transitions(id.state_machine)
      .zip(&declared.transitions)
      .filter(|(_, transition)| transition.from.as_ref() != Some(&declared.initial))
    {
      let known: BTreeSet<WorldRead> = list_reads(written);

      reads.extend(
        list_reads(transition)
          .into_iter()
          .filter(|read| !known.contains(read))
          .map(|read| (read, TransitionInstanceId::new(number, id))),
      );
    }

    for (read, transition) in &reads {
      self.waiting.entry(read.clone()).or_default().insert(*transition);
    }

    self.quests.insert(
      id,
      StartedQuest {
        values,
        declared,
        reads,
      },
    );
  }

  fn remove(&mut self, id: StateMachineInstanceId) {
    let Some(quest) = self.quests.remove(&id) else {
      return;
    };

    for (read, transition) in quest.reads {
      if let Some(waiting) = self.waiting.get_mut(&read) {
        waiting.remove(&transition);

        if waiting.is_empty() {
          self.waiting.remove(&read);
        }
      }
    }
  }
}
