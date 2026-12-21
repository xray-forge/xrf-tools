use std::sync::Arc;

use xrf_job::parallel::prelude::*;
use xrf_level::{LevelFile, LevelShaderEntry};
use xrf_material::{XraySurfaceDescriptor, XraySurfaceResolver, XrayTextureScope};
use xrf_session::{SessionPart, SessionParts, SessionSnapshot};
use xrf_vfs::{XrayInputRecord, XraySearch};

use crate::level::SelectedLevel;

/// Change event name of the surfaces part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_SURFACES_PART: &str = "surfaces";

/// How the renderer draws each shader table entry, in order, resolved through the descriptors the entries name. A
/// packed surface's shader id indexes it.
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

  /// Resolves every shader table entry in order, on the job pool, reading textures within `scope`: an entry reads its
  /// textures' descriptors, which wait on the disk.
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
        // An entry the renderer cannot resolve holds the index it occupies rather than shifting every later one.
        LevelShaderEntry::Empty | LevelShaderEntry::Malformed(_) => resolver.describe("", &[]),
      })
      .collect()
  }
}
