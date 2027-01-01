use crate::water::WaterLayers;

/// Way a water's colour is put together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WaterShading {
  /// A sky that grows stronger at a grazing angle, under the base, with foam.
  #[default]
  Fresnel,
  /// The layers it names, at the same strength from every angle.
  Layered(WaterLayers),
}
