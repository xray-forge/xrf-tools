use xrf_math::Vector3d;

use crate::object::way::editable_way_link::EditableWayLink;

/// Point of a way, `CWayPoint`.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableWayPoint {
  /// Name, unique within its way; the editor numbers new ones from `wp00`.
  pub name: String,
  pub position: Vector3d,
  /// Flags whose meaning the scripts define.
  pub flags: u32,
  pub selected: bool,
  /// Links in the editor's order.
  pub links: Vec<EditableWayLink>,
}
