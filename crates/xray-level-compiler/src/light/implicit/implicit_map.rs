/// Maps of an implicitly lit texture, texels row by row.
///
/// `base` is the texture with the hemisphere in alpha, stored as `<name>.dds`; `lightmap` holds static light and sun,
/// stored as `<name>_lm.dds`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImplicitMap {
  pub(crate) name: String,
  pub(crate) width: u32,
  pub(crate) height: u32,
  pub(crate) base: Vec<[u8; 4]>,
  pub(crate) lightmap: Vec<[u8; 4]>,
}
