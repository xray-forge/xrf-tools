/// Last upload of a weather texture: its size, one face's for a cube, and a global upload number, which tells a
/// reloaded file from the old one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WeatherTextureUpload {
  pub(crate) size: (u32, u32),
  pub(crate) number: u64,
}
