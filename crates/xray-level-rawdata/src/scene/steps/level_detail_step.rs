use xray_level::LevelDetailsFile;
use xrf_error::XrfResult;

use crate::build::level_build_details::LevelBuildDetails;
use crate::details::level_detail_atlas::LevelDetailAtlas;
use crate::details::level_detail_conversion::LevelDetailConversion;
use crate::details::level_detail_decompile::LevelDetailDecompile;
use crate::details::level_detail_library::LevelDetailLibrary;
use crate::details::level_detail_sources::LevelDetailSources;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::provenance::level_scene_inference::LevelSceneInference;
use crate::scene::level_decompile_options::LevelDecompileOptions;
use crate::scene::level_scene_draft::LevelSceneDraft;
use crate::scene::level_scene_library_file::LevelSceneLibraryFile;
use crate::scene::level_scene_sources::LevelSceneSources;
use crate::scene::steps::level_scene_step::LevelSceneStep;

/// Decompiles the level's details ([`LevelDetailConversion`]) into the detail object tool, its models found in the
/// object libraries or restored from the level, and their textures cut from the atlas `build_details.dds`.
pub(crate) struct LevelDetailStep;

impl LevelSceneStep for LevelDetailStep {
  const FILES: &'static [&'static str] = &[LevelDetailsFile::FILE_NAME, LevelBuildDetails::ATLAS_FILE_NAME];

  fn decompile(
    sources: &mut LevelSceneSources,
    options: &LevelDecompileOptions,
    draft: &mut LevelSceneDraft,
  ) -> XrfResult {
    let Some(file) = sources.take_read(LevelDetailsFile::FILE_NAME, LevelDetailsFile::read_from_bytes)? else {
      return Ok(());
    };
    let atlas: Option<LevelDetailAtlas> = Self::read_atlas(sources, draft);
    // The geometry step's walk compiles it where it ran.
    let mut library: LevelDetailLibrary = match draft.detail_library.take() {
      Some(library) => library,
      None => LevelDetailLibrary::read_from_library(&mut draft.object_library, &draft.job)?,
    };

    // Recorded only when the level has details to match.
    library.record_uncompiled(&mut draft.object_library);
    let decompile: LevelDetailDecompile = LevelDetailConversion::decompile(LevelDetailSources {
      file: &file,
      library: &library,
      atlas: atlas.as_ref(),
      restored_name: options.is_restoring_details.then_some(options.name.as_str()),
    })?;

    // Copied as the placed objects are, so the scene builds without the library.
    for (reference, path) in &decompile.library {
      let file: LevelSceneLibraryFile = LevelSceneLibraryFile::read_from_path(reference, path)?;

      draft.detail_objects.push(file.get_record());

      if !draft.library.iter().any(|copy| copy.reference == *reference) {
        draft.library.push(file);
      }
    }

    draft.findings.extend(decompile.findings);
    draft.objects.extend(decompile.objects);
    draft.textures.extend(decompile.textures);
    draft.infer_if(decompile.tool.is_some(), &[LevelSceneInference::DetailObjects]);

    if let Some(tool) = decompile.tool {
      draft.add(tool.to_scene_tool(draft.context.guid)?, Self::FILES, sources);
    }

    Ok(())
  }
}

impl LevelDetailStep {
  /// Reads the details' atlas, or records a finding for one that does not read; the detail objects then have no
  /// textures.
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
