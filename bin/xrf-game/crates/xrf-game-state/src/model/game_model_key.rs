/// What a subscribed model of the state is built from: the stamps of the registry tables it reads, the values it reads
/// straight from a table or row that changes far more often than they do (an item in hand, a carry boost), as bits,
/// and the change ticks of the store rows it reads, a row absent `None`, each in its read's order; and whether any of
/// those rows changed at or after the game tick the key was found at.
///
/// A row changed since the last build has a tick at or after that build's game tick, and the game tick moves within a
/// step, so a write before game time steps and one after it in the step before can share a tick. Equal ticks alone
/// would miss the second; with `is_fresh` they cannot: a row standing at the tick of one key stands before the next
/// key's, which a step always moves on, so the flag turns, and any later write moves the tick itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameModelKey {
  pub stamps: Vec<u64>,
  pub values: Vec<u64>,
  pub rows: Vec<Option<u64>>,
  pub is_fresh: bool,
}

impl GameModelKey {
  /// The key of tables stamped `stamps` and rows changed at `rows`, found at game tick `tick`, with no value read
  /// straight.
  pub fn new(stamps: Vec<u64>, rows: Vec<Option<u64>>, tick: u64) -> Self {
    let is_fresh: bool = rows.iter().flatten().any(|changed| *changed >= tick);

    Self {
      stamps,
      values: Vec::new(),
      rows,
      is_fresh,
    }
  }

  /// The key with `values` read straight.
  pub fn with_values(self, values: Vec<u64>) -> Self {
    Self { values, ..self }
  }
}
