use std::sync::Arc;

use xrf_game_definition::DefinitionReference;
use xrf_game_facts::{FactDefinitions, FactKind};

/// Part of the world that tells when it changes. A condition reads it, a change is told by it, and what waits is found
/// by it, so nothing waits for a change that nobody tells.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum WorldRead {
  /// Value of the fact of this number.
  Fact(u32),
  /// State of the state machine of this name.
  StateMachine(Arc<str>),
  /// Who holds how many items of this name, in lowercase.
  Items(Arc<str>),
  /// Who is inside the volume of this name, in lowercase.
  Volume(Arc<str>),
  /// Which creatures are alive.
  Life,
}

impl WorldRead {
  /// Returns the reads of the facts `named`, without those that `facts` does not declare.
  pub(crate) fn list_facts(
    named: &[DefinitionReference<FactKind>],
    facts: &FactDefinitions,
  ) -> impl Iterator<Item = Self> {
    named
      .iter()
      .filter_map(|fact| facts.find(fact.get_name()))
      .map(|fact| Self::Fact(fact.get_number()))
  }

  pub(crate) fn of_state_machine(name: &str) -> Self {
    Self::StateMachine(Arc::from(name))
  }

  /// Creates the read of the items of `name`, which X-Ray writes in any case.
  pub(crate) fn of_items(name: &str) -> Self {
    Self::Items(Arc::from(name.to_ascii_lowercase()))
  }

  /// Creates the read of the volume `name`, which a level writes in any case.
  pub(crate) fn of_volume(name: &str) -> Self {
    Self::Volume(Arc::from(name.to_ascii_lowercase()))
  }
}
