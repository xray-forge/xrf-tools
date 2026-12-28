use serde::{Deserialize, Serialize};

/// Colour of four floats, the engine's `Fcolor`, stored red, green, blue, alpha.
///
/// It is not a packed `D3DCOLOR`, which is four bytes in another order.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Color {
  pub r: f32,
  pub g: f32,
  pub b: f32,
  pub a: f32,
}

impl Color {
  /// Size of four `f32`s.
  pub const SERIALIZED_SIZE: u64 = 16;

  pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
    Self { r, g, b, a }
  }
}
