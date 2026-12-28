use xray_level::{BuildAimapFile, LevelAiIdentity};

use crate::ai::ai_map_covers::AiMapCovers;
use crate::ray::ray_scene::RayScene;
use crate::ray::ray_tracing::RayTracing;

/// Input of [`crate::ai::ai_map_compiler::AiMapCompiler::compile`].
#[derive(Clone, Copy)]
pub struct AiMapRequest<'a> {
  /// Nodes the build exported, from `build.aimap`.
  pub aimap: &'a BuildAimapFile,
  pub covers: AiMapCovers,
  /// Ray model of `build.cform`, needed for [`AiMapCovers::Full`] only.
  pub scene: Option<RayScene<'a>>,
  /// Tracer of the corner nodes' rays.
  pub tracing: &'a RayTracing,
  /// Identity of the replaced `level.ai`, kept while the graph is unchanged.
  pub identity: Option<LevelAiIdentity>,
}
