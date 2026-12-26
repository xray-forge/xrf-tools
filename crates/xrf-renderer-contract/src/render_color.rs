use serde::{Deserialize, Serialize};

/// Opaque sRGB colour with 8 bits a channel, as in CSS.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct RenderColor {
  pub r: u8,
  pub g: u8,
  pub b: u8,
}
