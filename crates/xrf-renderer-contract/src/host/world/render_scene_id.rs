/// Id of a scene in the renderer, never used again once the scene is gone.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RenderSceneId(pub u32);
