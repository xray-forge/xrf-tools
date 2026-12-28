use std::sync::Arc;
use std::time::Instant;

use xray_anm::AnmFile;
use xrf_collections::BTreeMap;
use xrf_game_loop::LoopFrame;
use xrf_game_movement::{MovementCamera, MovementMode};
use xrf_game_state::GameFrame;
use xrf_physics::GroundState;

use crate::view::camera_effects::game_camera_animation::GameCameraAnimation;
use crate::view::camera_effects::game_camera_effects_config::GameCameraEffectsConfig;
use crate::view::camera_effects::game_head_bob::GameHeadBob;
use crate::view::camera_effects::game_move_effect::GameMoveEffect;

/// Camera effects over the walking actor's view: the head bob, and a move animation when a move starts on the ground.
///
/// They run at the frame rate and never in the loop. One move animation plays at a time (`eCEActorMoving`).
#[derive(Debug, Default)]
pub(crate) struct GameCameraEffects {
  head_bob: GameHeadBob,
  /// Move animations by the move that starts them.
  moves: BTreeMap<GameMoveEffect, Arc<AnmFile>>,
  /// Playing move animation.
  playing: Option<GameCameraAnimation>,
  /// Moves made on the ground at the last tick read, to detect a new one.
  made: Vec<GameMoveEffect>,
  /// Last tick read.
  tick: Option<u64>,
  /// Time of the last run.
  ran_at: Option<Instant>,
}

impl GameCameraEffects {
  /// Control acceleration in m/s² at which a move animation has its full strength (`max_scale`).
  const FULL_MOVE_CONTROL: f32 = 70.0;

  pub(crate) fn new(config: GameCameraEffectsConfig) -> Self {
    Self {
      head_bob: GameHeadBob::new(config.head_bob),
      moves: config.moves,
      ..Self::default()
    }
  }

  /// Returns the seconds since the last run, up to `now`, or 0 the first time and while `is_paused`.
  pub(crate) fn advance_to(&mut self, now: Instant, is_paused: bool) -> f32 {
    let seconds: f32 = self
      .ran_at
      .map_or(0.0, |ran_at| now.saturating_duration_since(ran_at).as_secs_f32());

    self.ran_at = Some(now);

    if is_paused { 0.0 } else { seconds }
  }

  /// Advances the effects by `seconds` and returns `camera` with them applied.
  ///
  /// A move that starts at the `latest` tick plays its animation unless one already plays. Its strength is the control
  /// acceleration over [`Self::FULL_MOVE_CONTROL`].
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

  /// Reads the moves of `frame`'s actor on the ground and starts the animation of a new one.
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
