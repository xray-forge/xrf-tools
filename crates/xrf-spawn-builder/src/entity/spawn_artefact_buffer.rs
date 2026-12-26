/// Memory of the vector xrAI floods each anomalous zone's nodes into (`l_tpaStack`).
///
/// xrAI reuses the vector across zones without erasing it and reads past its end when a zone wants more points than its
/// flood kept. Such a zone gets nodes of an earlier zone, and the shipped spawn holds them, so the memory is modelled.
pub(crate) struct SpawnArtefactBuffer {
  /// Whole capacity of the vector.
  memory: Vec<u32>,
}

impl SpawnArtefactBuffer {
  /// `l_tpaStack.reserve(1024)`.
  const RESERVED: usize = 1024;
  /// Value of memory never written. The engine's holds arbitrary data, so results that read it cannot match.
  const UNWRITTEN: u32 = 0;

  /// Fills the vector with `flooded`, then removes the nodes `keep` refuses (`remove_if`, `erase`). Returns the number
  /// kept.
  ///
  /// Kept nodes move to the front in order; the memory after them keeps its flooded values.
  pub(crate) fn fill(&mut self, flooded: &[u32], keep: impl Fn(u32) -> bool) -> usize {
    let mut capacity: usize = self.memory.len();

    while capacity < flooded.len() {
      // VS2008's `vector` grows by half when full; memory past the old size is not carried over.
      capacity = (capacity + capacity / 2).max(capacity + 1);
      self.memory.clear();
    }

    self.memory.resize(capacity, Self::UNWRITTEN);
    self.memory[..flooded.len()].copy_from_slice(flooded);

    let mut kept: usize = 0;

    for index in 0..flooded.len() {
      let node: u32 = self.memory[index];

      if keep(node) {
        self.memory[kept] = node;
        kept += 1;
      }
    }

    kept
  }

  /// Returns the first `count` elements for shuffling.
  pub(crate) fn get_mut(&mut self, count: usize) -> &mut [u32] {
    &mut self.memory[..count]
  }

  /// Returns the first `count` elements of the memory, even past the vector's end and capacity.
  pub(crate) fn read(&mut self, count: usize) -> &[u32] {
    if self.memory.len() < count {
      self.memory.resize(count, Self::UNWRITTEN);
    }

    &self.memory[..count]
  }
}

impl Default for SpawnArtefactBuffer {
  fn default() -> Self {
    Self {
      memory: vec![Self::UNWRITTEN; Self::RESERVED],
    }
  }
}
