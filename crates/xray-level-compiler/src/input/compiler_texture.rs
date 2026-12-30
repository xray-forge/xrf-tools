use xray_level::BuildPrjFile;
use xray_thm::{ThmFile, ThmTextureFlag, ThmTextureParamChunk};
use xrf_dds::{DdsFile, DdsMetadata};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::FileSource;

use crate::input::compiler_textures::CompilerTextures;

/// Texture of `build.prj` as `CBuild::Load` loads it.
///
/// Size and flags come from its `.thm`. The image is loaded when the texture has alpha or is lit implicitly, unless it
/// is a `lod\` texture, and its size then replaces the `.thm`'s. The merged impostors' atlas, `level_lods`, has no
/// `.thm`: it is 1024 a side with alpha and no image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompilerTexture {
  /// Name cut at its first dot and lowercased (`CompilerTextures::get_name`), as visuals name it.
  pub name: String,
  pub width: u32,
  pub height: u32,
  pub has_alpha: bool,
  /// Whether xrLC loads its image (`THM.HasSurface`).
  pub has_image: bool,
  pub is_implicitly_lit: bool,
}

impl CompilerTexture {
  /// Side in texels xrLC gives the impostors' atlas.
  pub const UNLOADED_SIDE: u32 = 1024;

  /// Directory of textures whose images xrLC never loads.
  const LOD_DIRECTORY: &'static str = "lod\\";

  /// Returns the names of the textures that need a `.thm`, without extension and relative to the textures root.
  pub fn list_names(project: &BuildPrjFile) -> Vec<String> {
    project
      .textures
      .iter()
      .map(|texture| CompilerTextures::get_name(&texture.name.value))
      .filter(|name| name != CompilerTextures::UNLOADED)
      .collect()
  }

  /// Resolves every texture of `project` from `source`, the textures.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first texture with no texture `.thm`, or when an image xrLC loads cannot be read.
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

  /// Returns whether xrLC loads the texture's image: it has alpha or is lit implicitly, and is outside `lod\`.
  pub fn is_image_loaded(name: &str, parameters: &ThmTextureParamChunk) -> bool {
    (parameters.format.has_alpha_channel() || parameters.flags.has(ThmTextureFlag::ImplicitLighted))
      && !name.starts_with(Self::LOD_DIRECTORY)
  }

  /// Returns whether faces with this texture are opaque to xrLC (`CacheOpacity`): no alpha, or no image loaded.
  pub fn is_opaque(&self) -> bool {
    !self.has_alpha || !self.has_image
  }
}
