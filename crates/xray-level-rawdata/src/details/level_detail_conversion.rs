use std::path::PathBuf;

use xray_chunk::ChunkLayout;
use xray_editable_level::{EditableDetailHeader, EditableDetailObject, EditableDetailObjectTool};
use xray_level::{DetailModel, LevelDetailsFile, LevelDetailsLight, LevelDetailsSlot};
use xrf_bytes::FormatWidth;
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Aabb, Vector3d};

use crate::build::level_build_details::LevelBuildDetails;
use crate::details::level_detail_atlas::LevelDetailAtlas;
use crate::details::level_detail_decompile::LevelDetailDecompile;
use crate::details::level_detail_match::LevelDetailMatch;
use crate::details::level_detail_restoration::LevelDetailRestoration;
use crate::details::level_detail_sources::LevelDetailSources;
use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;

/// Converts `level.details` back to the detail object tool (`EDetailManager`): each model as the library object drawing
/// it or an object of the level, and the slots as stored, with their light zeroed.
pub(crate) struct LevelDetailConversion;

impl LevelDetailConversion {
  /// Detail density of the tool in objects per square metre (`ps_r__Detail_density`), as GSC's scenes save it; the
  /// compiled level does not keep it.
  pub(crate) const DEFAULT_DENSITY: f32 = 0.3;

  /// Decompiles the level's details into the detail tool, matching each model in the library.
  ///
  /// A model the library lacks is restored from the level where the sources name it ([`LevelDetailRestoration`]), else
  /// refused, and then plants nothing. With no model left there is no tool, as the Build refuses an empty one.
  ///
  /// The found objects' textures are cut from the atlas. A texture that does not cut is refused, and a build then needs
  /// the library's own.
  ///
  /// # Errors
  ///
  /// Returns an error when the objects are more than the tool's header can count, or a restored texture does not encode.
  pub(crate) fn decompile(sources: LevelDetailSources<'_>) -> XrfResult<LevelDetailDecompile> {
    let LevelDetailSources {
      file,
      library,
      atlas,
      restored_name,
    } = sources;
    let matches: Vec<Option<LevelDetailMatch<'_>>> = file.objects.iter().map(|model| library.find(model)).collect();
    let found: Vec<LevelDetailMatch<'_>> = matches.iter().flatten().copied().collect();
    let missing: BTreeMap<usize, &DetailModel> = file
      .objects
      .iter()
      .enumerate()
      .filter(|(number, _)| matches[*number].is_none())
      .collect();
    let mut findings: Vec<LevelSceneFinding> = Vec::new();
    let mut textures: Vec<LevelSceneTextureFile> =
      atlas.map_or_else(Vec::new, |atlas| Self::cut_textures(atlas, &found, &mut findings));
    let mut restoration: LevelDetailRestoration = match (restored_name, atlas) {
      (Some(name), Some(atlas)) => LevelDetailRestoration::restore(name, &missing, atlas, &found)?,
      _ => LevelDetailRestoration::default(),
    };
    let library: BTreeMap<String, PathBuf> = found
      .iter()
      .map(|object| (String::from(object.reference), object.path.to_path_buf()))
      .collect();
    let mut entries: Vec<EditableDetailObject> = Vec::new();
    let mut objects: Vec<LevelDecompiledObject> = Vec::new();
    // Index of each model among the tool's objects, `None` where it did not come back.
    let places: Vec<Option<u8>> = file
      .objects
      .iter()
      .enumerate()
      .map(|(number, model)| {
        match (&matches[number], restoration.objects.remove(&number)) {
          (Some(object), _) => entries.push(Self::get_object(object.reference, model)),
          (None, Some(Ok(object))) => {
            entries.push(Self::get_object(&object.reference, model));
            objects.push(object);
          }
          (None, refused) => {
            findings.push(Self::refuse(number, model, refused.and_then(Result::err)));

            return None;
          }
        }

        u8::try_from(entries.len() - 1).ok()
      })
      .collect();

    textures.append(&mut restoration.textures);

    if entries.is_empty() {
      return Ok(LevelDetailDecompile {
        tool: None,
        library,
        objects,
        textures,
        findings,
      });
    }

    let slots: Vec<[u32; EditableDetailObjectTool::SLOT_WORDS]> = file
      .slots
      .iter()
      .map(|slot| {
        (0..LevelDetailsSlot::CORNERS).fold(
          LevelDetailsSlot::with_light(*slot, LevelDetailsLight::UNLIT),
          |slot, corner| match LevelDetailsSlot::get_object(&slot, corner) {
            Some(model) => {
              let place: Option<u8> = places.get(usize::from(model)).copied().flatten();

              LevelDetailsSlot::with_object(slot, corner, place.unwrap_or(LevelDetailsSlot::EMPTY_ID))
            }
            None => slot,
          },
        )
      })
      .collect();

    Ok(LevelDetailDecompile {
      tool: Some(EditableDetailObjectTool {
        flags: EditableDetailObjectTool::OBJECTS_DRAW,
        header: EditableDetailHeader {
          version: file.header.version,
          object_count: u32::narrow(entries.len(), "A detail tool's object count")?,
          offset_x: file.header.offset_x,
          offset_z: file.header.offset_z,
          size_x: file.header.size_x,
          size_z: file.header.size_z,
        },
        objects: entries,
        color_indices: Vec::new(),
        bbox: Self::get_bounds(file),
        slots,
        base_texture: None,
        density: Self::DEFAULT_DENSITY,
        snap_objects: Vec::new(),
        layout: ChunkLayout::default(),
      }),
      library,
      objects,
      textures,
      findings,
    })
  }

  /// Cuts each texture of the `found` objects once, at the first of their places that works, since the atlas holds each
  /// name once. A texture that cuts nowhere is refused with the first error.
  fn cut_textures(
    atlas: &LevelDetailAtlas,
    found: &[LevelDetailMatch<'_>],
    findings: &mut Vec<LevelSceneFinding>,
  ) -> Vec<LevelSceneTextureFile> {
    let mut textures: Vec<LevelSceneTextureFile> = Vec::new();

    for (index, first) in found.iter().enumerate() {
      let name: &str = &first.source.texture;
      let is_drawing = |object: &&LevelDetailMatch<'_>| object.source.texture.eq_ignore_ascii_case(name);

      if found[..index].iter().any(|object| is_drawing(&object)) {
        continue;
      }

      let mut first_error: Option<XrfError> = None;

      for object in found[index..].iter().filter(is_drawing) {
        let cut: XrfResult<LevelSceneTextureFile> = object
          .place
          .ok_or_else(|| {
            XrfError::invalid(format!(
              "The coordinates of object '{}' span no area, so give no place in the atlas",
              object.reference
            ))
          })
          .and_then(|place| atlas.cut(name, &place));

        match cut {
          Ok(texture) => {
            textures.push(texture);
            first_error = None;
            break;
          }
          Err(error) => {
            first_error.get_or_insert(error);
          }
        }
      }

      if let Some(error) = first_error {
        findings.push(LevelSceneFinding {
          file: String::from(LevelBuildDetails::ATLAS_FILE_NAME),
          object: String::from(name),
          reason: format!("The detail texture was not cut from the atlas, so a build needs the library's own: {error}"),
        });
      }
    }

    textures
  }

  /// Returns the finding of the level's detail object `number`, which `model` draws and no object stands for.
  fn refuse(number: usize, model: &DetailModel, error: Option<XrfError>) -> LevelSceneFinding {
    LevelSceneFinding {
      file: String::from(LevelDetailsFile::FILE_NAME),
      object: format!("detail object {number}"),
      reason: format!(
        "No library detail object draws its {} vertices and {} triangles, and it was not restored from the level{}, so \
         its corners plant nothing",
        model.vertices.len(),
        model.get_triangles_count(),
        error.map_or_else(String::new, |error| format!(" ({error})"))
      ),
    }
  }

  /// Returns the tool's entry for object `reference`, with the scale range and flags of `model`.
  fn get_object(reference: &str, model: &DetailModel) -> EditableDetailObject {
    EditableDetailObject::new(reference, model.min_scale, model.max_scale, model.flags)
  }

  /// Returns the box of the slot grid, from the lowest slot's base to the highest slot's top.
  fn get_bounds(file: &LevelDetailsFile) -> Aabb {
    let size: f32 = xray_level::DETAIL_SLOT_METERS;
    let (low, high) = file
      .iter_slots()
      .map(|slot: LevelDetailsSlot| (slot.base_height, slot.base_height + slot.height))
      .fold((f32::MAX, f32::MIN), |(low, high), (base, top)| {
        (low.min(base), high.max(top))
      });
    let (low, high) = if low <= high { (low, high) } else { (0.0, 0.0) };

    Aabb {
      min: Vector3d::new(
        -(file.header.offset_x as f32) * size,
        low,
        -(file.header.offset_z as f32) * size,
      ),
      max: Vector3d::new(
        (file.header.size_x as f32 - file.header.offset_x as f32) * size,
        high,
        (file.header.size_z as f32 - file.header.offset_z as f32) * size,
      ),
    }
  }
}
