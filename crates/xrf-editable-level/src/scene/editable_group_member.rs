/// Member of a group, `[object_N_ingroup_M]`, read as its own class's type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableGroupMember<T> {
  /// Name of the group.
  pub group: String,
  pub object: T,
}
