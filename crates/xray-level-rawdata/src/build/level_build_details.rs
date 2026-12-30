use xray_editable_level::{EditableDetailObject, EditableDetailObjectTool};
use xray_editable_object::EditableObjectFile;
use xray_level::{
  DetailModel, DetailVertex, LevelDetailsFile, LevelDetailsHeader, LevelDetailsLight, LevelDetailsSlot,
};
use xray_object_rawdata::{DetailParameters, ObjectCompiler};
use xrf_bytes::FormatWidth;
use xrf_dds::{DdsEncoding, DdsMipChain, DdsMipFilter, DdsMipmaps, ImageFormat, Quality};
use xrf_error::{XrfError, XrfResult};
use xrf_image::RgbaImage;

use crate::build::level_build_atlas::LevelBuildAtlas;
use crate::build::level_build_atlas_place::LevelBuildAtlasPlace;
use crate::build::level_build_library::LevelBuildLibrary;
use crate::build::level_build_textures::LevelBuildTextures;

/// Detail object tool exported as `EDetailManager::Export` does: `build.details`, which the detail lighter turns into
/// `level.details`, and the texture atlas `build_details.dds`.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelBuildDetails {
  /// Planted objects with coordinates into the atlas, and the slots renumbered to them with zero light.
  pub file: LevelDetailsFile,
  /// `build_details.dds`, DXT1 with one bit of alpha and mipmaps.
  pub atlas: Vec<u8>,
  /// Atlas width and height in pixels.
  pub atlas_size: (u32, u32),
  /// Number of textures the atlas merges.
  pub textures: usize,
}

impl LevelBuildDetails {
  pub const FILE_NAME: &'static str = "build.details";

  /// File name of the atlas.
  pub const ATLAS_FILE_NAME: &'static str = "build_details.dds";
  /// Texture name every exported object draws with.
  pub const ATLAS_TEXTURE: &'static str = "build_details";

  /// Exports `tool`, reading its objects from `library` and their textures from `textures`.
  ///
  /// # Errors
  ///
  /// Returns an error, as the Build stops, when no slot plants anything, a slot names an object the tool lacks, an
  /// object or texture does not read, or the textures do not fit the largest atlas.
  pub(crate) fn export(
    tool: &EditableDetailObjectTool,
    library: &mut LevelBuildLibrary<'_>,
    textures: &LevelBuildTextures<'_>,
  ) -> XrfResult<Self> {
    let renumbered: Vec<Option<u8>> = Self::renumber(tool)?;
    let planted: Vec<&EditableDetailObject> = tool
      .objects
      .iter()
      .zip(&renumbered)
      .filter_map(|(object, number)| number.map(|_| object))
      .collect();

    if planted.is_empty() {
      return Err(XrfError::invalid(
        "The detail tool plants nothing, so the Build has no texture to merge into its atlas",
      ));
    }

    library.load(planted.iter().map(|object| object.reference.as_str()))?;

    let models: Vec<DetailModel> = planted
      .iter()
      .map(|object| Self::compile(object, library))
      .collect::<XrfResult<_>>()?;
    let mut names: Vec<String> = models.iter().map(|model| model.texture.clone()).collect();

    names.sort_unstable();
    names.dedup();

    let images: Vec<RgbaImage> = names
      .iter()
      .map(|name| textures.read("Detail texture", name))
      .collect::<XrfResult<_>>()?;
    let atlas: LevelBuildAtlas = LevelBuildAtlas::merge(
      &images.iter().map(std::slice::from_ref).collect::<Vec<_>>(),
      &LevelBuildAtlas::DETAIL_SIZES,
    )
    .ok_or_else(|| {
      let (width, height) = LevelBuildAtlas::DETAIL_SIZES.largest;

      XrfError::invalid(format!(
        "The detail objects' {} textures do not fit an atlas {width} by {height}",
        names.len()
      ))
    })?;
    let image: &RgbaImage = &atlas.layers[0];
    // Every model's texture is in the sorted `names`, whose order the atlas's places keep.
    let objects: Vec<DetailModel> = models
      .into_iter()
      .map(|model| {
        let index: usize = names
          .binary_search(&model.texture)
          .map_err(|_| XrfError::invalid(format!("Detail texture '{}' was not merged", model.texture)))?;

        Ok(Self::remap(model, &atlas.places[index]))
      })
      .collect::<XrfResult<_>>()?;
    let slots: Vec<[u32; EditableDetailObjectTool::SLOT_WORDS]> = tool
      .slots
      .iter()
      .map(|slot| {
        (0..LevelDetailsSlot::CORNERS).fold(
          LevelDetailsSlot::with_light(*slot, LevelDetailsLight::UNLIT),
          |slot, corner| match LevelDetailsSlot::get_object(&slot, corner) {
            Some(object) => LevelDetailsSlot::with_object(
              slot,
              corner,
              renumbered[usize::from(object)].unwrap_or(LevelDetailsSlot::EMPTY_ID),
            ),
            None => slot,
          },
        )
      })
      .collect();

    Ok(Self {
      file: LevelDetailsFile {
        header: LevelDetailsHeader {
          version: LevelDetailsFile::CURRENT_VERSION,
          object_count: u32::narrow(objects.len(), "A details file's object count")?,
          offset_x: tool.header.offset_x,
          offset_z: tool.header.offset_z,
          size_x: tool.header.size_x,
          size_z: tool.header.size_z,
        },
        objects,
        slots,
      },
      atlas: Self::encode(image)?,
      atlas_size: image.dimensions(),
      textures: names.len(),
    })
  }

  /// Encodes `image` as the editor saves the atlas (`tfADXT1`): DXT1 with mips whose cut-out pixels stay transparent.
  ///
  /// # Errors
  ///
  /// Returns an error when the image does not encode.
  pub(crate) fn encode(image: &RgbaImage) -> XrfResult<Vec<u8>> {
    DdsEncoding::new(ImageFormat::BC1RgbaUnorm, Quality::Normal)
      .with_cut_out()
      .encode(&DdsMipChain::build(
        image.clone(),
        DdsMipmaps::Filtered(DdsMipFilter::Kaiser),
      )?)?
      .write_to_bytes()
  }

  /// Numbers the planted objects in the tool's order; an object no slot plants gets `None`.
  fn renumber(tool: &EditableDetailObjectTool) -> XrfResult<Vec<Option<u8>>> {
    let mut is_planted: Vec<bool> = vec![false; tool.objects.len()];

    for slot in &tool.slots {
      for corner in 0..LevelDetailsSlot::CORNERS {
        if let Some(object) = LevelDetailsSlot::get_object(slot, corner) {
          *is_planted.get_mut(usize::from(object)).ok_or_else(|| {
            XrfError::invalid(format!(
              "A detail slot plants object {object}, past the tool's {}",
              tool.objects.len()
            ))
          })? = true;
        }
      }
    }

    let mut next: u8 = 0;

    Ok(
      is_planted
        .into_iter()
        .map(|is_planted| {
          is_planted.then(|| {
            next += 1;
            next - 1
          })
        })
        .collect(),
    )
  }

  /// Compiles the library object of `object` as `EDetail` exports it, at the object's scale range and flags.
  fn compile(object: &EditableDetailObject, library: &LevelBuildLibrary<'_>) -> XrfResult<DetailModel> {
    let file: &EditableObjectFile = library
      .get(&object.reference)
      .ok_or_else(|| XrfError::invalid(format!("Detail object '{}' was not read", object.reference)))?;
    let parameters: DetailParameters = DetailParameters {
      flags: object.flags,
      min_scale: object.min_scale,
      max_scale: object.max_scale,
    };

    ObjectCompiler::build_detail_model(file, &parameters)
      .map_err(|error| XrfError::invalid(format!("Detail object '{}': {error}", object.reference)))
  }

  /// Moves the coordinates of `model` to `place` in the atlas and renames its texture to [`Self::ATLAS_TEXTURE`].
  fn remap(model: DetailModel, place: &LevelBuildAtlasPlace) -> DetailModel {
    DetailModel {
      texture: String::from(Self::ATLAS_TEXTURE),
      vertices: model
        .vertices
        .iter()
        .map(|vertex| {
          let (u, v) = place.remap(vertex.u, vertex.v);

          DetailVertex {
            position: vertex.position,
            u,
            v,
          }
        })
        .collect(),
      ..model
    }
  }
}
