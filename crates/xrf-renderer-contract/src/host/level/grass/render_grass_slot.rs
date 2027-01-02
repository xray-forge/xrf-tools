use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use xrf_math::glam::UVec2;
use xrf_renderer_core::ShaderStruct;

use crate::host::level::grass::render_grass_layer::RenderGrassLayer;
use crate::host::level::grass::render_grass_light::RenderGrassLight;

/// Planted slot of a level's grass: a square of ground with up to [`Self::LAYERS`] models growing on it.
///
/// The shaders read it as it is stored here.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable, ShaderStruct)]
#[shader(name = "GrassSlot")]
pub struct RenderGrassSlot {
  /// Lowest height a tuft stands at, in metres.
  pub base: f32,
  /// How far above the base the highest tuft may stand, in metres.
  pub height: f32,
  /// Model of each layer, a byte each from the lowest, or [`Self::NO_MODEL`].
  pub models: u32,
  /// Four bits each from the lowest: sun, sky visibility, red, green and blue.
  pub light: u32,
  /// Densities of the four layers, two layers a word and sixteen bits a layer, with four bits a corner.
  pub densities: UVec2,
  /// Run of the slot in [`crate::RenderSceneGrass::slot_triangles`]: its first entry and length.
  pub first_triangle: u32,
  pub triangle_count: u32,
}

impl RenderGrassSlot {
  /// Models that may share a slot.
  pub const LAYERS: usize = 4;

  /// Model of a layer that plants nothing.
  pub const NO_MODEL: u8 = u8::MAX;

  /// Largest density and light value.
  pub const FULL: u8 = 15;

  /// Creates a slot from `base` to `height` above it, whose tufts stand on the `triangles` of the level's list.
  ///
  /// Densities and light values above [`Self::FULL`] are taken as full.
  pub fn new(
    base: f32,
    height: f32,
    layers: [Option<RenderGrassLayer>; Self::LAYERS],
    light: RenderGrassLight,
    triangles: Range<u32>,
  ) -> Self {
    let densities: [u32; Self::LAYERS] =
      layers.map(|layer| layer.map_or(0, |layer| Self::pack_values(&layer.densities)));

    Self {
      base,
      height,
      models: u32::from_le_bytes(layers.map(|layer| layer.map_or(Self::NO_MODEL, |layer| layer.model))),
      light: Self::pack_values(&[light.sun, light.sky_visibility, light.red, light.green, light.blue]),
      densities: UVec2::new(densities[0] | (densities[1] << 16), densities[2] | (densities[3] << 16)),
      first_triangle: triangles.start,
      triangle_count: triangles.end.saturating_sub(triangles.start),
    }
  }

  /// Packs up to eight values into four bits each, from the lowest.
  fn pack_values(values: &[u8]) -> u32 {
    values
      .iter()
      .rev()
      .fold(0, |packed, value| (packed << 4) | u32::from((*value).min(Self::FULL)))
  }
}
