use xrf_error::XrfResult;
use xrf_level::LevelDetailsFile;

use crate::level::build::level_build_details::LevelBuildDetails;
use crate::level::details::level_detail_atlas::LevelDetailAtlas;
use crate::level::details::level_detail_conversion::LevelDetailConversion;
use crate::level::details::level_detail_decompile::LevelDetailDecompile;
use crate::level::details::level_detail_library::LevelDetailLibrary;
use crate::level::provenance::level_scene_finding::LevelSceneFinding;
use crate::level::provenance::level_scene_inference::LevelSceneInference;
use crate::level::scene::level_decompile_options::LevelDecompileOptions;
use crate::level::scene::level_scene_draft::LevelSceneDraft;
use crate::level::scene::level_scene_sources::LevelSceneSources;
use crate::level::scene::steps::level_scene_step::LevelSceneStep;

/// The level's details ([`LevelDetailConversion`]): the detail object tool, each model found among the detail objects
/// of the options' object libraries, and their textures cut from the level's atlas, `build_details.dds`.
pub(crate) struct LevelDetailStep;

impl LevelSceneStep for LevelDetailStep {
  const FILES: &'static [&'static str] = &[LevelDetailsFile::FILE_NAME, LevelBuildDetails::ATLAS_FILE_NAME];

  fn decompile(
    sources: &mut LevelSceneSources,
    _options: &LevelDecompileOptions,
    draft: &mut LevelSceneDraft,
  ) -> XrfResult {
    let Some(file) = sources.take_read(LevelDetailsFile::FILE_NAME, LevelDetailsFile::read_from_bytes)? else {
      return Ok(());
    };
    let atlas: Option<LevelDetailAtlas> = Self::read_atlas(sources, draft);
    // Compiled by the geometry step's walk where it ran; read here only where it did not.
    let mut library: LevelDetailLibrary = match draft.detail_library.take() {
      Some(library) => library,
      None => LevelDetailLibrary::read_from_library(&mut draft.object_library, &draft.job)?,
    };

    // Told only here, where the level has details to match them against.
    library.record_uncompiled(&mut draft.object_library);
    let decompile: LevelDetailDecompile = LevelDetailConversion::decompile(&file, &library, atlas.as_ref())?;

    draft.findings.extend(decompile.findings);
    draft.textures.extend(decompile.textures);
    draft.infer_if(decompile.tool.is_some(), &[LevelSceneInference::DetailObjects]);

    if let Some(tool) = decompile.tool {
      draft.add(tool.to_scene_tool(draft.context.guid)?, Self::FILES, sources);
    }

    Ok(())
  }
}

impl LevelDetailStep {
  /// The details' atlas, where the directory holds it; one that does not read is refused, and the detail objects come
  /// back without their textures.
  fn read_atlas(sources: &mut LevelSceneSources, draft: &mut LevelSceneDraft) -> Option<LevelDetailAtlas> {
    LevelDetailAtlas::read_from_bytes(sources.take(LevelBuildDetails::ATLAS_FILE_NAME)?)
      .inspect_err(|error| {
        draft.findings.push(LevelSceneFinding {
          file: String::from(LevelBuildDetails::ATLAS_FILE_NAME),
          object: String::from(LevelBuildDetails::ATLAS_FILE_NAME),
          reason: format!("The detail atlas was not read, so the detail objects come back without textures: {error}"),
        });
      })
      .ok()
  }
}
