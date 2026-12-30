/// Kind of change of an effect on a creature.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EffectEventKind {
  /// Effect put on, or its changes made if it is instant.
  Applied,
  /// Effect replaced by another definition of its stack group.
  Replaced,
  /// Effect whose time ran out.
  Expired,
  /// Effect taken off before its time, or with its creature, which died or left the online world.
  Removed,
}
