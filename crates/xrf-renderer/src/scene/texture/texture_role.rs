use xrf_material::XraySurfaceDraw;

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
  /// Normal and gloss of a bump, neutral along the surface normal.
  Bump,
  /// Error companion of a bump, neutral at mid grey.
  BumpCompanion,
  /// Lightmap, neutral at white: open sky and full sun.
  Hemi,
  /// Atlas of the impostors' pictures.
  Impostor,
  /// `_nm` companion of an impostor, neutral facing the eye under open sky.
  ImpostorCompanion,
  /// Projector of a spot light, neutral at white, which passes all light.
  Projector,
  /// Terrain mask, neutral at white, which weights the four details equally.
  TerrainMask,
  /// Height of a terrain detail, neutral at a half: the installation's own file (`<detail>_height`, red channel), or
  /// derived from the detail's bump.
  TerrainHeight,
  /// Water normal map, neutral straight out of the surface; the normal is the sum of two reads minus one.
  WaterNormal,
  /// Distortion map, neutral at mid grey, checked on load for blue, which blurs the frame
  /// (`TextureCache::is_blue_free`).
  Distortion,
}

impl TextureRole {
  /// Every role in declaration order, so `role as usize` can index per-role data.
  pub(crate) const ALL: [Self; 15] = [
    Self::Base,
    Self::TerrainBase,
    Self::CutOutBase,
    Self::BlendedBase,
    Self::Detail,
    Self::Bump,
    Self::BumpCompanion,
    Self::Hemi,
    Self::Impostor,
    Self::ImpostorCompanion,
    Self::Projector,
    Self::TerrainMask,
    Self::TerrainHeight,
    Self::WaterNormal,
    Self::Distortion,
  ];

  /// Suffixes of a terrain detail's height, as third-party packs name it, and of its bump.
  pub(crate) const HEIGHT_SUFFIX: &'static str = "_height";
  pub(crate) const BUMP_SUFFIX: &'static str = "_bump";

  /// Returns the bump a terrain height is derived from, by the height's reference.
  pub(crate) fn get_heights_bump(reference: &str) -> String {
    format!(
      "{}{}",
      reference.strip_suffix(Self::HEIGHT_SUFFIX).unwrap_or(reference),
      Self::BUMP_SUFFIX
    )
  }

  /// Returns the role of a diffuse on a surface with `draw`: rebuilt when its alpha cuts or blends it, so the black
  /// under clear texels never reaches a filtered edge, else as shipped.
  pub(crate) const fn get_diffuse(draw: XraySurfaceDraw) -> Self {
    match draw {
      XraySurfaceDraw::AlphaTested { .. } => Self::CutOutBase,
      XraySurfaceDraw::Blended { .. } | XraySurfaceDraw::Added { is_weighted: true, .. } => Self::BlendedBase,
      _ => Self::Base,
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

  /// Returns the mip policy of a request for a texture of this role, from geometry whose texture density is known when it
  /// `is_streamed`.
  pub(crate) const fn get_mip_policy(self, is_streamed: bool) -> TextureMipPolicy {
    match self {
      Self::TerrainBase
      | Self::Hemi
      | Self::Impostor
      | Self::ImpostorCompanion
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
      | Self::Hemi
      | Self::Impostor
      | Self::Projector
      | Self::TerrainMask => [255, 255, 255, 255],
      Self::Detail | Self::TerrainHeight | Self::Distortion => [128, 128, 128, 128],
      Self::Bump => [23, 255, 128, 128],
      Self::BumpCompanion => [128, 128, 128, 0],
      Self::ImpostorCompanion => [128, 128, 0, 255],
      Self::WaterNormal => [128, 128, 255, 255],
    }
  }
}
