/// Skin of a model: its first link in the skins' arena and its bone count.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticModelSkin {
  pub first_link: u32,
  pub bones: u32,
}
