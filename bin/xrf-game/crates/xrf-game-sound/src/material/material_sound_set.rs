use serde::Serialize;

/// Step and collide sounds of one material pair (`SGameMtlPair`), as paths relative to `sounds\` without extension.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct MaterialSoundSet {
  pub steps: Vec<String>,
  pub collides: Vec<String>,
}
