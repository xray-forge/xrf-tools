use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use xrf_anm::AnmFile;
use xrf_game_loop::LoopFrame;
use xrf_game_movement::{MovementCamera, MovementMode};
use xrf_physics::GroundState;

use crate::state::game_frame::GameFrame;
use crate::view::camera_effects::game_camera_animation::GameCameraAnimation;
use crate::view::camera_effects::game_camera_effects_config::GameCameraEffectsConfig;
use crate::view::camera_effects::game_head_bob::GameHeadBob;
use crate::view::camera_effects::game_move_effect::GameMoveEffect;

/// Camera effects over the walking actor's drawn view, run by presentation at the frame rate and never by the loop:
/// the head bob, and a move animation as a move starts on the ground, one at a time (`eCEActorMoving`).
#[derive(Debug, Default)]
pub(crate) struct GameCameraEffects {
  head_bob: GameHeadBob,
  /// Move animations by the move starting them.
  moves: BTreeMap<GameMoveEffect, Arc<AnmFile>>,
  /// Move animation playing.
  playing: Option<GameCameraAnimation>,
  /// Moves the actor made at the last tick read on the ground, so a move starting is told apart.
  made: Vec<GameMoveEffect>,
  /// Last tick read.
  tick: Option<u64>,
  /// Last instant the effects ran at.
  ran_at: Option<Instant>,
}

impl GameCameraEffects {
  /// Control acceleration in m/s² at which a move animation plays whole (`max_scale`).
  const FULL_MOVE_CONTROL: f32 = 70.0;

  pub(crate) fn new(config: GameCameraEffectsConfig) -> Self {
    Self {
      head_bob: GameHeadBob::new(config.head_bob),
      moves: config.moves,
      ..Self::default()
    }
  }

  /// Returns the seconds since the effects last ran, now at `now`; none the first time and while `is_paused`, so a
  /// paused game holds its effects still.
  pub(crate) fn advance_to(&mut self, now: Instant, is_paused: bool) -> f32 {
    let seconds: f32 = self
      .ran_at
      .map_or(0.0, |ran_at| now.saturating_duration_since(ran_at).as_secs_f32());

    self.ran_at = Some(now);

    if is_paused { 0.0 } else { seconds }
  }

  /// Runs the effects `seconds` on by the `latest` tick and returns `camera` with them. A move starting on the ground
  /// with its keys pushing plays its animation, at the push's share of [`Self::FULL_MOVE_CONTROL`], unless one plays.
  pub(crate) fn apply(
    &mut self,
    camera: &MovementCamera,
    latest: &LoopFrame<GameFrame>,
    seconds: f32,
  ) -> MovementCamera {
    let frame: &GameFrame = &latest.state;

    if self.tick != Some(latest.tick) {
      self.tick = Some(latest.tick);
      self.read_moves(frame);
    }

    if let Some(playing) = &mut self.playing {
      playing.advance(seconds);
    }

    if self.playing.as_ref().is_some_and(GameCameraAnimation::is_over) {
      self.playing = None;
    }

    let moved: MovementCamera = self.playing.as_ref().map_or(*camera, |playing| playing.apply(camera));

    self.head_bob.apply(&moved, frame, seconds)
  }

  /// Reads the moves of `frame`'s actor while it walks on the ground, starting the animation of a move it newly makes.
  fn read_moves(&mut self, frame: &GameFrame) {
    if frame.mode != MovementMode::Walk || frame.ground != Some(GroundState::OnGround) {
      return;
    }

    let made: Vec<GameMoveEffect> = GameMoveEffect::of_frame(frame);
    let started: Option<GameMoveEffect> = made.iter().copied().find(|effect| !self.made.contains(effect));

    if frame.control > 0.0
      && self.playing.is_none()
      && let Some(animation) = started.and_then(|effect| self.moves.get(&effect))
    {
      self.playing = Some(GameCameraAnimation::new(
        Arc::clone(animation),
        frame.control / Self::FULL_MOVE_CONTROL,
      ));
    }

    self.made = made;
  }
}
