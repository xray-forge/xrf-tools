use xrf_error::XrfError;

use crate::scene::editable_tool_objects::EditableToolObjects;

/// Result of [`EditableToolObjects::read_keeping_members`].
#[derive(Debug)]
pub struct EditableToolObjectsRead<O> {
  /// Group members and the tool's own part, empty where it did not read.
  pub objects: EditableToolObjects<O>,
  /// Error of the tool's own part, `None` where it read.
  pub part_error: Option<XrfError>,
}
