/// Shape a weather texture is sampled as.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum WeatherTextureKind {
  /// Sky or its irradiance: six faces sampled by direction.
  Cube,
  /// Single picture, such as clouds, a rain streak or water running down a wall.
  Flat,
  /// Slices of a volume as layers that a shader blends between, used for ripples on wet ground.
  Volume,
}
