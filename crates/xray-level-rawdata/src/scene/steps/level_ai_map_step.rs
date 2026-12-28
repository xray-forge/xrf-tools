use xray_editable_level::EditableAiMapTool;
use xray_level::{LevelAiFile, LevelAiIdentity, LevelAiNodes};
use xrf_error::XrfResult;

use crate::parts::level_ai_map_conversion::LevelAiMapConversion;
use crate::provenance::level_scene_inference::LevelSceneInference;
use crate::scene::level_decompile_options::LevelDecompileOptions;
use crate::scene::level_scene_draft::LevelSceneDraft;
use crate::scene::level_scene_sources::LevelSceneSources;
use crate::scene::steps::level_scene_step::LevelSceneStep;

/// Decompiles `level.ai` into the AI map tool ([`LevelAiMapConversion`]).
pub(crate) struct LevelAiMapStep;

impl LevelSceneStep for LevelAiMapStep {
  const FILES: &'static [&'static str] = &[LevelAiFile::FILE_NAME];

  fn decompile(
    sources: &mut LevelSceneSources,
    _options: &LevelDecompileOptions,
    draft: &mut LevelSceneDraft,
  ) -> XrfResult {
    let Some((file, nodes)): Option<(LevelAiFile, LevelAiNodes)> =
      sources.take_read(LevelAiFile::FILE_NAME, LevelAiFile::read_with_nodes_from_bytes)?
    else {
      return Ok(());
    };
    let tool: EditableAiMapTool = LevelAiMapConversion::decompile(&file.header, nodes.iter_nodes());

    draft.ai_map = Some(LevelAiIdentity::of(&file.header, nodes.iter_nodes()));
    draft.infer_if(!tool.nodes.is_empty(), &[LevelSceneInference::AiMapSettings]);
    draft.add(tool.to_scene_tool(draft.context.guid)?, Self::FILES, sources);

    Ok(())
  }
}
