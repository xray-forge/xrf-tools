use crate::material_blend::MaterialBlend;
use crate::material_normal_map::MaterialNormalMap;
use crate::standard::{MaterialDetail, MaterialFade, MaterialParallax, MaterialReflection};

/// Material of a common surface: a wall, a prop, foliage, a pane or a decal.
#[derive(Clone, Debug, PartialEq)]
pub struct StandardMaterial {
  pub blend: MaterialBlend,
  /// Colour and alpha; a surface without it is drawn in a flat colour.
  pub base_color_texture: Option<String>,
  pub detail: Option<MaterialDetail>,
  pub normal_map: Option<MaterialNormalMap>,
  /// March of the height that the normal map's correction holds; `None` leaves the surface flat.
  pub parallax: Option<MaterialParallax>,
  /// Reflection that shows where the alpha of a blended surface is low.
  pub reflection: Option<MaterialReflection>,
  /// Texture that a blended surface bends what is behind it by.
  pub distortion_texture: Option<String>,
  /// Lighting model: 0 is Oren-Nayar, 1 Blinn, 2 Phong and 3 metal, and a value between two of them mixes them.
  pub lighting_model: f32,
  /// Light the surface gives off, as a multiple of its colour, up to [`Self::MAX_EMISSION`]; zero for a surface
  /// that is only lit.
  pub emission: f32,
  /// Unlit drawing of a blended surface by its angle to the eye.
  pub fade: Option<MaterialFade>,
  /// Whether a blended surface is laid on the opaque ones before they are lit, as a wall mark is.
  pub is_decal: bool,
  /// Whether a blended surface is drawn back to front with the others of its kind.
  pub is_sorted: bool,
  /// Whether a surface blended by its alpha is a pane of glass, which refracts.
  pub is_glass: bool,
  /// Whether the surface casts no shadow.
  pub is_shadowless: bool,
  /// Whether the wind leaves the surface still on a mesh that it otherwise moves.
  pub is_still: bool,
}

impl StandardMaterial {
  /// Lighting model of a texture that names none.
  pub const DEFAULT_LIGHTING_MODEL: f32 = 1.0;

  /// Brightest [`Self::emission`] that is drawn.
  pub const MAX_EMISSION: f32 = 16.0;

  /// Opaque material without textures.
  pub const DEFAULT: Self = Self {
    blend: MaterialBlend::Opaque,
    base_color_texture: None,
    detail: None,
    normal_map: None,
    parallax: None,
    reflection: None,
    distortion_texture: None,
    lighting_model: Self::DEFAULT_LIGHTING_MODEL,
    emission: 0.0,
    fade: None,
    is_decal: false,
    is_sorted: false,
    is_glass: false,
    is_shadowless: false,
    is_still: false,
  };
}

impl Default for StandardMaterial {
  fn default() -> Self {
    Self::DEFAULT
  }
}
