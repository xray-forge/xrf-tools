/// Key a surface row is shared by: a level's shader table entry, or a spawned model's shader and base texture.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) enum StaticSurfaceKey {
  Level(u16),
  Model {
    shader: Option<String>,
    texture: Option<String>,
  },
}
