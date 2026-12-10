/// UI overlay texture id assigned by the host; producer ids (egui's) map onto it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderUiOverlayTextureId(pub u64);
