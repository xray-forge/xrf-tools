/// Id of a UI overlay texture, assigned by the host, which maps the interface library's own ids to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderUiOverlayTextureId(pub u64);
