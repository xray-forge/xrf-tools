/// Surroundings that a surface reflects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MaterialReflection {
  /// Sky of the scene.
  Sky,
  /// Cube texture of this name.
  CubeMap(String),
}
