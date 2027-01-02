use xrf_math::glam::Vec3;
use xrf_renderer_core::ShaderStruct;

use crate::scene::static_scene::surface::build::static_terrain_slots::StaticTerrainSlots;

/// Material as the static draws read it: its values, flags and texture slots.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Surface")]
pub struct StaticSurface {
  /// Repeats of every texture across the base coordinate.
  pub tiling: f32,
  /// Repeats of the detail texture per base repeat.
  pub detail_scale: f32,
  /// Alpha a cut-out texel must exceed, in `[0, 1]`.
  pub alpha_reference: f32,
  /// Lighting model's slice of the material table, from `material_slice`.
  pub slice: f32,
  /// Flat colour, drawn when textures are off.
  pub color: Vec3,
  pub flags: u32,
  /// Texture slots, in [`StaticSurface::BASE`] order.
  pub textures: [u32; 8],
  /// Terrain textures, read only with [`StaticSurface::IS_TERRAIN`].
  pub terrain: StaticTerrainSlots,
  /// Texture drawn into the distortion target, read only with [`StaticSurface::IS_DISTORTING`].
  pub distortion: u32,
  /// Light of a self-lit surface, as a multiple of its colour; zero for any other.
  pub emission: f32,
  /// Normal maps packed with their gloss (`NormalMapPacking::GlossZyx`), one bit each from the lowest: the surface's
  /// own, then its detail's, or a terrain's four in their order.
  pub gloss_normal_maps: u32,
  pub _pad: u32,
}

impl StaticSurface {
  pub const HAS_BASE: u32 = 1;
  pub const HAS_DETAIL: u32 = 1 << 1;
  pub const HAS_NORMAL_MAP: u32 = 1 << 2;
  pub const HAS_DETAIL_NORMAL_MAP: u32 = 1 << 3;
  /// Has a lightmap, with the sky visibility in alpha and the sun in green, at the lightmap coordinate.
  pub const HAS_SKY_VISIBILITY: u32 = 1 << 4;
  pub const IS_CUT_OUT: u32 = 1 << 5;
  /// Water blended by the depth behind it.
  pub const IS_SOFT_WATER: u32 = 1 << 6;
  /// Water drawn by the layers it names (`WaterShading::Layered`), which the next four flags are.
  pub const IS_LAYERED_WATER: u32 = 1 << 7;
  pub const IS_REFLECTING: u32 = 1 << 8;
  pub const IS_SPECULAR: u32 = 1 << 9;
  pub const IS_TRANSPARENT: u32 = 1 << 10;
  pub const IS_FOAMED: u32 = 1 << 11;
  /// Has a water normal map, foam or distortion, in the slots that hold the detail, the normal map and its correction.
  pub const HAS_WATER_NORMAL: u32 = 1 << 12;
  pub const HAS_FOAM: u32 = 1 << 13;
  pub const HAS_DISTORTION: u32 = 1 << 14;
  /// Blend of a translucent surface: by its alpha when none is set, added (by its alpha when weighted), or multiplied
  /// (doubled when doubled).
  pub const IS_ADDED: u32 = 1 << 15;
  pub const IS_WEIGHTED: u32 = 1 << 16;
  pub const IS_MULTIPLIED: u32 = 1 << 17;
  pub const IS_DOUBLED: u32 = 1 << 18;
  /// Surface of a spawned model; a blended one is lit forward.
  pub const IS_MODEL: u32 = 1 << 19;
  /// Reflects its cube or the sky (`MaterialReflection`).
  pub const IS_ENVIRONMENT_MAPPED: u32 = 1 << 20;
  /// Ignores the wind, though its mesh is laid out as a tree's.
  pub const IS_STILL: u32 = 1 << 21;
  /// Terrain, which blends four details and their normal maps over its base by a mask and is lit by its base's alpha.
  pub const IS_TERRAIN: u32 = 1 << 22;
  /// Faded surface drawn grey, with `fade · texel.a` in every channel.
  pub const IS_FADED_ALPHA: u32 = 1 << 23;
  /// Casts no shadow.
  pub const IS_SHADOWLESS: u32 = 1 << 24;
  /// Has steep parallax (`MaterialParallax::Steep`), with the height in the alpha of its normal map's correction.
  pub const IS_STEEP: u32 = 1 << 25;
  /// Blended level surface with its own lightmap, baked light in colour and the sun's share in alpha, lit forward and
  /// bound in the slot of a detail texture. One without it is lit by its vertices.
  pub const HAS_LIGHTMAP: u32 = 1 << 26;
  /// Translucent surface that also draws into the distortion target.
  pub const IS_DISTORTING: u32 = 1 << 27;
  /// Glass: a pane laid by its alpha, drawn by the refractive glass pass.
  pub const IS_GLASS: u32 = 1 << 28;
  /// Has parallax occlusion (`MaterialParallax::Occlusion`), with the height in the alpha of its normal map's
  /// correction.
  pub const HAS_PARALLAX_OCCLUSION: u32 = 1 << 29;
  /// Translucent surface drawn unlit: its texel times the vertex's fade, in colour and alpha. The fade
  /// is brightest at the rim, `1 - |dot(view, normal)|`.
  pub const IS_FADED: u32 = 1 << 30;
  /// Faded surface that is brightest facing the eye, `|dot(view, normal)|`.
  pub const IS_FADED_FACING: u32 = 1 << 31;

  pub const BASE: usize = 0;
  pub const DETAIL: usize = 1;
  pub const NORMAL_MAP: usize = 2;
  pub const NORMAL_CORRECTION: usize = 3;
  pub const DETAIL_NORMAL_MAP: usize = 4;
  pub const DETAIL_NORMAL_CORRECTION: usize = 5;
  pub const SKY_VISIBILITY: usize = 6;
  /// Cube of an environment-mapped model, an index into the environment slots instead of the texture slots.
  pub const ENVIRONMENT: usize = 7;
  /// Lightmap of a blended level surface, in the slot of a detail texture.
  pub const LIGHTMAP: usize = 1;
  pub const WATER_NORMAL: usize = 1;
  pub const FOAM: usize = 2;
  pub const DISTORTION: usize = 3;
}
