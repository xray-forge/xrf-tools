use xrf_error::XrfResult;

use crate::scene::level_decompile_options::LevelDecompileOptions;
use crate::scene::level_scene_draft::LevelSceneDraft;
use crate::scene::level_scene_listing::LevelSceneListing;
use crate::scene::level_scene_sources::LevelSceneSources;

/// Step of a level decompile, which reads its files into the draft.
///
/// All declared files are read and hashed into the scene's GUID before the first step runs, so a step can read only
/// those it declares.
pub(crate) trait LevelSceneStep {
  /// Names of the files the step reads in the level's directory.
  const FILES: &'static [&'static str];

  /// Files the step reads by name pattern, under `<directory>/<name>`.
  const LISTINGS: &'static [LevelSceneListing] = &[];

  /// Decompiles the step's files from `sources` into `draft`.
  ///
  /// # Errors
  ///
  /// Returns an error when a file does not read, or a conversion refuses its data.
  fn decompile(
    sources: &mut LevelSceneSources,
    options: &LevelDecompileOptions,
    draft: &mut LevelSceneDraft,
  ) -> XrfResult;
}
