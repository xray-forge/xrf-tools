use std::sync::Arc;

use xray_level::{LevelFile, LevelShaderEntry};
use xrf_job::parallel::prelude::*;
use xrf_material::{Material, StandardMaterial};
use xrf_material_xray_import::{XrayMaterialImport, XraySurfaceDescriptor, XraySurfaceResolver, XrayTextureScope};
use xrf_session::{SessionPart, SessionParts, SessionSnapshot};
use xrf_vfs::{XrayInputRecord, XraySearch};

use crate::level::SelectedLevel;

/// Change event name of the surfaces part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_SURFACES_PART: &str = "surfaces";

/// Surface descriptor of each shader table entry, in order, so a packed surface's shader id indexes it.
pub struct LevelSurfacesPart;

impl SessionPart for LevelSurfacesPart {
  type Value = Arc<Vec<XraySurfaceDescriptor>>;

  const NAME: &'static str = LEVEL_SURFACES_PART;
}

impl LevelSurfacesPart {
  /// Returns `parts` with `surfaces` kept as the surfaces part, resolved from `inputs` at open.
  pub(crate) fn with(
    parts: SessionParts,
    surfaces: Arc<Vec<XraySurfaceDescriptor>>,
    inputs: XrayInputRecord,
  ) -> SessionParts {
    parts.with::<Self>(surfaces, inputs)
  }

  /// Returns the open level's surfaces, resolved on first request and kept.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> Arc<Vec<XraySurfaceDescriptor>> {
    current.parts.get_or_record::<Self>(search, |search| {
      Arc::new(Self::resolve(
        &current.level,
        search,
        &current.source.get_texture_scope(),
      ))
    })
  }

  /// Returns the open level's surfaces if already resolved.
  pub fn find(current: &SessionSnapshot<SelectedLevel>) -> Option<Arc<Vec<XraySurfaceDescriptor>>> {
    current.parts.get::<Self>()
  }

  /// Returns the material of each shader table entry of `level`, in order, by its resolved `surfaces`. An entry past
  /// them has its base texture alone.
  pub fn list_materials(level: &LevelFile, surfaces: &[XraySurfaceDescriptor]) -> Vec<Material> {
    let entries: &[LevelShaderEntry] = level.shaders.as_ref().map_or(&[], |shaders| &shaders.entries);

    entries
      .iter()
      .enumerate()
      .map(|(index, entry)| {
        let base: Option<&str> = match entry {
          LevelShaderEntry::Reference(reference) => reference.textures.first().map(String::as_str),
          LevelShaderEntry::Empty | LevelShaderEntry::Malformed(_) => None,
        };

        match surfaces.get(index) {
          Some(surface) => XrayMaterialImport::read(surface, base),
          None => Material::Standard(StandardMaterial {
            base_color_texture: base.map(str::to_owned),
            ..StandardMaterial::DEFAULT
          }),
        }
      })
      .collect()
  }

  /// Resolves every shader table entry in order, reading textures within `scope`. It runs on the job pool, since the
  /// texture descriptors wait on the disk.
  pub(crate) fn resolve(
    level: &LevelFile,
    search: &XraySearch,
    scope: &XrayTextureScope,
  ) -> Vec<XraySurfaceDescriptor> {
    let Some(shaders) = level.shaders.as_ref() else {
      return Vec::new();
    };

    let resolver: XraySurfaceResolver = XraySurfaceResolver::open(search, scope.clone());

    shaders
      .entries
      .par_iter()
      .map(|entry| match entry {
        LevelShaderEntry::Reference(reference) => resolver.describe(&reference.shader, &reference.textures),
        // An entry the renderer cannot resolve keeps its index, so later ones do not shift.
        LevelShaderEntry::Empty | LevelShaderEntry::Malformed(_) => resolver.describe("", &[]),
      })
      .collect()
  }
}
