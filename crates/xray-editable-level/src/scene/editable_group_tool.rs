use xrf_error::{XrfError, XrfResult};
use xrf_ini::IniSection;

use crate::object::editable_custom_object::EditableCustomObject;
use crate::object::editable_tool_object::EditableToolObject;
use crate::part::editable_level_part::EditableLevelPart;
use crate::part::editable_part_object::EditablePartObject;
use crate::part::editable_text_part::EditableTextPart;
use crate::scene::editable_group_member::EditableGroupMember;
use crate::scene::editable_scene_tool::EditableSceneTool;

/// Reader of the group tool's parts, `group.part` and on (`ESceneGroupTool`).
///
/// Each group is an `[object_N]` of class 0, and its members are `[object_N_ingroup_M]` with their own named sections.
/// A member keeps its world transform, and the editor loads it into its own tool's list.
pub struct EditableGroupTool;

impl EditableGroupTool {
  /// Name of the tool and of its files.
  pub const TOOL_NAME: &'static str = "group";

  /// `OBJCLASS_GROUP`, the class of every group.
  pub const CLASS_ID: i32 = 0;

  /// Text between the group's section name and the member's index.
  const MEMBER_INFIX: &'static str = "_ingroup_";

  /// Key of a group's member count; the editor loads members `0..count` (`EScene::ReadObjectsLTX`).
  pub const MEMBER_COUNT_KEY: &'static str = "ingroup_count";

  /// Reads every group in file order, as [`EditableCustomObject`].
  ///
  /// # Errors
  ///
  /// Returns an error when the tool holds a binary part, a part's objects do not read, or a group does not read.
  pub fn read_groups(tool: &EditableSceneTool) -> XrfResult<Vec<EditableCustomObject>> {
    let mut groups: Vec<EditableCustomObject> = Vec::new();

    for part in Self::get_text_parts(tool)? {
      for group in part.get_objects()? {
        groups.push(EditableCustomObject::read_from_section(group.section)?);
      }
    }

    Ok(groups)
  }

  /// Reads every group member of class `T` with its group's name, in the editor's order: groups in file order, then
  /// members `0..ingroup_count`.
  ///
  /// # Errors
  ///
  /// Returns an error when the tool holds a binary part, a part's objects do not read, a group lacks its member count
  /// or a counted member, a member section stands past the count (which the editor would leave out), or a member's
  /// class, a member of class `T` or its group's name does not read.
  pub fn read_grouped_members<T: EditableToolObject>(
    tool: &EditableSceneTool,
  ) -> XrfResult<Vec<EditableGroupMember<T>>> {
    let mut members: Vec<EditableGroupMember<T>> = Vec::new();

    for part in Self::get_text_parts(tool)? {
      for group in part.get_objects()? {
        for member in Self::get_members(&group)? {
          if member.get_class_id()? == T::CLASS_ID {
            members.push(EditableGroupMember {
              group: group.get_name()?.to_owned(),
              object: T::read_from_object(&member)?,
            });
          }
        }
      }
    }

    Ok(members)
  }

  /// Returns the members of `group`, `[<group>_ingroup_<i>]` for `i` in `0..ingroup_count`.
  fn get_members<'a>(group: &EditablePartObject<'a>) -> XrfResult<Vec<EditablePartObject<'a>>> {
    let count: usize = group.section.get_parsed(Self::MEMBER_COUNT_KEY)?;
    let prefix: String = format!("{}{}", group.section.get_name(), Self::MEMBER_INFIX);

    if let Some(stale) = group
      .children
      .iter()
      .find(|section| Self::get_member_index(&prefix, section.get_name()).is_some_and(|index| index >= count))
    {
      return Err(XrfError::invalid(format!(
        "Group [{}] counts {count} members but holds [{}] past them, which the editor leaves out",
        group.section.get_name(),
        stale.get_name()
      )));
    }

    // Each member needs its own section, so the count is checked against them before anything is reserved.
    if count > group.children.len() {
      return Err(XrfError::invalid(format!(
        "Group [{}] counts {count} members but holds only {} sections after it",
        group.section.get_name(),
        group.children.len()
      )));
    }

    (0..count)
      .map(|index| {
        let name: String = format!("{prefix}{index}");
        let section = group
          .children
          .iter()
          .find(|section| section.get_name() == name)
          .copied()
          .ok_or_else(|| {
            XrfError::invalid(format!(
              "Group [{}] counts {count} members but has no [{name}]",
              group.section.get_name()
            ))
          })?;

        Ok(EditablePartObject {
          index,
          section,
          children: Self::get_member_children(&group.children, section.get_name()),
        })
      })
      .collect()
  }

  /// Returns the tool's parts, failing on a binary one.
  fn get_text_parts(tool: &EditableSceneTool) -> XrfResult<Vec<&EditableTextPart>> {
    tool
      .parts
      .iter()
      .map(|part| match part {
        EditableLevelPart::Text(part) => Ok(part),
        EditableLevelPart::Binary(_) => Err(XrfError::invalid(format!(
          "Scene tool '{}' holds a binary part, where groups are text",
          tool.name
        ))),
      })
      .collect()
  }

  /// Parses the index of a member section, `<prefix><digits>`, or `None` for any other section, such as a member's own
  /// `<prefix><digits>_spawndata`.
  fn get_member_index(prefix: &str, name: &str) -> Option<usize> {
    name
      .strip_prefix(prefix)
      .filter(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
      .and_then(|digits| digits.parse().ok())
  }

  /// Returns the sections named after a member, `<member>_<suffix>`.
  fn get_member_children<'a>(sections: &[&'a IniSection], member: &str) -> Vec<&'a IniSection> {
    sections
      .iter()
      .filter(|section| {
        section
          .get_name()
          .strip_prefix(member)
          .is_some_and(|rest| rest.starts_with('_'))
      })
      .copied()
      .collect()
  }
}
