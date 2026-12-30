use xrf_image::RgbaImage;
use xrf_math::Vector2d;
use xrf_math::glam::Vec3;

use crate::light::implicit::implicit_map::ImplicitMap;
use crate::light::lightmap::atlas::lightmap_image_pair::LightmapImagePair;
use crate::light::lightmap::atlas::lightmap_images::LightmapImages;
use crate::light::point::light_color::LightColor;
use crate::light::vertex::light_tree_color::LightTreeColor;

/// Neutral light of a level compiled without the light step: no static light, a middle hemisphere and full sun.
///
/// Renderers light and shadow such a level in real time. Every lightmapped visual samples the middle of one small
/// lightmap pair, and every implicitly lit texture gets neutral maps.
pub(crate) struct LightDraft;

impl LightDraft {
  /// Light of a static vertex.
  pub(crate) const VERTEX: LightColor = LightColor {
    rgb: Vec3::ZERO,
    hemi: Self::HEMISPHERE,
    sun: Self::SUN,
  };

  /// Light of a tree vertex.
  pub(crate) const TREE_VERTEX: LightColor = LightColor {
    rgb: Vec3::ZERO,
    hemi: Self::TREE_HEMISPHERE,
    sun: Self::TREE_SUN,
  };

  /// Sun term of vertex colours and lightmaps.
  pub(crate) const SUN: f32 = 1.0;

  /// Hemisphere term of vertex normals and lightmaps.
  pub(crate) const HEMISPHERE: f32 = 0.5;

  /// Page of the one lightmap pair, for visuals whose faces were not cut into charts.
  pub(crate) const LIGHTMAP_PAGE: u32 = 0;

  /// Side of the lightmap in texels; its colour is uniform.
  pub(crate) const LIGHTMAP_SIDE: u32 = 4;

  /// Coordinate every lightmapped vertex samples, the middle of the lightmap.
  pub(crate) const LIGHTMAP_COORDINATE: Vector2d = Vector2d::new(0.5, 0.5);

  /// Hemisphere term of a tree, the effective value of shipped trees.
  pub(crate) const TREE_HEMISPHERE: f32 = 0.67;

  /// Sun term of a tree, the effective value of shipped trees.
  pub(crate) const TREE_SUN: f32 = 0.38;

  /// Scale of a tree placement, `c_scale`, which ignores the vertices' own light.
  pub(crate) const TREE_SCALE: LightTreeColor = LightTreeColor {
    rgb: Vec3::ZERO,
    hemi: 0.0,
    sun: 0.0,
  };

  /// Bias of a tree placement, `c_bias`: no static light, and the tree's hemisphere and sun.
  pub(crate) const TREE_BIAS: LightTreeColor = LightTreeColor {
    rgb: Vec3::ZERO,
    hemi: Self::TREE_HEMISPHERE,
    sun: Self::TREE_SUN,
  };

  /// Returns the neutral lightmap pair: `_1` holds no static light with the sun in alpha, `_2` the sun in every colour
  /// with the hemisphere in alpha.
  pub(crate) fn get_lightmaps() -> LightmapImages {
    let sun: u8 = LightColor::get_byte(Self::SUN);
    let texels: usize = (Self::LIGHTMAP_SIDE * Self::LIGHTMAP_SIDE) as usize;

    LightmapImages {
      side: Self::LIGHTMAP_SIDE,
      pages: vec![LightmapImagePair {
        first: vec![[0, 0, 0, sun]; texels],
        second: vec![[sun, sun, sun, LightColor::get_byte(Self::HEMISPHERE)]; texels],
      }],
    }
  }

  /// Returns the neutral maps of the implicitly lit texture `name`, at the size of `image`.
  pub(crate) fn get_implicit_map(name: String, image: &RgbaImage) -> ImplicitMap {
    let (width, height) = image.dimensions();
    let hemisphere: u8 = LightColor::get_byte(Self::HEMISPHERE);
    let base: Vec<[u8; 4]> = image
      .pixels()
      .map(|pixel| [pixel.0[0], pixel.0[1], pixel.0[2], hemisphere])
      .collect();
    let lightmap: Vec<[u8; 4]> = vec![[0, 0, 0, LightColor::get_byte(Self::SUN)]; base.len()];

    ImplicitMap {
      name,
      width,
      height,
      base,
      lightmap,
    }
  }
}
