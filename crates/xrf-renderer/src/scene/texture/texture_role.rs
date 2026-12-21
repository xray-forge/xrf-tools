use xrf_material::XraySurfaceDraw;

use crate::scene::texture::diffuse_alpha::DiffuseAlpha;

/// What a texture is sampled as, which decides what stands in for it while it loads or where it cannot be had.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TextureRole {
  /// A diffuse, stood in for by a checker where it cannot be had, so the gap is seen.
  Base,
  /// A cut-out diffuse with its colour rebuilt from its largest level (`DecodedTexture::rebuild_diffuse`), stood in
  /// for as a diffuse is.
  CutOutBase,
  /// A diffuse laid over the scene by its alpha, its colour rebuilt as a cut-out's is and its alpha as shipped.
  BlendedBase,
  /// A detail, neutral at mid grey since it is applied doubled.
  Detail,
  /// A bump's normal and gloss, neutral along the surface normal.
  Bump,
  /// A bump's error companion, neutral at mid grey.
  BumpCompanion,
  /// A lightmap, neutral at white: the open sky and full sun.
  Hemi,
  /// An impostor's `_nm` companion, neutral facing the eye under the open sky.
  ImpostorCompanion,
  /// A spot's projector, neutral at white: the light passing whole.
  Projector,
  /// A terrain's mask, neutral at white: its four details weighed alike.
  TerrainMask,
  /// A terrain detail's height, neutral at a half, the plane: the installation's own (`<detail>_height`, red), or
  /// derived from the detail's bump where it brings none.
  TerrainHeight,
  /// A water's normal map, neutral facing straight out of the surface: two reads of it summed less one give its normal.
  WaterNormal,
  /// A distortion map, neutral at mid grey; checked on load for blue, which blurs the frame
  /// (`TextureCache::is_blue_free`).
  Distortion,
}

impl TextureRole {
  /// Every role, in declaration order, so `role as usize` indexes what is kept a role.
  pub(crate) const ALL: [Self; 13] = [
    Self::Base,
    Self::CutOutBase,
    Self::BlendedBase,
    Self::Detail,
    Self::Bump,
    Self::BumpCompanion,
    Self::Hemi,
    Self::ImpostorCompanion,
    Self::Projector,
    Self::TerrainMask,
    Self::TerrainHeight,
    Self::WaterNormal,
    Self::Distortion,
  ];

  /// What a terrain detail's height is named by beside the detail, as the third-party pack names it, and its bump.
  pub(crate) const HEIGHT_SUFFIX: &'static str = "_height";
  pub(crate) const BUMP_SUFFIX: &'static str = "_bump";

  /// The bump a terrain detail's height is derived from, by the height's reference.
  pub(crate) fn get_heights_bump(reference: &str) -> String {
    format!(
      "{}{}",
      reference.strip_suffix(Self::HEIGHT_SUFFIX).unwrap_or(reference),
      Self::BUMP_SUFFIX
    )
  }

  /// The role the diffuse of a surface drawn so is read as: rebuilt where its alpha cuts or weighs its colour, so the
  /// black its file keeps under clear texels never reaches a filtered edge, and as shipped otherwise.
  pub(crate) const fn get_diffuse(draw: XraySurfaceDraw) -> Self {
    match draw {
      XraySurfaceDraw::AlphaTested { .. } => Self::CutOutBase,
      XraySurfaceDraw::Blended { .. } | XraySurfaceDraw::Added { is_weighted: true, .. } => Self::BlendedBase,
      _ => Self::Base,
    }
  }

  /// What the alpha of a diffuse rebuilt for this role does, none for a texture read as shipped.
  pub(crate) const fn get_rebuilt_alpha(self) -> Option<DiffuseAlpha> {
    match self {
      Self::CutOutBase => Some(DiffuseAlpha::CutOut),
      Self::BlendedBase => Some(DiffuseAlpha::Blended),
      _ => None,
    }
  }

  /// Whether it is a diffuse, as shipped or rebuilt, which a checker stands in for where it cannot be had.
  pub(crate) const fn is_diffuse(self) -> bool {
    matches!(self, Self::Base | Self::CutOutBase | Self::BlendedBase)
  }

  /// The colour it is drawn as while its texture loads.
  pub(crate) const fn get_neutral(self) -> [u8; 4] {
    match self {
      Self::Base | Self::CutOutBase | Self::BlendedBase | Self::Hemi | Self::Projector | Self::TerrainMask => {
        [255, 255, 255, 255]
      }
      Self::Detail | Self::TerrainHeight | Self::Distortion => [128, 128, 128, 128],
      Self::Bump => [23, 255, 128, 128],
      Self::BumpCompanion => [128, 128, 128, 0],
      Self::ImpostorCompanion => [128, 128, 0, 255],
      Self::WaterNormal => [128, 128, 255, 255],
    }
  }
}
