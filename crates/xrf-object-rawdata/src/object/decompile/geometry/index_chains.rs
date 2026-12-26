use std::hash::Hash;

use xrf_collections::HashMap;

/// Map of keys to lists of indices, each list kept in filing order.
///
/// All lists share one array, linked entry to entry, so a key costs no list of its own. Welding and pairing file a few
/// indices under each of hundreds of thousands of keys.
pub(crate) struct IndexChains<K> {
  ends: HashMap<K, ChainEnds>,
  entries: Vec<ChainEntry>,
}

impl<K: Eq + Hash> IndexChains<K> {
  /// Value of `next` after the last entry of a key.
  const END: u32 = u32::MAX;

  /// Creates an empty map with room for `capacity` entries.
  pub(crate) fn with_capacity(capacity: usize) -> Self {
    Self {
      ends: HashMap::with_capacity(capacity),
      entries: Vec::with_capacity(capacity),
    }
  }

  /// Files `value` under `key`, after those already there.
  pub(crate) fn push(&mut self, key: K, value: u32) {
    let entry: u32 = u32::try_from(self.entries.len()).expect("fewer entries than a u32 numbers");

    self.entries.push(ChainEntry { value, next: Self::END });

    match self.ends.get_mut(&key) {
      Some(ends) => {
        self.entries[ends.last as usize].next = entry;
        ends.last = entry;
      }
      None => {
        self.ends.insert(
          key,
          ChainEnds {
            first: entry,
            last: entry,
          },
        );
      }
    }
  }

  /// Returns the values filed under `key`, in filing order.
  pub(crate) fn get(&self, key: &K) -> impl Iterator<Item = u32> + '_ {
    let mut at: u32 = self.ends.get(key).map_or(Self::END, |ends| ends.first);

    std::iter::from_fn(move || {
      (at != Self::END).then(|| {
        let entry: &ChainEntry = &self.entries[at as usize];

        at = entry.next;
        entry.value
      })
    })
  }
}

/// First and last entries of a key.
struct ChainEnds {
  first: u32,
  last: u32,
}

/// Filed value and the next entry of its key.
struct ChainEntry {
  value: u32,
  next: u32,
}
