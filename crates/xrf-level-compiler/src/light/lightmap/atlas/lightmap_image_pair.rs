/// Two textures of a lightmap page, texels row by row (`lm_layer::Pack`, `Pack_hemi`).
///
/// `lmap#N_1` holds the static light with the sun in alpha, `lmap#N_2` the sun in every colour with the hemisphere in
/// alpha.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LightmapImagePair {
  pub(crate) first: Vec<[u8; 4]>,
  pub(crate) second: Vec<[u8; 4]>,
}
