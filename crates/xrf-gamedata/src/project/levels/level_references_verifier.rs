use std::sync::Arc;

use xray_level::{LevelShaderReference, LevelShadersChunk};
use xray_shaders::ShaderLibraryFile;

use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;
use crate::project::levels::level_bundle::LevelBundle;
use crate::project::levels::level_engine_constants::LEVEL_FILE;
use crate::project::levels::level_references_outcome::LevelReferencesOutcome;

/// Verifies that every shader and texture in a level's shader table resolves.
pub(crate) struct LevelReferencesVerifier<'a> {
  bundle: &'a LevelBundle<'a>,
  shader_library: Option<&'a ShaderLibraryFile>,
}

impl<'a> LevelReferencesVerifier<'a> {
  pub(crate) fn new(bundle: &'a LevelBundle<'a>, shader_library: Option<&'a ShaderLibraryFile>) -> Self {
    Self { bundle, shader_library }
  }

  /// Reads the shader library, once per check.
  pub(crate) fn read_library(project: &GamedataProject) -> Option<Arc<ShaderLibraryFile>> {
    project
      .read_parsed(
        xrf_vfs::XrayAssetType::SHADER_LIBRARY_PATH,
        ShaderLibraryFile::read_from_chunk,
      )
      .ok()
  }

  pub(crate) fn verify(&self, shaders: &LevelShadersChunk) -> LevelReferencesOutcome {
    if self.bundle.job().is_cancelled() {
      return Default::default();
    }

    let mut outcome: LevelReferencesOutcome = LevelReferencesOutcome::default();
    let asset_path: String = self.bundle.file_path(LEVEL_FILE);

    for malformed in shaders.malformed() {
      if self.bundle.job().is_cancelled() {
        break;
      }

      outcome.findings.push(GamedataFindingFactory::for_asset(
        GamedataVerificationRule::LevelsShaderReference,
        &asset_path,
        format!(
          "Level shader table entry [{malformed}] has no '/' delimiter, the renderer dereferences a null pointer on it"
        ),
      ));
    }

    for reference in shaders.references() {
      if self.bundle.job().is_cancelled() {
        break;
      }

      self.verify_reference(&asset_path, reference, &mut outcome);
    }

    outcome
  }

  fn verify_reference(&self, asset_path: &str, reference: &LevelShaderReference, outcome: &mut LevelReferencesOutcome) {
    outcome.checked_count += 1;

    if let Some(library) = self.shader_library
      && !library.contains_blender(&reference.shader)
    {
      outcome.invalid_count += 1;
      outcome.findings.push(GamedataFindingFactory::for_asset(
        GamedataVerificationRule::LevelsShaderReference,
        asset_path,
        format!(
          "Level references shader [{}] that is not defined in shaders.xr",
          reference.shader
        ),
      ));
    }

    for texture in &reference.textures {
      if self.bundle.job().is_cancelled() {
        break;
      }

      outcome.checked_count += 1;

      if !self.bundle.resolves_texture(texture) {
        outcome.invalid_count += 1;
        outcome.findings.push(GamedataFindingFactory::for_asset(
          GamedataVerificationRule::LevelsTextureReference,
          asset_path,
          format!(
            "Level references missing texture [{texture}] through shader [{}]",
            reference.shader
          ),
        ));
      }
    }
  }
}
