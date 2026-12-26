use xrf_math::glam::Vec3;
use xrf_renderer_core::ShaderStruct;

use crate::scene::static_scene::surface::build::static_terrain_slots::StaticTerrainSlots;

/// Shader table entry as the static draws read it: its values, flags and texture slots.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Surface")]
pub(crate) struct StaticSurface {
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
  /// Texture drawn into the distortion target, `s_distort`, read only with [`StaticSurface::IS_DISTORTING`].
  pub distortion: u32,
  /// Light of a self-lit surface, `XraySurfaceEmission::get_light`; zero for any other.
  pub emission: f32,
  pub _pad: [u32; 2],
}

impl StaticSurface {
  pub(crate) const HAS_BASE: u32 = 1;
  pub(crate) const HAS_DETAIL: u32 = 1 << 1;
  pub(crate) const HAS_BUMP: u32 = 1 << 2;
  pub(crate) const HAS_DETAIL_BUMP: u32 = 1 << 3;
  /// Has a lightmap, with the hemisphere in alpha and the sun in green, at the lightmap coordinate.
  pub(crate) const HAS_HEMI: u32 = 1 << 4;
  pub(crate) const IS_CUT_OUT: u32 = 1 << 5;
  /// Water blended by the depth behind it, as in `water_soft` and every extended engine program.
  pub(crate) const IS_SOFT_WATER: u32 = 1 << 6;
  /// Water drawn by one of the extended engine's programs; the next four flags are its switches.
  pub(crate) const IS_EXTENDED_WATER: u32 = 1 << 7;
  pub(crate) const IS_REFLECTING: u32 = 1 << 8;
  pub(crate) const IS_SPECULAR: u32 = 1 << 9;
  pub(crate) const IS_TRANSPARENT: u32 = 1 << 10;
  pub(crate) const IS_FOAMED: u32 = 1 << 11;
  /// Has a water normal map, foam or distortion, in the slots that hold the detail and bump pair of a bumped surface.
  pub(crate) const HAS_WATER_NORMAL: u32 = 1 << 12;
  pub(crate) const HAS_FOAM: u32 = 1 << 13;
  pub(crate) const HAS_DISTORTION: u32 = 1 << 14;
  /// Blend of a translucent surface: by its alpha when none is set, added (by its alpha when weighted), or multiplied
  /// (doubled when doubled).
  pub(crate) const IS_ADDED: u32 = 1 << 15;
  pub(crate) const IS_WEIGHTED: u32 = 1 << 16;
  pub(crate) const IS_MULTIPLIED: u32 = 1 << 17;
  pub(crate) const IS_DOUBLED: u32 = 1 << 18;
  /// Surface of a spawned model; a blended one is lit forward as in `model_def_lq`.
  pub(crate) const IS_MODEL: u32 = 1 << 19;
  /// Environment-mapped class, whose blended models draw as in `model_env_lq` instead.
  pub(crate) const IS_ENVIRONMENT_MAPPED: u32 = 1 << 20;
  /// Object the level stores as a tree but `tree_s` draws without wind.
  pub(crate) const IS_STILL: u32 = 1 << 21;
  /// Terrain, which blends four details and their bumps over its base by a mask and is lit by its base's alpha.
  pub(crate) const IS_TERRAIN: u32 = 1 << 22;
  /// Faded surface drawn as in `particle_alphaonly`: grey, with `fade · texel.a` in every channel.
  pub(crate) const IS_FADED_ALPHA: u32 = 1 << 23;
  /// Casts no shadow, since its script declares no shadow element.
  pub(crate) const IS_SHADOWLESS: u32 = 1 << 24;
  /// Level surface with the engines' steep parallax (`canUseSteepParallax`): a flat or alpha-tested class, a base whose
  /// descriptor asks for parallax, and a bump pair with the height in the second's alpha.
  pub(crate) const IS_STEEP: u32 = 1 << 25;
  /// Blended level surface with its own lightmap, baked light in colour and the sun's share in alpha, lit forward as in
  /// `lmapE` and bound in the detail slot. One without it is lit by its vertices, as in `vert`.
  pub(crate) const HAS_LIGHTMAP: u32 = 1 << 26;
  /// Translucent surface whose special pass also draws into the distortion target (`models\xwindows`,
  /// `models\xdistort*`).
  pub(crate) const IS_DISTORTING: u32 = 1 << 27;
  /// Glass: a blended surface of one of the engines' glass shaders, drawn by the refractive glass pass.
  pub(crate) const IS_GLASS: u32 = 1 << 28;
  /// Level surface the engines leave flat but parallax occlusion marches: an opaque flat class, not steep or terrain,
  /// with a height in the second bump's alpha.
  pub(crate) const IS_RELIEF_BUMPED: u32 = 1 << 29;
  /// Translucent surface drawn unlit as in `model_distort`: its texel times the vertex's fade, in colour and alpha. The
  /// fade is brightest at the rim, `1 - |dot(view, normal)|`.
  pub(crate) const IS_FADED: u32 = 1 << 30;
  /// Faded surface that is brightest facing the eye, `|dot(view, normal)|`, as in `model_distort_inv`.
  pub(crate) const IS_FADED_FACING: u32 = 1 << 31;

  pub(crate) const BASE: usize = 0;
  pub(crate) const DETAIL: usize = 1;
  pub(crate) const BUMP: usize = 2;
  pub(crate) const BUMP_COMPANION: usize = 3;
  pub(crate) const DETAIL_BUMP: usize = 4;
  pub(crate) const DETAIL_BUMP_COMPANION: usize = 5;
  pub(crate) const HEMI: usize = 6;
  /// Cube of an environment-mapped model, an index into the environment slots instead of the texture slots.
  pub(crate) const ENVIRONMENT: usize = 7;
  /// Lightmap of a blended level surface, in its detail slot.
  pub(crate) const LIGHTMAP: usize = 1;
  pub(crate) const WATER_NORMAL: usize = 1;
  pub(crate) const FOAM: usize = 2;
  pub(crate) const DISTORTION: usize = 3;
}
