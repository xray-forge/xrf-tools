use std::sync::Arc;

use xrf_game_graph::{GameGraph, GamePatrols};

use crate::locomotion::locomotion_config::LocomotionConfig;

/// What the navigation systems read and no step writes, read once at the game's start and kept in its static data:
/// the creature sections' walking speeds and turn rates, the spawn's patrols and the game graph placing them on levels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NavigationConfig {
  /// Each creature section's walking and running speeds and rotation rate.
  pub locomotion: Arc<LocomotionConfig>,
  /// The spawn's patrols, which followers walk.
  pub patrols: Arc<GamePatrols>,
  /// The game graph, placing patrols on levels.
  pub graph: Arc<GameGraph>,
}
