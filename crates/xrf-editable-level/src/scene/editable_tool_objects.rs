use xrf_error::XrfResult;

use crate::level::editable_level_guid::EditableLevelGuid;
use crate::object::editable_tool_object::EditableToolObject;
use crate::part::editable_object_part::EditableObjectPart;
use crate::scene::editable_group_member::EditableGroupMember;
use crate::scene::editable_group_tool::EditableGroupTool;
use crate::scene::editable_level_scene::EditableLevelScene;
use crate::scene::editable_tool_objects_read::EditableToolObjectsRead;

/// Objects of one tool in the editor's load order: group members of the tool's class first, since the group tool (class
/// 0) loads first, then the tool's own part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableToolObjects<O> {
  /// Group members of the tool's class, in the group tool's file order.
  pub members: Vec<EditableGroupMember<O>>,
  /// Part of the tool, empty where the scene has no such tool.
  pub part: EditableObjectPart<O>,
}

impl<O: EditableToolObject> EditableToolObjects<O> {
  /// Reads the objects of tool `O`; a tool the scene lacks gives an empty part under `guid`.
  ///
  /// # Errors
  ///
  /// Fails as [`EditableObjectPart::read_from_scene_tool`] and [`EditableGroupTool::read_grouped_members`] do.
  pub fn read(scene: &EditableLevelScene, guid: EditableLevelGuid) -> XrfResult<Self> {
    Ok(Self {
      members: Self::read_members(scene)?,
      part: Self::read_part(scene, guid)?,
    })
  }

  /// Reads the objects of tool `O`, keeping the group members when the tool's own part does not read. The part is then
  /// empty under `guid`, and its error is returned beside it.
  ///
  /// The editor does the same, and members are indexed first, so no other object's index moves.
  ///
  /// # Errors
  ///
  /// Fails as [`EditableGroupTool::read_grouped_members`] does.
  pub fn read_keeping_members(
    scene: &EditableLevelScene,
    guid: EditableLevelGuid,
  ) -> XrfResult<EditableToolObjectsRead<O>> {
    let members: Vec<EditableGroupMember<O>> = Self::read_members(scene)?;

    Ok(match Self::read_part(scene, guid) {
      Ok(part) => EditableToolObjectsRead {
        objects: Self { members, part },
        part_error: None,
      },
      Err(error) => EditableToolObjectsRead {
        objects: Self {
          members,
          part: EditableObjectPart::new(guid, Vec::new()),
        },
        part_error: Some(error),
      },
    })
  }

  /// Reads the group members of the tool's class, none where the scene has no group tool.
  fn read_members(scene: &EditableLevelScene) -> XrfResult<Vec<EditableGroupMember<O>>> {
    match scene.get_tool(EditableGroupTool::TOOL_NAME) {
      Some(groups) => EditableGroupTool::read_grouped_members::<O>(groups),
      None => Ok(Vec::new()),
    }
  }

  /// Reads the tool's own part, an empty one under `guid` where the scene has no such tool.
  fn read_part(scene: &EditableLevelScene, guid: EditableLevelGuid) -> XrfResult<EditableObjectPart<O>> {
    match scene.get_tool(O::TOOL_NAME) {
      Some(tool) => EditableObjectPart::read_from_scene_tool(tool),
      None => Ok(EditableObjectPart::new(guid, Vec::new())),
    }
  }

  /// Iterates over every object in the editor's load order with its index, which identifies it in the scene.
  pub fn iter_indexed(&self) -> impl Iterator<Item = (u32, &O)> {
    (0u32..).zip(
      self
        .members
        .iter()
        .map(|member| &member.object)
        .chain(&self.part.objects),
    )
  }

  /// Converts to one part with the members' objects before the tool's own.
  pub fn into_part(self) -> EditableObjectPart<O> {
    let Self { members, mut part } = self;
    let mut objects: Vec<O> = members.into_iter().map(|member| member.object).collect();

    objects.append(&mut part.objects);
    part.objects = objects;

    part
  }
}
