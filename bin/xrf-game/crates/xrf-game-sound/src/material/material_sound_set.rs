use serde::Serialize;

/// Sounds one material pair makes (`SGameMtlPair`): its step sounds and its collide sounds, each relative to
/// `sounds\`, no extension.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct MaterialSoundSet {
  pub steps: Vec<String>,
  pub collides: Vec<String>,
}
