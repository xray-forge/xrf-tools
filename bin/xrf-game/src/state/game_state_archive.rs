use xrf_game_objects::{Archived, StateWriter};

use crate::state::game_level_state::GameLevelState;
use crate::state::game_state::GameState;

impl GameState {
  /// Writes the parts of the game's state a save keeps and the digest covers, in order: the world, the game's progress,
  /// then the level's place on the game graph and its entry count. Every other part is named here with why a save
  /// leaves it out, so a new field does not build until it is placed. A load replaces these parts between ticks and
  /// makes the rest again.
  pub fn write_saved<W: StateWriter>(&self, writer: &mut W) {
    let Self {
      world,
      progress,
      // Read from the tree at the game's start and never written in play: a load reads it again.
      static_data: _,
      level:
        GameLevelState {
          // Compared through the player it moves, as no engine digests a physics world whole; a load rebuilds it from
          // the registry's places.
          physics: _,
          // Made from the registry each step before anything moves, in the physics world a load rebuilds.
          obstacles: _,
          graph_level,
          // Read from the level's files at its open and never written: compared through the creatures it stands.
          navigation_grid: _,
          // The spawn's, fixed for the level: compared through the player climbing them.
          ladders: _,
          entered,
        },
      // What one tick's phases hand later phases, cleared at each tick's start and empty between ticks.
      channels: _,
      // Functions resolved at the game's start, which no step writes; what scripts keep lives in the world's stores.
      hooks: _,
      // Functions scripts set on objects: the kinds set and the binder classes are saved in the world's script stores,
      // from which a load sets the functions again.
      script_callbacks: _,
    } = self;

    writer.begin_struct();
    writer.write_field("world");
    world.write(writer);
    writer.write_field("progress");
    progress.write(writer);
    writer.write_field("level");
    writer.begin_struct();
    writer.write_field("graph_level");
    graph_level.write(writer);
    writer.write_field("entered");
    entered.write(writer);
    writer.end_struct();
    writer.end_struct();
  }
}
