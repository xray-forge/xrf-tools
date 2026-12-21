/// Where a skinned model's skin stands: its first link in the skins' arena and its skeleton's bones.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticModelSkin {
  pub first_link: u32,
  pub bones: u32,
}
