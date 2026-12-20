use std::collections::BTreeSet;
use std::sync::Arc;

use xrf_level::LevelFile;
use xrf_material::{XraySurfaceDescriptor, XrayTextureScope};
use xrf_session::{SessionPart, SessionPartId, SessionParts, SessionSnapshot};
use xrf_vfs::{XrayInputRecord, XraySearch};

use crate::level::SelectedLevel;
use crate::parts::{LevelSurfacesPart, LevelTextureReference};

/// Change event name of the textures part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_TEXTURES_PART: &str = "textures";

/// Resolution of every texture the level's surfaces bind: base, lightmap, detail, bump pairs and impostor companions.
/// It records the surfaces' inputs with its own lookups, so a texture file change updates only this part.
pub struct LevelTexturesPart;

impl SessionPart for LevelTexturesPart {
  type Value = Arc<Vec<LevelTextureReference>>;

  const NAME: &'static str = LEVEL_TEXTURES_PART;

  const DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<LevelSurfacesPart>()];
}

impl LevelTexturesPart {
  /// Impostor shader, whose atlas binds a companion texture.
  const IMPOSTOR_SHADER: &'static str = "details\\lod";

  /// Suffix `details_lod.s` appends to the atlas for `s_hemi`: normal in colour, hemisphere term in alpha.
  const IMPOSTOR_COMPANION_SUFFIX: &'static str = "_nm";

  /// Returns `parts` with `textures` kept as the textures part, resolved from `inputs` at open, surface inputs
  /// included.
  pub(crate) fn with(
    parts: SessionParts,
    textures: Arc<Vec<LevelTextureReference>>,
    inputs: XrayInputRecord,
  ) -> SessionParts {
    parts.with::<Self>(textures, inputs)
  }

  /// Returns the open level's textures, resolved on first request over its surfaces and kept.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> Arc<Vec<LevelTextureReference>> {
    current.parts.get_or_record::<Self>(search, |search| {
      let surfaces: Arc<Vec<XraySurfaceDescriptor>> = LevelSurfacesPart::get(current, search);

      Arc::new(Self::resolve(
        &current.level,
        &surfaces,
        search,
        &current.source.get_texture_scope(),
      ))
    })
  }

  /// Returns the open level's textures if already resolved.
  pub fn find(current: &SessionSnapshot<SelectedLevel>) -> Option<Arc<Vec<LevelTextureReference>>> {
    current.parts.get::<Self>()
  }

  /// Resolves every texture `surfaces` bind within `scope`.
  pub(crate) fn resolve(
    level: &LevelFile,
    surfaces: &[XraySurfaceDescriptor],
    search: &XraySearch,
    scope: &XrayTextureScope,
  ) -> Vec<LevelTextureReference> {
    let mut references: BTreeSet<String> = BTreeSet::new();

    if let Some(shaders) = level.shaders.as_ref() {
      for entry in shaders.references() {
        for texture in entry.textures.iter().filter(|texture| !texture.is_empty()) {
          references.insert(texture.clone());
        }

        if entry.shader.eq_ignore_ascii_case(Self::IMPOSTOR_SHADER)
          && let Some(atlas) = entry.textures.first().filter(|texture| !texture.is_empty())
        {
          references.insert(format!("{atlas}{}", Self::IMPOSTOR_COMPANION_SUFFIX));
        }
      }
    }

    LevelTextureReference::resolve_bound(references, surfaces, search, scope)
  }
}
