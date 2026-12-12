use crate::input::game_look_target::GameLookTarget;

/// A target ahead of the use key's eye with how far it lies off the view ray and from the eye, which rank it.
pub(crate) struct GameLookCandidate {
  pub(crate) target: GameLookTarget,
  pub(crate) off_ray: f32,
  pub(crate) distance: f32,
}
