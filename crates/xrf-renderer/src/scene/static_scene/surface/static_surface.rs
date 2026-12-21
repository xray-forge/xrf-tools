use xrf_math::glam::Vec3;
use xrf_renderer_core::ShaderStruct;

use crate::scene::static_scene::surface::build::static_terrain_slots::StaticTerrainSlots;

/// One shader table entry as the static draws read it: its values, what it binds, and the slot of each texture.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Surface")]
pub(crate) struct StaticSurface {
  /// Times every texture repeats across the base coordinate.
  pub tiling: f32,
  /// Times the detail texture repeats per base repeat.
  pub detail_scale: f32,
  /// The alpha a cut-out texel must exceed, in `[0, 1]`.
  pub alpha_reference: f32,
  /// The lighting model's slice of the material table, as `material_slice` gives it.
  pub slice: f32,
  /// Its flat colour, drawn where textures are off.
  pub color: Vec3,
  pub flags: u32,
  /// Texture slots, in [`StaticSurface::BASE`] order.
  pub textures: [u32; 8],
  /// A terrain's details, bumps and mask, read where it is [`StaticSurface::IS_TERRAIN`].
  pub terrain: StaticTerrainSlots,
  /// The texture a distorting surface's special pass draws into the distortion target, `s_distort`, read where it is
  /// [`StaticSurface::IS_DISTORTING`].
  pub distortion: u32,
  /// The light a self-lit surface fills where it stands, `XraySurfaceEmission::get_light`; nought for one lit as any
  /// other.
  pub emission: f32,
  pub _pad: [u32; 2],
}

impl StaticSurface {
  pub(crate) const HAS_BASE: u32 = 1;
  pub(crate) const HAS_DETAIL: u32 = 1 << 1;
  pub(crate) const HAS_BUMP: u32 = 1 << 2;
  pub(crate) const HAS_DETAIL_BUMP: u32 = 1 << 3;
  /// A lightmap: hemisphere in alpha and sun in green, at the lightmap coordinate.
  pub(crate) const HAS_HEMI: u32 = 1 << 4;
  pub(crate) const IS_CUT_OUT: u32 = 1 << 5;
  /// Water's: one blending over the depth behind it, as `water_soft` and every extended engine program does.
  pub(crate) const IS_SOFT_WATER: u32 = 1 << 6;
  /// Water drawn by one of the extended engine's programs, and the switches it defines.
  pub(crate) const IS_EXTENDED_WATER: u32 = 1 << 7;
  pub(crate) const IS_REFLECTING: u32 = 1 << 8;
  pub(crate) const IS_SPECULAR: u32 = 1 << 9;
  pub(crate) const IS_TRANSPARENT: u32 = 1 << 10;
  pub(crate) const IS_FOAMED: u32 = 1 << 11;
  /// Water's normal map, foam and distortion, in the slots a bumped surface binds its detail and bump pair.
  pub(crate) const HAS_WATER_NORMAL: u32 = 1 << 12;
  pub(crate) const HAS_FOAM: u32 = 1 << 13;
  pub(crate) const HAS_DISTORTION: u32 = 1 << 14;
  /// A translucent surface's blend: over what is behind it by its alpha where none is set, added to it (by its alpha
  /// where weighted), or multiplied into it (twice over where doubled).
  pub(crate) const IS_ADDED: u32 = 1 << 15;
  pub(crate) const IS_WEIGHTED: u32 = 1 << 16;
  pub(crate) const IS_MULTIPLIED: u32 = 1 << 17;
  pub(crate) const IS_DOUBLED: u32 = 1 << 18;
  /// A spawned model's: a blended one is drawn forward as `model_def_lq` lights it.
  pub(crate) const IS_MODEL: u32 = 1 << 19;
  /// An environment-mapped class's, whose blended model is drawn as `model_env_lq` instead.
  pub(crate) const IS_ENVIRONMENT_MAPPED: u32 = 1 << 20;
  /// An object the level stores as a tree, which `tree_s` draws without the wind.
  pub(crate) const IS_STILL: u32 = 1 << 21;
  /// A terrain's, which lays four details and their bumps over its base by its mask, and is lit by its base's alpha.
  pub(crate) const IS_TERRAIN: u32 = 1 << 22;
  /// A faded surface drawn as `particle_alphaonly` draws it: grey by its faded alpha, `fade · texel.a` in every
  /// channel, whatever its texel's colour.
  pub(crate) const IS_FADED_ALPHA: u32 = 1 << 23;
  /// A surface casting no shadow, whose script declares no shadow element.
  pub(crate) const IS_SHADOWLESS: u32 = 1 << 24;
  /// A level surface the engines' steep parallax reaches: its base's descriptor asks for parallax, its class is one of
  /// the level's flat or alpha-tested ones (`canUseSteepParallax`), and it binds its bump pair, whose second's alpha is
  /// the height.
  pub(crate) const IS_STEEP: u32 = 1 << 25;
  /// A blended level surface's own lightmap, its baked light in colour and the sun's share in alpha, which `lmapE`
  /// lights it by forward, bound in the detail slot a forward pass reads no detail from; a blended level surface
  /// without one is lit by its vertices, as `vert` lights it.
  pub(crate) const HAS_LIGHTMAP: u32 = 1 << 26;
  /// A translucent surface whose script's special pass distorts what is behind it (`models\xwindows`,
  /// `models\xdistort*`), drawn into the distortion target too.
  pub(crate) const IS_DISTORTING: u32 = 1 << 27;
  /// Glass: a blended surface of one of the engines' glass shaders, which the refractive glass draws.
  pub(crate) const IS_GLASS: u32 = 1 << 28;
  /// A level surface the engines leave flat whose bump pair carries a height in its second's alpha, which parallax
  /// occlusion marches: an opaque one of the level's flat classes, not steep, not terrain.
  pub(crate) const IS_RELIEF_BUMPED: u32 = 1 << 29;
  /// A translucent surface drawn unlit as `model_distort` and a particle program draw it: its texel times the vertex's
  /// fade in colour and alpha, which is the rim's, `1 - |dot(view, normal)|`, bright where it turns from the eye.
  pub(crate) const IS_FADED: u32 = 1 << 30;
  /// A faded surface whose fade faces the eye instead, `|dot(view, normal)|`, as `model_distort_inv` fades it.
  pub(crate) const IS_FADED_FACING: u32 = 1 << 31;

  pub(crate) const BASE: usize = 0;
  pub(crate) const DETAIL: usize = 1;
  pub(crate) const BUMP: usize = 2;
  pub(crate) const BUMP_COMPANION: usize = 3;
  pub(crate) const DETAIL_BUMP: usize = 4;
  pub(crate) const DETAIL_BUMP_COMPANION: usize = 5;
  pub(crate) const HEMI: usize = 6;
  /// An environment-mapped model's cube, in the environment slots rather than the textures'.
  pub(crate) const ENVIRONMENT: usize = 7;
  /// A blended level surface's lightmap, in its detail slot.
  pub(crate) const LIGHTMAP: usize = 1;
  pub(crate) const WATER_NORMAL: usize = 1;
  pub(crate) const FOAM: usize = 2;
  pub(crate) const DISTORTION: usize = 3;
}
