/// Layer texture id assigned by the host; producer ids (egui's) map onto it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderLayerTextureId(pub u64);
