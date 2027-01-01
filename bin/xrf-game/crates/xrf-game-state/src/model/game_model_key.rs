/// Key of a subscribed model: the table stamps, the direct values (as bits) and the store row ticks it is built from,
/// each in read order.
///
/// Values are read directly where their row changes far more often than they do, or where they change as time passes
/// and their row does not. An absent row is `None`.
///
/// Keys are found between steps and a whole step stamps one tick, so a row written since the last key carries another.
/// What writes rows between steps, as the fitting of a loaded save does, stamps the tick stepped last.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameModelKey {
  stamps: Vec<u64>,
  values: Vec<u64>,
  rows: Vec<Option<u64>>,
}

impl GameModelKey {
  /// Creates the key of tables stamped `stamps` and rows changed at `rows`, without direct values.
  pub(crate) fn new(stamps: Vec<u64>, rows: Vec<Option<u64>>) -> Self {
    Self {
      stamps,
      values: Vec::new(),
      rows,
    }
  }

  /// Returns the key with the direct `values`.
  pub(crate) fn with_values(self, values: Vec<u64>) -> Self {
    Self { values, ..self }
  }
}
