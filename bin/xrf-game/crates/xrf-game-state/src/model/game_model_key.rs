/// Key of a subscribed model: the table stamps, the direct values (as bits) and the store row ticks it is built from,
/// each in read order.
///
/// Values are read directly where their row changes far more often than they do, or where they change as time passes
/// and their row does not. An absent row is `None`.
///
/// `is_fresh` tells whether a row changed at or after the tick of the key. Two writes around the game time step can
/// share a tick, and equal ticks alone would miss the second. The flag turns off at the next key when nothing more is
/// written, and a later write changes the tick, so the keys differ either way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameModelKey {
  stamps: Vec<u64>,
  values: Vec<u64>,
  rows: Vec<Option<u64>>,
  is_fresh: bool,
}

impl GameModelKey {
  /// Creates the key of tables stamped `stamps` and rows changed at `rows`, found at game tick `tick`, without direct
  /// values.
  pub(crate) fn new(stamps: Vec<u64>, rows: Vec<Option<u64>>, tick: u64) -> Self {
    let is_fresh: bool = rows.iter().flatten().any(|changed| *changed >= tick);

    Self {
      stamps,
      values: Vec::new(),
      rows,
      is_fresh,
    }
  }

  /// Returns the key with the direct `values`.
  pub(crate) fn with_values(self, values: Vec<u64>) -> Self {
    Self { values, ..self }
  }
}
