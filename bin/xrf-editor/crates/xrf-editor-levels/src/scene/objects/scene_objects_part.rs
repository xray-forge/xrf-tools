use std::sync::Arc;

use xray_editable_level::{
  EditableFogVolumeObject, EditableGlowObject, EditableGroupTool, EditableLightObject, EditableParticleObject,
  EditablePortalObject, EditableSceneObject, EditableSectorObject, EditableShapeObject, EditableSoundEnvironmentObject,
  EditableSoundSourceObject, EditableSpawnPointObject, EditableToolObjects, EditableToolObjectsRead, EditableWayObject,
};
use xrf_collections::HashMap;
use xrf_editor_core::session::{SessionPart, SessionSnapshot};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XraySearch;

use crate::scene::{
  SceneFinding, SceneFindingKind, SceneObjectDescription, SceneObjectId, SceneObjectProperties,
  SceneObjectToolDescription, SceneObjectsDescription, SceneToolKind, SceneToolObject, SelectedScene,
};

/// Change event name for stale scene objects.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const SCENE_OBJECTS_PART: &str = "sceneObjects";

/// Typed objects of a scene's object tools, read on first use from the parts already in memory.
///
/// Library object lookups are recorded, so an `.object` added or removed makes this part stale and not the scene.
pub(crate) struct SceneObjectsPart;

impl SessionPart for SceneObjectsPart {
  type Value = Arc<SceneObjectsDescription>;

  const NAME: &'static str = SCENE_OBJECTS_PART;
}

impl SceneObjectsPart {
  /// Returns the open scene's objects, read on first use and kept. `objects` is a search of the scene's objects roots.
  pub(crate) fn get(current: &SessionSnapshot<SelectedScene>, objects: &XraySearch) -> Arc<SceneObjectsDescription> {
    current
      .parts
      .get_or_record::<Self>(objects, |objects| Arc::new(Self::read(current, objects)))
  }

  /// Reads every object tool's objects, in the editor's tool order.
  ///
  /// A tool whose group members do not read becomes a finding, as the editor fails that tool and loads the rest. One
  /// whose own part does not read keeps its group members and adds a finding.
  pub(crate) fn read(scene: &SelectedScene, objects: &XraySearch) -> SceneObjectsDescription {
    xrf_profiler::scope!("scene objects");

    let mut description: SceneObjectsDescription = SceneObjectsDescription {
      tools: Vec::new(),
      findings: Vec::new(),
    };

    for kind in SceneToolKind::ALL {
      let read: XrfResult<SceneToolRead> = match kind {
        SceneToolKind::SceneObject => Self::read_tool::<EditableSceneObject>(kind, scene, objects),
        SceneToolKind::Sector => Self::read_tool::<EditableSectorObject>(kind, scene, objects),
        SceneToolKind::Portal => Self::read_tool::<EditablePortalObject>(kind, scene, objects),
        SceneToolKind::Light => Self::read_tool::<EditableLightObject>(kind, scene, objects),
        SceneToolKind::Glow => Self::read_tool::<EditableGlowObject>(kind, scene, objects),
        SceneToolKind::Spawn => Self::read_tool::<EditableSpawnPointObject>(kind, scene, objects),
        SceneToolKind::Shape => Self::read_tool::<EditableShapeObject>(kind, scene, objects),
        SceneToolKind::Way => Self::read_tool::<EditableWayObject>(kind, scene, objects),
        SceneToolKind::Particle => Self::read_tool::<EditableParticleObject>(kind, scene, objects),
        SceneToolKind::SoundSource => Self::read_tool::<EditableSoundSourceObject>(kind, scene, objects),
        SceneToolKind::SoundEnvironment => Self::read_tool::<EditableSoundEnvironmentObject>(kind, scene, objects),
        SceneToolKind::FogVolume => Self::read_tool::<EditableFogVolumeObject>(kind, scene, objects),
        // Read last, because groups count the members the other tools read.
        SceneToolKind::Group => continue,
        // Binary tools keep no objects; `SceneBinaryToolsPart` counts them.
        SceneToolKind::AiMap | SceneToolKind::DetailObject | SceneToolKind::Wallmark => continue,
      };

      Self::keep(&mut description, kind, read);
    }

    let groups: XrfResult<SceneToolRead> = Self::read_groups(scene, &description.tools).map(|tool| (tool, None));

    Self::keep(&mut description, SceneToolKind::Group, groups);
    description.tools.sort_by_key(|tool| tool.tool);

    description
  }

  /// Reads one tool's objects in editor load order, group members first and named with their group, with the error of
  /// its own part when that does not read.
  ///
  /// The tool is `None` when the scene has no group member of its class and no part of `kind` that reads.
  fn read_tool<O: SceneToolObject>(
    kind: SceneToolKind,
    scene: &SelectedScene,
    objects: &XraySearch,
  ) -> XrfResult<SceneToolRead> {
    let EditableToolObjectsRead {
      objects: read,
      part_error,
    }: EditableToolObjectsRead<O> = EditableToolObjects::read_keeping_members(&scene.scene, scene.guid)?;

    if read.members.is_empty() && (part_error.is_some() || scene.scene.get_tool(O::TOOL_NAME).is_none()) {
      return Ok((None, part_error));
    }

    let mut described: Vec<SceneObjectDescription> = read
      .iter_indexed()
      .map(|(index, object)| SceneObjectDescription::of(SceneObjectId { tool: kind, index }, object, objects))
      .collect();

    for (description, member) in described.iter_mut().zip(read.members) {
      description.group = Some(member.group);
    }

    Ok((
      Some(SceneObjectToolDescription {
        tool: kind,
        objects: described,
      }),
      part_error,
    ))
  }

  /// Reads the group tool's groups, each counting the objects of `tools` that name it, or `None` when the scene has no
  /// group tool.
  fn read_groups(
    scene: &SelectedScene,
    tools: &[SceneObjectToolDescription],
  ) -> XrfResult<Option<SceneObjectToolDescription>> {
    let Some(tool) = scene.scene.get_tool(EditableGroupTool::TOOL_NAME) else {
      return Ok(None);
    };
    let mut members: HashMap<&str, u32> = HashMap::new();

    for group in tools
      .iter()
      .flat_map(|tool| &tool.objects)
      .filter_map(|object| object.group.as_deref())
    {
      *members.entry(group).or_default() += 1;
    }

    let groups: Vec<SceneObjectDescription> = (0u32..)
      .zip(EditableGroupTool::read_groups(tool)?)
      .map(|(index, group)| {
        let properties: SceneObjectProperties = SceneObjectProperties::Group {
          members: members.get(group.name.as_str()).copied().unwrap_or_default(),
        };
        let id: SceneObjectId = SceneObjectId {
          tool: SceneToolKind::Group,
          index,
        };

        SceneObjectDescription::new(id, &group, properties)
      })
      .collect();

    Ok(Some(SceneObjectToolDescription {
      tool: SceneToolKind::Group,
      objects: groups,
    }))
  }

  /// Adds the objects `read` for the tool `kind` to `description`, or a finding when they, or its own part alone, did
  /// not read.
  fn keep(description: &mut SceneObjectsDescription, kind: SceneToolKind, read: XrfResult<SceneToolRead>) {
    let message: String = match read {
      Ok((tool, part_error)) => {
        description.tools.extend(tool);

        match part_error {
          Some(error) => format!("Its own part's objects do not read: {error}"),
          None => return,
        }
      }
      Err(error) => format!("Objects do not read: {error}"),
    };

    description.findings.push(SceneFinding {
      kind: SceneFindingKind::Unreadable,
      tool: kind.get_name().to_owned(),
      file: None,
      message,
    });
  }
}

/// Objects of one tool, `None` when the scene has none, and the error of its own part.
type SceneToolRead = (Option<SceneObjectToolDescription>, Option<XrfError>);
