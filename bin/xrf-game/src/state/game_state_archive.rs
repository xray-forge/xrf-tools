use xrf_game_objects::{StateDigest, StateHasher};
use xrf_game_world::{DigestArchive, StateArchive, TransientKind};

use crate::state::game_level_state::GameLevelState;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;

impl GameState {
  /// Walks the game's whole state, the coverage of saves and digests: the world's parts, then every other part saved
  /// or transient for its reason. Every field is named, so a new one does not build until it is listed here.
  pub fn archive(&self, archive: &mut dyn StateArchive) {
    let Self {
      world,
      progress: GameProgress { time, alife },
      static_data: _,
      level:
        GameLevelState {
          physics: _,
          graph_level,
          navigation_grid: _,
          ladders: _,
          entered,
        },
      movement,
      stamina,
      inventory,
      channels: _,
      material_sounds,
      patrol_routes,
      formation_slots,
      navigation,
      locomotion,
      creature_motions,
      bodies,
      hooks: _,
      script_callbacks: _,
    } = self;

    world.archive(archive);
    archive.save("time", time);
    archive.save("alife", alife);
    archive.skip("static_data", TransientKind::StaticData);
    // Compared through the player it moves: no engine compares or digests a physics world whole.
    archive.skip("level.physics", TransientKind::Physics);
    archive.save("level.graph_level", graph_level);
    // Read from the level's files at its open and never written: compared through the creatures it stands.
    archive.skip("level.navigation_grid", TransientKind::StaticData);
    // The spawn's, fixed for the level: compared through the player climbing them.
    archive.skip("level.ladders", TransientKind::StaticData);
    archive.save("level.entered", entered);
    archive.save("movement", movement);
    archive.save("stamina", stamina);
    archive.save("inventory", inventory);
    archive.skip("channels", TransientKind::Channels);
    archive.save("material_sounds", material_sounds);
    archive.save("patrol_routes", patrol_routes);
    archive.save("formation_slots", formation_slots);
    archive.save("navigation", navigation);
    archive.save("locomotion", locomotion);
    archive.save("creature_motions", creature_motions);
    archive.save("bodies", bodies);
    // Functions resolved at the game's start, which no step writes; what scripts keep lives in the world's stores.
    archive.skip("hooks", TransientKind::Hooks);
    // Functions scripts set on objects: the kinds set and the binder classes are saved in the world's script stores,
    // from which a load sets the functions again.
    archive.skip("script_callbacks", TransientKind::Hooks);
  }
}

impl StateDigest for GameState {
  /// Digests the parts the walk saves, in its order.
  fn digest(&self, hasher: &mut StateHasher) {
    self.archive(&mut DigestArchive { hasher });
  }
}
