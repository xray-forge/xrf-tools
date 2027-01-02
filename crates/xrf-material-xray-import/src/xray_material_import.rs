use xrf_material::{
  Material, MaterialBlend, MaterialDetail, MaterialFade, MaterialNormalMap, MaterialParallax, MaterialReflection,
  NormalMapPacking, ParticleMaterial, StandardMaterial, TerrainMaterial, TerrainMaterialLayer, WaterLayers,
  WaterMaterial, WaterShading,
};

use crate::descriptor::{XrayBumpMode, XrayMaterialBump};
use crate::surface::{
  XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDraw, XraySurfaceEmission, XraySurfaceSampler,
  XraySurfaceTerrain,
};

/// Reads the surfaces that [`crate::XraySurfaceResolver`] describes into materials.
///
/// The names of X-Ray's classes, shaders and textures are read here, so that nothing that draws a material knows them.
pub struct XrayMaterialImport;

impl XrayMaterialImport {
  /// Class tag of environment-mapped models, `B_MODEL_EbB`.
  const REFLECTING_CLASS: &'static str = "MODELEbB";

  /// Flat and alpha-tested classes of the level, the only ones the engines compile steep parallax for: `B_DEFAULT`,
  /// `B_DEFAULT_AREF`, `B_VERT` and `B_VERT_AREF` (`r2_blenders.cpp`).
  const STEEP_CLASSES: [&'static str; 4] = ["LM", "LM_AREF", "V", "V_AREF"];

  /// Opaque classes of the level, whose bumped surfaces get parallax occlusion where the engines leave them flat.
  const OCCLUSION_CLASSES: [&'static str; 2] = ["LM", "V"];

  /// Glass shaders of the engines, for the level's blended panes and the models' windows.
  ///
  /// The level's blended fences and wire use them too, so a pane must also match [`Self::GLASS_DIRECTORIES`] or
  /// [`Self::GLASS_WORD`].
  const GLASS_SHADERS: [&'static str; 5] = [
    "def_shaders\\def_trans",
    "def_shaders\\def_trans_v",
    "def_shaders\\def_refl_trans",
    "models\\window",
    "models\\xwindows",
  ];

  /// Texture directories of glass and windows, in lower case.
  const GLASS_DIRECTORIES: [&'static str; 2] = ["glas\\", "wind\\"];

  /// Word in the name of a pane's texture outside of them, in lower case.
  const GLASS_WORD: &'static str = "glass";

  /// Suffix of a terrain detail's height, as third-party packs name it.
  const HEIGHT_SUFFIX: &'static str = "_height";

  /// Sampler of the texture that a surface bends what is behind it by.
  const DISTORTION_SAMPLER: &'static str = "s_distort";

  /// Returns the material of a `surface` coloured by the texture `base`.
  ///
  /// That is the surface's own first texture, except on a model that brings a picture for it.
  pub fn read(surface: &XraySurfaceDescriptor, base: Option<&str>) -> Material {
    let base: Option<&str> = base.filter(|it| !it.is_empty());

    if let XraySurfaceDraw::Water { is_soft } = surface.draw {
      return Material::Water(Self::read_water(surface, base, is_soft));
    }

    let Some(blend) = surface.draw.to_blend() else {
      return Material::Invisible;
    };

    // Every class with a terrain is opaque, and its mask lies beside the base.
    match (&surface.terrain, base) {
      (Some(terrain), Some(base)) if blend == MaterialBlend::Opaque => {
        Material::from(Self::read_terrain(surface, terrain, base))
      }
      _ => Material::Standard(Self::read_standard(surface, blend, base)),
    }
  }

  /// Returns the material of the sprite that an effect's `surface` describes.
  pub fn read_particle(surface: &XraySurfaceDescriptor) -> ParticleMaterial {
    let blend: Option<MaterialBlend> = Self::read_forward_blend(surface.draw);

    ParticleMaterial {
      blend,
      base_color_texture: surface.textures.first().filter(|_| blend.is_some()).cloned(),
      distortion_texture: Self::find_distortion(surface).map(str::to_owned),
      is_clamped: surface.is_texture_clamped,
    }
  }

  /// Returns the blend of the `surface` of a thunderbolt's model or glow. One without a colour pass is added, as the
  /// engine adds its lightning.
  pub fn read_thunderbolt_blend(surface: &XraySurfaceDescriptor) -> MaterialBlend {
    Self::read_forward_blend(surface.draw).unwrap_or(MaterialBlend::Additive {
      cutoff: 0.0,
      is_weighted: false,
    })
  }

  /// Returns the alpha below which a texel of a grass model's `surface` is not drawn. The engine tests all its grass,
  /// by the reference of its deferred shader where the surface has none.
  pub fn read_grass_cutoff(surface: &XraySurfaceDescriptor) -> f32 {
    match surface.draw.to_blend() {
      Some(MaterialBlend::Masked { cutoff }) => cutoff,
      _ => XraySurfaceDraw::DEFERRED_CUTOFF,
    }
  }

  fn read_standard(surface: &XraySurfaceDescriptor, blend: MaterialBlend, base: Option<&str>) -> StandardMaterial {
    StandardMaterial {
      blend,
      base_color_texture: base.map(str::to_owned),
      detail: Self::read_detail(surface),
      normal_map: surface.bump.as_ref().and_then(XrayMaterialBump::to_normal_map),
      parallax: Self::read_parallax(surface),
      reflection: Self::read_reflection(surface),
      distortion_texture: Self::find_distortion(surface)
        .filter(|_| surface.is_distorting)
        .map(str::to_owned),
      lighting_model: surface.material,
      emission: surface.emission.map_or(0.0, XraySurfaceEmission::get_light),
      fade: surface.fade.map(|fade| MaterialFade {
        is_facing: fade.is_facing,
        is_alpha_only: fade.is_alpha_only,
      }),
      is_decal: matches!(
        surface.declaration,
        XraySurfaceDeclaration::Scripted { is_wallmark: true, .. }
      ),
      // The engine draws it in `mapSorted`.
      is_sorted: matches!(
        surface.declaration,
        XraySurfaceDeclaration::Described {
          is_strict_sorting: true,
          ..
        }
      ),
      is_glass: Self::is_glass(surface, base),
      is_shadowless: surface.is_shadowless,
      is_still: surface.is_object_lod,
    }
  }

  fn read_terrain(surface: &XraySurfaceDescriptor, terrain: &XraySurfaceTerrain, base: &str) -> TerrainMaterial {
    TerrainMaterial {
      base_color_texture: base.to_owned(),
      mask_texture: terrain.mask.clone(),
      layers: terrain.layers.each_ref().map(|layer| TerrainMaterialLayer {
        detail_texture: layer.reference.clone(),
        normal_map: MaterialNormalMap {
          texture: layer.bump.clone(),
          packing: NormalMapPacking::GlossZyx,
          correction_texture: None,
        },
        height_texture: format!("{}{}", layer.reference, Self::HEIGHT_SUFFIX),
      }),
      // The engines tile the four details as the single one, which they draw only at low quality.
      layer_scale: Self::read_detail(surface).map_or(1.0, |detail| detail.scale),
      lighting_model: surface.material,
    }
  }

  fn read_water(surface: &XraySurfaceDescriptor, base: Option<&str>, is_soft: bool) -> WaterMaterial {
    let find = |name: &str| surface.find_sampler(XraySurfaceSampler::BASE_ELEMENT, name);

    WaterMaterial {
      base_color_texture: find("s_base").or(base).map(str::to_owned),
      normal_map_texture: find("s_nmap").map(str::to_owned),
      foam_texture: find("s_leaves").map(str::to_owned),
      distortion_texture: Self::find_distortion(surface).map(str::to_owned),
      is_soft,
      shading: match &surface.declaration {
        XraySurfaceDeclaration::Scripted { program, .. } => {
          Self::find_water_layers(program).map_or(WaterShading::Fresnel, WaterShading::Layered)
        }
        _ => WaterShading::Fresnel,
      },
    }
  }

  /// Returns the blend of a sprite or a bolt. The engine tests the alpha of those laid over the scene against zero,
  /// whatever reference their shader names.
  fn read_forward_blend(draw: XraySurfaceDraw) -> Option<MaterialBlend> {
    draw.to_blend().map(|blend| match blend {
      MaterialBlend::Alpha { .. } => MaterialBlend::Alpha { cutoff: 0.0 },
      MaterialBlend::Additive { is_weighted, .. } => MaterialBlend::Additive {
        cutoff: 0.0,
        is_weighted,
      },
      MaterialBlend::Opaque | MaterialBlend::Masked { .. } | MaterialBlend::Multiply { .. } => blend,
    })
  }

  fn find_distortion(surface: &XraySurfaceDescriptor) -> Option<&str> {
    surface.find_sampler(XraySurfaceSampler::DISTORTION_ELEMENT, Self::DISTORTION_SAMPLER)
  }

  /// Returns what a water program of the extended engine draws, by the switches it defines (`shaders/r2/water_*.ps` in
  /// its gamedata), or `None` for any other program, which is the vanilla engine's.
  fn find_water_layers(program: &str) -> Option<WaterLayers> {
    let plain: WaterLayers = WaterLayers::default();
    let shining: WaterLayers = WaterLayers {
      is_reflecting: true,
      is_specular: true,
      ..plain
    };

    match program {
      "water_regular" => Some(shining),
      "water_ryaska" => Some(WaterLayers {
        is_transparent: true,
        ..shining
      }),
      "water_studen" => Some(WaterLayers {
        is_foamed: true,
        ..shining
      }),
      "water_underground" => Some(plain),
      _ => None,
    }
  }

  /// Returns the surface's detail, or `None` for one that names no texture or whose scale is no number.
  fn read_detail(surface: &XraySurfaceDescriptor) -> Option<MaterialDetail> {
    surface
      .detail
      .as_ref()
      .filter(|detail| !detail.reference.is_empty() && detail.scale.is_finite())
      .map(|detail| MaterialDetail {
        texture: detail.reference.clone(),
        scale: detail.scale,
        normal_map: detail.bump.as_ref().and_then(XrayMaterialBump::to_normal_map),
      })
  }

  /// Returns how the height of a surface's bump is marched: steeply where the engines do it, which takes one of their
  /// classes and a texture that asks for it (`bUseSteepParallax`).
  fn read_parallax(surface: &XraySurfaceDescriptor) -> Option<MaterialParallax> {
    let bump: &XrayMaterialBump = surface.bump.as_ref()?;
    let class: &str = Self::get_class(surface)?;

    if bump.mode == XrayBumpMode::Parallax && Self::STEEP_CLASSES.contains(&class) {
      Some(MaterialParallax::Steep)
    } else if Self::OCCLUSION_CLASSES.contains(&class) {
      Some(MaterialParallax::Occlusion)
    } else {
      None
    }
  }

  /// Returns the cube that an environment-mapped class names, or the sky for one that names none.
  fn read_reflection(surface: &XraySurfaceDescriptor) -> Option<MaterialReflection> {
    (Self::get_class(surface)? == Self::REFLECTING_CLASS).then(|| {
      surface.environment.as_ref().map_or(MaterialReflection::Sky, |cube| {
        MaterialReflection::CubeMap(cube.clone())
      })
    })
  }

  /// Returns whether a surface is a pane: it has one of the engines' glass shaders and a glass texture. That is its own
  /// texture, since the picture a model brings for the `base` may have any name.
  fn is_glass(surface: &XraySurfaceDescriptor, base: Option<&str>) -> bool {
    let is_glass_shader: bool = surface.shader.as_deref().is_some_and(|shader| {
      Self::GLASS_SHADERS
        .iter()
        .any(|glass| shader.eq_ignore_ascii_case(glass))
    });
    let texture: Option<&str> = surface.textures.first().map(String::as_str).or(base);

    is_glass_shader
      && texture.is_some_and(|texture| {
        let texture: String = texture.to_ascii_lowercase();

        texture.contains(Self::GLASS_WORD) || Self::GLASS_DIRECTORIES.iter().any(|glass| texture.starts_with(glass))
      })
  }

  /// Returns the class tag of a surface drawn by a blender, or `None` for any other.
  fn get_class(surface: &XraySurfaceDescriptor) -> Option<&str> {
    match &surface.declaration {
      XraySurfaceDeclaration::Described { class, .. } => Some(class),
      _ => None,
    }
  }
}
