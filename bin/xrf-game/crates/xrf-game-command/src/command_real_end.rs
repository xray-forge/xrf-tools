/// One end of a real number's bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CommandRealEnd {
  /// Not declared: only the type's range limits it, which refusals, help and schemas do not name.
  Undeclared,
  /// Included in the bounds (`min = ..`, `max = ..`).
  Closed(f64),
  /// Excluded from the bounds (`above = ..`, `below = ..`).
  Open(f64),
}
