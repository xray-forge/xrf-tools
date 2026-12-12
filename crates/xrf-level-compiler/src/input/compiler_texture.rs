use xrf_dds::{DdsFile, DdsMetadata};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::FileSource;
use xrf_level::BuildPrjFile;
use xrf_thm::{ThmFile, ThmTextureFlag, ThmTextureParamChunk};

use crate::input::compiler_textures::CompilerTextures;

/// One `build.prj` texture as `CBuild::Load` loads it.
///
/// The size and flags come from its `.thm`; the image is loaded where the texture has alpha or is lit implicitly and is
/// not a `lod\` texture, and its size then wins over the `.thm`'s. The merged impostors' atlas, `level_lods`, has no
/// `.thm` read: 1024 a side, alpha, no image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompilerTexture {
  /// The name cut at its first dot and lowered (`CompilerTextures::get_name`), as visuals name it.
  pub name: String,
  pub width: u32,
  pub height: u32,
  pub has_alpha: bool,
  /// Whether xrLC loaded its image (`THM.HasSurface`).
  pub has_image: bool,
  pub is_implicitly_lit: bool,
}

impl CompilerTexture {
  /// The atlas's side, which xrLC sets for it.
  pub const UNLOADED_SIDE: u32 = 1024;

  /// The directory of textures whose images xrLC never loads.
  const LOD_DIRECTORY: &'static str = "lod\\";

  /// The name of each texture of `project` the compilers load, below the textures without the extension: each needs its
  /// `.thm` there.
  pub fn list_names(project: &BuildPrjFile) -> Vec<String> {
    project
      .textures
      .iter()
      .map(|texture| CompilerTextures::get_name(&texture.name.value))
      .filter(|name| name != CompilerTextures::UNLOADED)
      .collect()
  }

  /// Every texture `project` names, as `source`, the textures, holds it.
  ///
  /// # Errors
  ///
  /// Returns an error listing the textures with no texture `.thm`, or for an image xrLC loads that cannot be read.
  pub fn resolve_all(project: &BuildPrjFile, source: &dyn FileSource) -> XrfResult<Vec<Self>> {
    let mut missing: Vec<String> = Vec::new();
    let mut textures: Vec<Self> = Vec::with_capacity(project.textures.len());

    for texture in &project.textures {
      let name: String = CompilerTextures::get_name(&texture.name.value);

      if name == CompilerTextures::UNLOADED {
        textures.push(Self {
          name,
          width: Self::UNLOADED_SIDE,
          height: Self::UNLOADED_SIDE,
          has_alpha: true,
          has_image: false,
          is_implicitly_lit: false,
        });
        continue;
      }

      let parameters: Option<ThmTextureParamChunk> = CompilerTextures::read(source, &name, "thm")?
        .map(ThmFile::read_from_bytes)
        .transpose()?
        .and_then(|thumbnail| thumbnail.texture_param);
      let Some(parameters) = parameters else {
        missing.push(name);
        continue;
      };
      let has_alpha: bool = parameters.format.has_alpha_channel();
      let is_implicitly_lit: bool = parameters.flags.has(ThmTextureFlag::ImplicitLighted);
      let has_image: bool = Self::is_image_loaded(&name, &parameters);
      let [width, height] = if has_image {
        let image: Vec<u8> = CompilerTextures::read(source, &name, "dds")?.ok_or_else(|| {
          XrfError::not_found(format!(
            "Texture {name}, whose image xrLC loads, has no image in {}",
            source.describe()
          ))
        })?;
        let metadata: DdsMetadata = DdsFile::read_metadata_from_bytes(&image)?;

        [metadata.width, metadata.height]
      } else {
        [parameters.width, parameters.height]
      };

      textures.push(Self {
        name,
        width,
        height,
        has_alpha,
        has_image,
        is_implicitly_lit,
      });
    }

    match missing.as_slice() {
      [] => Ok(textures),
      [first, ..] => Err(XrfError::not_found(format!(
        "{} of the textures build.prj names have no .thm describing a texture in {}, such as {first}",
        missing.len(),
        source.describe()
      ))),
    }
  }

  /// Whether xrLC loads the image of the texture `name`, which `parameters` describe: one with alpha or lit implicitly,
  /// outside `lod\`.
  pub fn is_image_loaded(name: &str, parameters: &ThmTextureParamChunk) -> bool {
    (parameters.format.has_alpha_channel() || parameters.flags.has(ThmTextureFlag::ImplicitLighted))
      && !name.starts_with(Self::LOD_DIRECTORY)
  }

  /// Whether faces of it are opaque to xrLC (`CacheOpacity`): no alpha, or alpha with no image loaded.
  pub fn is_opaque(&self) -> bool {
    !self.has_alpha || !self.has_image
  }
}
