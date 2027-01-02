use xrf_material::{MaterialBlend, NormalMapPacking};

use crate::scene::texture::diffuse_alpha::DiffuseAlpha;
use crate::scene::texture::texture_mip_policy::TextureMipPolicy;

/// Use of a texture, which decides its placeholder while it loads or when it is missing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TextureRole {
  /// Diffuse, replaced by a visible checker when missing.
  Base,
  /// Diffuse of a terrain, one over the whole level, with its light in the alpha.
  TerrainBase,
  /// Diffuse of a cut-out surface, with its colour rebuilt from its largest level (`DecodedTexture::rebuild_diffuse`).
  CutOutBase,
  /// Diffuse blended over the scene by its alpha, with its colour rebuilt and its alpha as shipped.
  BlendedBase,
  /// Detail texture, neutral at mid grey since it is applied doubled.
  Detail,
  /// Normal map of X and Y (`NormalMapPacking::Xy`), neutral along the surface normal.
  NormalMap,
  /// Normal map packed with its gloss (`NormalMapPacking::GlossZyx`), neutral along the surface normal.
  GlossNormalMap,
  /// Correction of a normal map with its height in alpha, neutral at mid grey without height.
  NormalCorrection,
  /// Lightmap, neutral at white: open sky and full sun.
  SkyVisibility,
  /// Atlas of the impostors' pictures.
  Impostor,
  /// Normal map of the impostors' atlas with their sky light in alpha, neutral facing the eye under open sky.
  ImpostorNormal,
  /// Projector of a spot light, neutral at white, which passes all light.
  Projector,
  /// Terrain mask, neutral at white, which weights the four details equally.
  TerrainMask,
  /// Height of a terrain's layer, neutral at a half: the red channel of its own file, or derived from the layer's
  /// normal map (`TextureRequest::normal_map`).
  TerrainHeight,
  /// Water normal map, neutral straight out of the surface; the normal is the sum of two reads minus one.
  WaterNormal,
  /// Distortion map, neutral at mid grey, checked on load for blue, which blurs the frame
  /// (`TextureCache::is_blue_free`).
  Distortion,
}

impl TextureRole {
  /// Every role in declaration order, so `role as usize` can index per-role data.
  pub(crate) const ALL: [Self; 16] = [
    Self::Base,
    Self::TerrainBase,
    Self::CutOutBase,
    Self::BlendedBase,
    Self::Detail,
    Self::NormalMap,
    Self::GlossNormalMap,
    Self::NormalCorrection,
    Self::SkyVisibility,
    Self::Impostor,
    Self::ImpostorNormal,
    Self::Projector,
    Self::TerrainMask,
    Self::TerrainHeight,
    Self::WaterNormal,
    Self::Distortion,
  ];

  /// Returns the role of a diffuse on a surface with this `blend`: rebuilt when its alpha cuts or blends it, so the
  /// black under clear texels never reaches a filtered edge, else as shipped.
  pub(crate) const fn get_diffuse(blend: MaterialBlend) -> Self {
    match blend {
      MaterialBlend::Masked { .. } => Self::CutOutBase,
      MaterialBlend::Alpha { .. } | MaterialBlend::Additive { is_weighted: true, .. } => Self::BlendedBase,
      MaterialBlend::Opaque | MaterialBlend::Additive { .. } | MaterialBlend::Multiply { .. } => Self::Base,
    }
  }

  /// Returns the role of a normal map with this `packing`.
  pub(crate) const fn get_normal_map(packing: NormalMapPacking) -> Self {
    match packing {
      NormalMapPacking::Xy => Self::NormalMap,
      NormalMapPacking::GlossZyx => Self::GlossNormalMap,
    }
  }

  /// Returns the alpha use a diffuse of this role is rebuilt for, or `None` for a texture read as shipped.
  pub(crate) const fn get_rebuilt_alpha(self) -> Option<DiffuseAlpha> {
    match self {
      Self::CutOutBase => Some(DiffuseAlpha::CutOut),
      Self::BlendedBase => Some(DiffuseAlpha::Blended),
      _ => None,
    }
  }

  /// Returns whether the role is a diffuse, as shipped or rebuilt, so a checker replaces the texture when missing.
  pub(crate) const fn is_diffuse(self) -> bool {
    matches!(
      self,
      Self::Base | Self::TerrainBase | Self::CutOutBase | Self::BlendedBase | Self::Impostor
    )
  }

  /// Returns the mip policy of a request for a texture of this role, from geometry whose texture density is known when
  /// it `is_streamed`.
  pub(crate) const fn get_mip_policy(self, is_streamed: bool) -> TextureMipPolicy {
    match self {
      Self::TerrainBase
      | Self::SkyVisibility
      | Self::Impostor
      | Self::ImpostorNormal
      | Self::Projector
      | Self::TerrainMask => TextureMipPolicy::Unlimited,
      Self::WaterNormal | Self::Distortion => TextureMipPolicy::Limited,
      _ if is_streamed => TextureMipPolicy::Streamed,
      _ => TextureMipPolicy::Limited,
    }
  }

  /// Returns the colour drawn while its texture loads.
  pub(crate) const fn get_neutral(self) -> [u8; 4] {
    match self {
      Self::Base
      | Self::TerrainBase
      | Self::CutOutBase
      | Self::BlendedBase
      | Self::SkyVisibility
      | Self::Impostor
      | Self::Projector
      | Self::TerrainMask => [255, 255, 255, 255],
      Self::Detail | Self::TerrainHeight | Self::Distortion => [128, 128, 128, 128],
      Self::GlossNormalMap => [23, 255, 128, 128],
      Self::NormalCorrection => [128, 128, 128, 0],
      Self::ImpostorNormal => [128, 128, 0, 255],
      Self::NormalMap | Self::WaterNormal => [128, 128, 255, 255],
    }
  }
}
