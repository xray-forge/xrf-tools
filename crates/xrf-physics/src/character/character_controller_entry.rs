use oxijolt::ExtendedUpdateSettings;

/// Character controller data kept beside the engine character: its update settings and its base capsule radius.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CharacterControllerEntry {
  pub update: ExtendedUpdateSettings,
  pub radius: f32,
}
