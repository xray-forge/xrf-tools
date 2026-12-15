/// One end of a real number's bounds: one its declaration states, taken itself or only a value inside it, or none, its
/// type's own range alone holding it, which no refusal, help or schema names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CommandRealEnd {
  /// None declared: only its type's own range holds it.
  Undeclared,
  /// Taken itself (`min = ..`, `max = ..`).
  Closed(f64),
  /// Refused itself, only a value inside it taken (`above = ..`, `below = ..`).
  Open(f64),
}
