use xrf_error::XrfError;

use crate::scene::editable_tool_objects::EditableToolObjects;

/// One object tool's objects read keeping the groups' members, and the error of the tool's own part where it did not
/// read ([`EditableToolObjects::read_keeping_members`]).
#[derive(Debug)]
pub struct EditableToolObjectsRead<O> {
  /// The members, and the tool's own part or an empty one where it did not read.
  pub objects: EditableToolObjects<O>,
  /// Why the tool's own part did not read; none where it did.
  pub part_error: Option<XrfError>,
}
