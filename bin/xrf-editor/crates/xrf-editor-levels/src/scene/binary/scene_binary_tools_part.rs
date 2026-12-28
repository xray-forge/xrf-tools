use std::sync::Arc;

use xray_editable_level::{EditableAiMapTool, EditableDetailObjectTool, EditableSceneTool, EditableWallmarkTool};
use xrf_editor_core::session::{SessionPart, SessionSnapshot};
use xrf_error::XrfResult;

use crate::scene::{
  SceneBinaryToolDescription, SceneBinaryToolsDescription, SceneFinding, SceneFindingKind, SceneToolKind, SelectedScene,
};

/// Change event name for stale binary tool counts.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const SCENE_BINARY_TOOLS_PART: &str = "sceneBinaryTools";

/// Binary tool counts of a scene, read on first use from the parts already in memory.
///
/// Built on the pool because a large AI map is slow to read.
pub(crate) struct SceneBinaryToolsPart;

impl SessionPart for SceneBinaryToolsPart {
  type Value = Arc<SceneBinaryToolsDescription>;

  const NAME: &'static str = SCENE_BINARY_TOOLS_PART;
}

impl SceneBinaryToolsPart {
  /// Returns the open scene's binary tool counts, read on first use and kept.
  pub(crate) fn get(current: &SessionSnapshot<SelectedScene>) -> Arc<SceneBinaryToolsDescription> {
    current.parts.get_or_init::<Self>(|| Arc::new(Self::read(current)))
  }

  /// Counts every binary tool the scene has a part of, in tool order; a tool whose stream does not read becomes a
  /// finding.
  pub(crate) fn read(scene: &SelectedScene) -> SceneBinaryToolsDescription {
    xrf_profiler::scope!("scene binary tools");

    let mut description: SceneBinaryToolsDescription = SceneBinaryToolsDescription {
      tools: Vec::new(),
      findings: Vec::new(),
    };

    for kind in SceneToolKind::ALL {
      let Some(tool) = scene.scene.get_tool(kind.get_name()) else {
        continue;
      };
      let read: XrfResult<SceneBinaryToolDescription> = match kind {
        SceneToolKind::AiMap => Self::count_ai_map(tool),
        SceneToolKind::DetailObject => Self::count_detail_objects(tool),
        SceneToolKind::Wallmark => Self::count_wallmarks(tool),
        _ => continue,
      };

      match read {
        Ok(counted) => description.tools.push(counted),
        Err(error) => description.findings.push(SceneFinding {
          kind: SceneFindingKind::Unreadable,
          tool: kind.get_name().to_owned(),
          file: None,
          message: format!("Tool's stream does not read: {error}"),
        }),
      }
    }

    description
  }

  fn count_ai_map(tool: &EditableSceneTool) -> XrfResult<SceneBinaryToolDescription> {
    let map: EditableAiMapTool = EditableAiMapTool::read_from_scene_tool(tool)?;

    Ok(SceneBinaryToolDescription::AiMap {
      nodes: map.nodes.len() as u32,
    })
  }

  fn count_detail_objects(tool: &EditableSceneTool) -> XrfResult<SceneBinaryToolDescription> {
    let details: EditableDetailObjectTool = EditableDetailObjectTool::read_from_scene_tool(tool)?;

    Ok(SceneBinaryToolDescription::DetailObject {
      objects: details.objects.len() as u32,
      slots: details.slots.len() as u32,
    })
  }

  fn count_wallmarks(tool: &EditableSceneTool) -> XrfResult<SceneBinaryToolDescription> {
    let wallmarks: EditableWallmarkTool = EditableWallmarkTool::read_from_scene_tool(tool)?;

    Ok(SceneBinaryToolDescription::Wallmark {
      slots: wallmarks.slots.len() as u32,
      marks: wallmarks.slots.iter().map(|slot| slot.marks.len() as u32).sum(),
    })
  }
}
