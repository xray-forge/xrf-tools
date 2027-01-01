use std::sync::Arc;

use xray_gamemtl::GameMtlFile;
use xray_level::LevelDetailsFile;
use xrf_collections::{BTreeSet, HashSet};
use xrf_error::XrfResult;
use xrf_material_xray_import::{XrayMaterialImport, XraySurfaceResolver, XrayTextureScope};
use xrf_session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;

use crate::level::{LevelSource, SelectedLevel};
use crate::parts::{LevelCollisionForm, LevelCollisionFormPart, LevelDetailsInputs, LevelTextureReference};
use crate::report::LevelReport;

/// Change event name of the grass part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_DETAILS_PART: &str = "details";

/// Inputs of a level's grass: `level.details`, its collision form, game materials, shaders and textures. The renderer
/// keeps the grass itself.
pub struct LevelDetailsPart;

impl SessionPart for LevelDetailsPart {
  type Value = ();

  const NAME: &'static str = LEVEL_DETAILS_PART;

  const IS_POOLED: bool = false;

  const DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<LevelCollisionFormPart>()];
}

impl LevelDetailsPart {
  /// Reads the inputs of the open level's grass, recording them; `None` without a detail library.
  ///
  /// # Errors
  ///
  /// Returns an error when the detail library or collision form cannot be read.
  pub fn read(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Option<LevelDetailsInputs>> {
    current
      .parts
      .record_read::<Self, _>(search, |search| Self::read_recorded(current, search))
  }

  /// Reads the inputs through `search`.
  fn read_recorded(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
  ) -> XrfResult<Option<LevelDetailsInputs>> {
    let source: &LevelSource = &current.source;
    let Some(details) = source.read_optional_file(search, LevelDetailsFile::FILE_NAME)? else {
      return Ok(None);
    };

    let details: LevelDetailsFile = LevelDetailsFile::read_from_bytes(details)
      .map_err(|error| source.create_read_error(LevelDetailsFile::FILE_NAME, &error))?;
    let collision: Arc<LevelCollisionForm> = LevelCollisionFormPart::get(current, search)?;
    let scope: XrayTextureScope = source.get_texture_scope();
    let resolver: XraySurfaceResolver = XraySurfaceResolver::open(search, scope.clone());
    let cutoffs: Vec<f32> = details
      .objects
      .iter()
      .map(|model| {
        XrayMaterialImport::read_grass_cutoff(&resolver.describe(&model.shader, std::slice::from_ref(&model.texture)))
      })
      .collect();
    let references: BTreeSet<&str> = details
      .objects
      .iter()
      .map(|model| model.texture.as_str())
      .filter(|texture| !texture.is_empty())
      .collect();

    let textures: Vec<LevelTextureReference> = references
      .into_iter()
      .map(|reference| LevelTextureReference::locate(&scope, search, reference.to_owned()))
      .collect();

    Ok(Some(LevelDetailsInputs {
      details,
      cutoffs,
      textures,
      collision,
      passable_materials: Self::read_passable_materials(search),
    }))
  }

  /// Returns the ids of game materials grass falls through; empty when the library is unreadable.
  fn read_passable_materials(search: &XraySearch) -> HashSet<u16> {
    let materials: GameMtlFile = match search
      .read(GameMtlFile::FILE_NAME)
      .and_then(GameMtlFile::read_from_bytes)
    {
      Ok(materials) => materials,
      Err(error) => {
        LevelReport::unreadable_materials(GameMtlFile::FILE_NAME, &error);

        return HashSet::new();
      }
    };

    materials
      .materials
      .iter()
      .filter(|material| material.is_passable())
      .filter_map(|material| u16::try_from(material.id).ok())
      .collect()
  }
}
