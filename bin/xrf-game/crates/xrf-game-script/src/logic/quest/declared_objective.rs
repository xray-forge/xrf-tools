use serde::Serialize;

use crate::logic::quest::quest_target::QuestTarget;

/// Objective of a quest's state. The transition that completes it is among those of the quest.
#[derive(Debug, Serialize)]
pub struct DeclaredObjective {
  pub name: String,
  pub target: Option<QuestTarget>,
}
