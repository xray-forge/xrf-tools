use oxijolt::ExtendedUpdateSettings;

/// Character controller data kept beside the engine character: its update settings, its base capsule radius and its
/// height as last shaped.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CharacterControllerEntry {
  pub update: ExtendedUpdateSettings,
  pub radius: f32,
  pub height: f32,
}
