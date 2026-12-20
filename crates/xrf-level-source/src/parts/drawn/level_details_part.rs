use std::collections::BTreeSet;
use std::sync::Arc;

use xrf_collections::HashSet;
use xrf_error::XrfResult;
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelCformGeometry, LevelDetailsFile};
use xrf_material::{XraySurfaceDescriptor, XraySurfaceResolver, XrayTextureScope};
use xrf_session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_vfs::XraySearch;
use xrf_visual::{DetailsPackage, DetailsPacker};

use crate::level::{LevelSource, SelectedLevel};
use crate::parts::{LevelCollisionForm, LevelCollisionFormPart, LevelTextureReference, PackedLevelDetails};
use crate::report::LevelReport;

/// Change event name of the grass part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_DETAILS_PART: &str = "details";

/// Inputs of a level's grass: `level.details`, its collision form, game materials, shaders and textures; the renderer
/// holds the grass.
pub struct LevelDetailsPart;

impl SessionPart for LevelDetailsPart {
  type Value = ();

  const NAME: &'static str = LEVEL_DETAILS_PART;

  const IS_POOLED: bool = false;

  const DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<LevelCollisionFormPart>()];
}

impl LevelDetailsPart {
  /// Packs the open level's grass, recording its inputs; `None` without a detail library.
  ///
  /// # Errors
  ///
  /// Returns an error when the detail library or collision form cannot be read.
  pub fn pack(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Option<PackedLevelDetails>> {
    current
      .parts
      .record_read::<Self, _>(search, |search| Self::pack_recorded(current, search))
  }

  /// Packs the grass, reading everything through `search`.
  fn pack_recorded(
    current: &SessionSnapshot<SelectedLevel>,
    search: &XraySearch,
  ) -> XrfResult<Option<PackedLevelDetails>> {
    let source: &LevelSource = &current.source;
    let Some(details) = source.read_optional_file(search, LevelDetailsFile::FILE_NAME)? else {
      return Ok(None);
    };

    let details: LevelDetailsFile = LevelDetailsFile::read_from_bytes(details)
      .map_err(|error| source.create_read_error(LevelDetailsFile::FILE_NAME, &error))?;
    let form: Arc<LevelCollisionForm> = LevelCollisionFormPart::get(current, search)?;
    let collision: &LevelCformGeometry = &form.geometry;
    let passable: HashSet<u16> = Self::read_passable_materials(search);
    let is_passable = |material: u16| passable.contains(&material);
    let package: DetailsPackage = DetailsPacker::new(&details, collision, &is_passable).pack();

    let scope: XrayTextureScope = source.get_texture_scope();
    let resolver: XraySurfaceResolver = XraySurfaceResolver::open(search, scope.clone());
    let surfaces: Vec<XraySurfaceDescriptor> = details
      .objects
      .iter()
      .map(|model| resolver.describe(&model.shader, std::slice::from_ref(&model.texture)))
      .collect();
    let references: BTreeSet<&str> = details
      .objects
      .iter()
      .map(|model| model.texture.as_str())
      .filter(|texture| !texture.is_empty())
      .collect();

    Ok(Some(PackedLevelDetails {
      package,
      surfaces,
      textures: references
        .into_iter()
        .map(|reference| LevelTextureReference::locate(&scope, search, reference.to_owned()))
        .collect(),
    }))
  }

  /// Returns the ids of game materials grass falls through; empty when the library is unreadable, which the engine
  /// would refuse anyway.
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
