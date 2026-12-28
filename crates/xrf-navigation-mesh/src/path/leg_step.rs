/// Way a leg leads to one of its places.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum LegStep {
  /// None: the leg starts here.
  #[default]
  Start,
  /// Through the mesh's portal of this place in its list.
  Portal(u32),
  /// Down the mesh's link of this place in its list.
  Drop(u32),
  /// Over open ground to the leg's goal.
  Goal,
}
