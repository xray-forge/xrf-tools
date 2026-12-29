use xray_editable_level::EditableObjectTransform;
use xray_level::{DetailModel, LevelDetailsFile};
use xray_object_rawdata::ObjectDecompiler;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};

use crate::build::level_build_atlas_place::LevelBuildAtlasPlace;
use crate::details::level_detail_atlas::LevelDetailAtlas;
use crate::details::level_detail_cell::LevelDetailCell;
use crate::details::level_detail_match::LevelDetailMatch;
use crate::details::level_detail_texture::LevelDetailTexture;
use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;

/// Detail models that no library object draws, restored as the level's own objects.
///
/// `level.details` does not name a model's texture, so the part of the atlas the model draws from becomes one. Models
/// drawing from overlapping parts share it, and one drawing from a found object's texture takes that.
#[derive(Default)]
pub(crate) struct LevelDetailRestoration {
  /// Object of each model by its number in the level, or why it was not restored.
  pub(crate) objects: BTreeMap<usize, XrfResult<LevelDecompiledObject>>,
  pub(crate) textures: Vec<LevelSceneTextureFile>,
}

impl LevelDetailRestoration {
  /// Restores `models`, by their numbers in the level `name`, as the objects `levels\<name>\<name>_detail_<number>`.
  ///
  /// # Errors
  ///
  /// Returns an error when a texture does not encode.
  pub(crate) fn restore(
    name: &str,
    models: &BTreeMap<usize, &DetailModel>,
    atlas: &LevelDetailAtlas,
    found: &[LevelDetailMatch<'_>],
  ) -> XrfResult<Self> {
    let mut sources: Vec<LevelDetailTexture> = found
      .iter()
      .filter_map(|object| {
        let place: LevelBuildAtlasPlace = object.place?;

        Some(LevelDetailTexture {
          name: object.source.texture.clone(),
          cell: atlas.get_cell(&place)?,
          place,
        })
      })
      .collect();
    let cells: BTreeMap<usize, LevelDetailCell> = models
      .iter()
      .filter_map(|(number, model)| Some((*number, LevelDetailCell::around(model, atlas.get_size())?)))
      .collect();
    let is_free = |cell: &&LevelDetailCell| !sources.iter().any(|source| source.cell.holds(cell));
    let merged: Vec<LevelDetailCell> =
      LevelDetailCell::merge(cells.values().filter(is_free).copied().collect::<Vec<_>>());
    let found_count: usize = sources.len();

    for cell in merged {
      let number: usize = cells
        .iter()
        .find(|(_, held)| cell.holds(held))
        .map(|(number, _)| *number)
        .unwrap_or_default();

      sources.push(LevelDetailTexture {
        name: Self::get_texture_name(&Self::get_reference(name, number)),
        cell,
        place: cell.get_place(atlas.get_size()),
      });
    }

    let mut objects: BTreeMap<usize, XrfResult<LevelDecompiledObject>> = BTreeMap::new();
    let mut drawn: BTreeSet<usize> = BTreeSet::new();

    for (number, model) in models {
      let source: Option<usize> = cells
        .get(number)
        .and_then(|cell| sources.iter().position(|source| source.cell.holds(cell)));
      let object: XrfResult<LevelDecompiledObject> = source
        .ok_or_else(|| XrfError::invalid("its texture coordinates give no place in the atlas"))
        .and_then(|source| {
          Ok(LevelDecompiledObject {
            reference: Self::get_reference(name, *number),
            transform: EditableObjectTransform::default(),
            source: String::from(LevelDetailsFile::FILE_NAME),
            decompile: ObjectDecompiler::decompile_detail(&sources[source].dress(model))?,
          })
        });

      if object.is_ok() {
        drawn.extend(source);
      }

      objects.insert(*number, object);
    }

    // The found objects' textures are cut with the objects.
    let textures: Vec<LevelSceneTextureFile> = drawn
      .range(found_count..)
      .map(|source| {
        let LevelDetailTexture { name, place, .. } = &sources[*source];

        Ok(LevelSceneTextureFile {
          is_stand_in: false,
          ..atlas.cut(name, place)?
        })
      })
      .collect::<XrfResult<_>>()?;

    Ok(Self { objects, textures })
  }

  /// Returns the reference of the level's own detail object `number`.
  fn get_reference(name: &str, number: usize) -> String {
    format!("levels\\{name}\\{name}_detail_{number}")
  }

  /// Returns the texture name of the object `reference`, with directories joined by `_` as an impostor strip's.
  fn get_texture_name(reference: &str) -> String {
    format!("det\\det_{}", reference.replace('\\', "_"))
  }
}
