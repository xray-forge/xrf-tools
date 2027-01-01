/// Last upload of a weather texture: its size, one face's for a cube, and a global upload number, which tells a
/// reloaded file from the old one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeatherTextureUpload {
  pub size: (u32, u32),
  pub number: u64,
}
