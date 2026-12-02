use oxijolt::ExtendedUpdateSettings;

/// Actor data kept beside the engine character: its update settings and its base capsule radius.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PhysicsActorEntry {
  pub update: ExtendedUpdateSettings,
  pub radius: f32,
}
