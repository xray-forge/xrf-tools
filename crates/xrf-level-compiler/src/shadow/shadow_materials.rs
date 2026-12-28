use xray_thm::{ThmFile, ThmTextureParamChunk};
use xrf_dds::DdsFile;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::FileSource;
use xrf_geometry::TraceHit;
use xrf_job::parallel::prelude::*;
use xrf_math::Vector2d;

use crate::input::compiler_shaders::CompilerShaders;
use crate::input::compiler_textures::CompilerTextures;
use crate::shadow::shadow_casting::ShadowCasting;
use crate::shadow::shadow_casting_counts::ShadowCastingCounts;
use crate::shadow::shadow_face::ShadowFace;
use crate::shadow::shadow_materials_request::ShadowMaterialsRequest;
use crate::shadow::shadow_texture::ShadowTexture;

/// Effect of each ray model face on a light ray, read as the SDK's lighters do (`xrLoad`,
/// `xrLC_Light/global_calculation_data.cpp`; `getLastRP_Scale`, `detail_slot_calculate.cpp`):
///
/// - a face passes the ray when its material's compiler shader casts no shadow;
/// - a face dims the ray when its texture's `.thm` gives an alpha channel, except for `lod\` textures and the merged
///   impostors' atlas, whose images the compilers never load;
/// - any other face blocks the ray.
///
/// Faces are indexed as in the ray model and its tracer.
#[derive(Clone, Debug)]
pub struct ShadowMaterials {
  /// Effect of each ray model face.
  faces: Vec<ShadowFace>,
  /// Texture and texture coordinates of each alpha face.
  alpha_faces: Vec<ShadowAlphaFace>,
  /// Textures of the alpha faces, each once.
  textures: Vec<ShadowTexture>,
}

#[derive(Clone, Copy, Debug)]
struct ShadowAlphaFace {
  /// Index among the loaded textures.
  texture: u32,
  coordinates: [Vector2d; 3],
}

/// Effect of one `build.prj` material on a light ray.
#[derive(Clone, Copy, Debug)]
enum ShadowMaterial {
  None,
  Opaque,
  /// Dims by the alpha of the `build.prj` texture at this index.
  AlphaTested(usize),
}

impl ShadowMaterials {
  /// Directory of textures whose images the compilers never load (`xrLC_Light/global_calculation_data.cpp`).
  const LOD_DIRECTORY: &'static str = "lod\\";

  /// Loads the shadow materials: every texture's `.thm`, and the image of each alpha texture a shadowing face uses.
  ///
  /// # Errors
  ///
  /// Returns an error where the SDK's compilers stop: a texture with no texture `.thm`, a compiler shader the library
  /// lacks, a face whose material is missing or has no compiler shader, or an alpha image that is missing or
  /// unreadable.
  pub fn load(request: &ShadowMaterialsRequest<'_>) -> XrfResult<Self> {
    let names: Vec<String> = request
      .project
      .textures
      .iter()
      .map(|texture| CompilerTextures::get_name(&texture.name.value))
      .collect();
    let are_dimming: Vec<bool> = Self::read_dimming(&names, request.textures)?;
    let materials: Vec<Option<ShadowMaterial>> = Self::classify_materials(request, &are_dimming)?;
    let mut faces: Vec<ShadowFace> = Vec::with_capacity(request.faces.len());
    let mut alpha_faces: Vec<ShadowAlphaFace> = Vec::new();
    // Index of each project texture among the loaded ones, and the loaded textures in order.
    let mut texture_slots: Vec<Option<u32>> = vec![None; names.len()];
    let mut loaded: Vec<usize> = Vec::new();

    for (index, face) in request.faces.iter().enumerate() {
      let material: ShadowMaterial = materials
        .get(usize::from(face.material))
        .copied()
        .flatten()
        .ok_or_else(|| {
          XrfError::invalid(format!(
            "Ray model face {index} names material {}, which build.prj does not hold or gives no compiler shader",
            face.material
          ))
        })?;

      faces.push(match material {
        ShadowMaterial::None => ShadowFace::None,
        ShadowMaterial::Opaque => ShadowFace::Opaque,
        ShadowMaterial::AlphaTested(texture) => {
          let slot: u32 = *texture_slots[texture].get_or_insert_with(|| {
            loaded.push(texture);

            (loaded.len() - 1) as u32
          });

          alpha_faces.push(ShadowAlphaFace {
            texture: slot,
            coordinates: face.texture_coordinates,
          });

          ShadowFace::AlphaTested((alpha_faces.len() - 1) as u32)
        }
      });
    }

    let textures: Vec<ShadowTexture> = loaded
      .par_iter()
      .map(|texture| Self::read_texture(&names[*texture], request.textures))
      .collect::<XrfResult<_>>()?;

    Ok(Self {
      faces,
      alpha_faces,
      textures,
    })
  }

  #[cfg(test)]
  pub(crate) fn new_opaque(face_count: usize) -> Self {
    Self {
      faces: vec![ShadowFace::Opaque; face_count],
      alpha_faces: Vec::new(),
      textures: Vec::new(),
    }
  }

  /// Returns the effect of a ray model face on a light ray.
  ///
  /// # Panics
  ///
  /// Panics when `face` is out of range of the ray model.
  pub fn get_class(&self, face: u32) -> ShadowCasting {
    match self.faces[face as usize] {
      ShadowFace::None => ShadowCasting::None,
      ShadowFace::Opaque => ShadowCasting::Opaque,
      ShadowFace::AlphaTested(_) => ShadowCasting::AlphaTested,
    }
  }

  /// Returns the opacity of a hit face: 0 when it passes the ray, 1 when it blocks it, and the texture's alpha for an
  /// alpha face.
  ///
  /// `RayRules::get_transmittance` turns the opacity into the share of light that passes.
  ///
  /// # Panics
  ///
  /// Panics when the hit's face is out of range of the ray model.
  pub fn get_opacity(&self, hit: &TraceHit) -> f32 {
    match self.faces[hit.face as usize] {
      ShadowFace::None => 0.0,
      ShadowFace::Opaque => 1.0,
      ShadowFace::AlphaTested(index) => self.textures[self.alpha_faces[index as usize].texture as usize]
        .get_opacity(self.get_alpha_coordinates(index, hit)),
    }
  }

  /// Returns an alpha face's texture coordinates at a hit, weighted by its barycentrics as the SDK weighs them.
  fn get_alpha_coordinates(&self, index: u32, hit: &TraceHit) -> Vector2d {
    let face: &ShadowAlphaFace = &self.alpha_faces[index as usize];
    let [first, second, third] = &face.coordinates;
    let weight: f32 = 1.0 - hit.u - hit.v;

    Vector2d {
      x: first.x * weight + second.x * hit.u + third.x * hit.v,
      y: first.y * weight + second.y * hit.u + third.y * hit.v,
    }
  }

  /// Returns the number of ray model faces of each class.
  pub fn count_casting(&self) -> ShadowCastingCounts {
    self
      .faces
      .iter()
      .fold(ShadowCastingCounts::default(), |mut counts, face| {
        match face {
          ShadowFace::None => counts.non_casting += 1,
          ShadowFace::Opaque => counts.opaque += 1,
          ShadowFace::AlphaTested(_) => counts.alpha_tested += 1,
        }

        counts
      })
  }

  /// Returns the alpha faces' textures, in the order faces first use them.
  pub fn get_textures(&self) -> &[ShadowTexture] {
    &self.textures
  }

  /// Returns the effect of each ray model face; an alpha face's index refers to [`Self::get_alpha_faces`].
  pub(crate) fn get_faces(&self) -> &[ShadowFace] {
    &self.faces
  }

  /// Returns each alpha face's texture index in [`Self::get_textures`] and its corners' texture coordinates.
  pub fn get_alpha_faces(&self) -> impl Iterator<Item = (u32, [Vector2d; 3])> {
    self.alpha_faces.iter().map(|face| (face.texture, face.coordinates))
  }

  /// Returns whether each texture dims light: its `.thm` gives an alpha channel, and it is neither a `lod\` texture nor
  /// the merged impostors' atlas, which has alpha but no image.
  fn read_dimming(names: &[String], textures: &dyn FileSource) -> XrfResult<Vec<bool>> {
    let mut missing: Vec<&str> = Vec::new();
    let mut are_dimming: Vec<bool> = Vec::with_capacity(names.len());

    for name in names {
      if name == CompilerTextures::UNLOADED {
        are_dimming.push(false);
        continue;
      }

      let parameters: Option<ThmTextureParamChunk> = CompilerTextures::read(textures, name, "thm")?
        .map(ThmFile::read_from_bytes)
        .transpose()?
        .and_then(|thumbnail| thumbnail.texture_param);
      let Some(parameters) = parameters else {
        missing.push(name);
        are_dimming.push(false);
        continue;
      };

      are_dimming.push(parameters.format.has_alpha_channel() && !name.starts_with(Self::LOD_DIRECTORY));
    }

    match missing.as_slice() {
      [] => Ok(are_dimming),
      [first, ..] => Err(XrfError::not_found(format!(
        "{} of the textures build.prj names have no .thm describing a texture in {}, such as {first}",
        missing.len(),
        textures.describe()
      ))),
    }
  }

  /// Returns the effect of each `build.prj` material on a light ray, or `None` for one with no compiler shader
  /// ([`CompilerShaders`]).
  fn classify_materials(
    request: &ShadowMaterialsRequest<'_>,
    are_dimming: &[bool],
  ) -> XrfResult<Vec<Option<ShadowMaterial>>> {
    let shaders: CompilerShaders = CompilerShaders::resolve(request.project, request.library)?;
    let mut materials: Vec<Option<ShadowMaterial>> = Vec::with_capacity(request.project.materials.len());

    for (index, material) in request.project.materials.iter().enumerate() {
      // Faces name materials in 16 bits, so no face reaches a material past them.
      let Some(shader) = u16::try_from(index).ok().and_then(|index| shaders.get(index)) else {
        materials.push(None);
        continue;
      };
      let texture: usize = usize::from(material.texture);
      let Some(is_dimming) = are_dimming.get(texture) else {
        return Err(XrfError::invalid(format!(
          "build.prj material {index} names texture {texture}, which it does not hold"
        )));
      };

      materials.push(Some(if !shader.casts_shadow() {
        ShadowMaterial::None
      } else if *is_dimming {
        ShadowMaterial::AlphaTested(texture)
      } else {
        ShadowMaterial::Opaque
      }));
    }

    Ok(materials)
  }

  /// Reads an alpha texture's image, its alpha decoded as the compilers' image library does.
  ///
  /// The image keeps its own size when its `.thm` gives another, as in `xrLC`; `xrDO_Light` and `xrAI` only warn and
  /// read wrong texels.
  fn read_texture(name: &str, textures: &dyn FileSource) -> XrfResult<ShadowTexture> {
    let bytes: Vec<u8> = CompilerTextures::read(textures, name, "dds")?.ok_or_else(|| {
      XrfError::not_found(format!(
        "The alpha texture {name} has no .dds in {}",
        textures.describe()
      ))
    })?;

    Ok(ShadowTexture {
      name: name.to_owned(),
      alpha: DdsFile::read_from_bytes(&bytes)?.decode_sdk_alpha()?,
    })
  }
}
