use std::sync::Arc;

use xrf_game_movement::{CharacterBody, MovementMode, Mover, WalkState};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};

use crate::state::game_frame::GameFrame;
use crate::state::game_pose::GamePose;
use crate::state::game_state::GameState;

impl GameState {
  /// Builds the frame of the current state. It only reads, as a frame is presentation's copy and must change nothing.
  pub(crate) fn build_frame(&self) -> GameFrame {
    xrf_profiler::scope!("game frame");

    let objects: &ObjectRegistry = &self.world.objects;
    let still: CharacterBody = CharacterBody::default();
    let body: &CharacterBody = self.get_player_body().unwrap_or(&still);
    let mode: MovementMode = self.get_player_mover().map(Mover::get_mode).unwrap_or_default();
    let walk: &WalkState = body.get_walk();

    GameFrame {
      camera: *body.get_camera(),
      view: self
        .world
        .stores
        .views
        .get(self.world.player)
        .copied()
        .unwrap_or_default(),
      teleports: objects.get_teleports(self.world.player),
      held: self
        .world
        .stores
        .intents
        .get(self.world.player)
        .map(|intent| intent.input.get_keys())
        .unwrap_or_default(),
      feet: body.get_feet(),
      mode,
      stance: walk.stance,
      lean: walk.lean_roll,
      control: match mode {
        MovementMode::Walk => walk.control,
        MovementMode::Fly | MovementMode::NavWalk | MovementMode::Falling | MovementMode::Down => 0.0,
      },
      gait: walk.footing.map(|footing| footing.pace),
      is_limping: self.world.stores.health.limping.contains(self.world.player),
      ground: walk
        .character
        .get()
        .and_then(|character| self.level.physics.get_character(character).ok())
        .map(|character| character.ground),
      time_of_day: self.progress.time.get_time_of_day(),
      elapsed: self.progress.time.get_elapsed(),
      elapsed_per_tick: self.progress.time.get_elapsed_per_tick(),
      time_factor: self.progress.time.get_clock().factor,
      poses: objects
        .get_online()
        .iter()
        .filter(|(id, _)| objects.get_parent(*id).is_none())
        .filter_map(|(id, _)| self.find_pose(id))
        .collect(),
      flights: self.list_flights(),
      level_entered: self.level.entered,
      graph_level: self.level.graph_level,
      player: self.world.player,
      hand: self.get_hand_frame(),
    }
  }

  /// Returns the pose of online object `id`; `None` without a record.
  fn find_pose(&self, id: ObjectId) -> Option<GamePose> {
    let objects: &ObjectRegistry = &self.world.objects;
    let record: &ObjectRecord = objects.get_records().get(id)?;

    Some(GamePose {
      id,
      position: record.position,
      direction: record.direction,
      teleports: objects.get_teleports(id),
      motion: self.world.stores.animation.motions.get(id).cloned(),
      bones: self.find_fallen_bones(id),
      visual: objects.get_visuals().get(id).map(|visual| Arc::clone(&visual.name)),
      appearance: self.get_inventory().find_appearance(objects, id),
      light: self.find_light(record),
      creature_type: self.find_creature_type(id),
      is_moving: self.world.stores.projectiles.contains(id) || self.world.stores.rigid_bodies.contains(id),
    })
  }
}
