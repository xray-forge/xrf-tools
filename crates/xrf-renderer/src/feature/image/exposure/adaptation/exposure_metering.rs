/// Last metering read back from linear lighting's exposure: the exposed key (`ExposureState::key`), the exposed bright
/// end, and the land's log2 average at a scale of one, without the sky.
///
/// Before metering the key is a daylit exterior's, or zero under the engine's light, and the others are `None`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ExposureMetering {
  pub key: f32,
  pub bright: Option<f32>,
  pub land: Option<f32>,
}
