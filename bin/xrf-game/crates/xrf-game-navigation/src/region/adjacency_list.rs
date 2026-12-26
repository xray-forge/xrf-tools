/// Directed links of a graph whose nodes count from zero, each node's in one run (compressed sparse row).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct AdjacencyList {
  /// Start of each node's run in `targets`, and the end of the last run.
  starts: Vec<u32>,
  targets: Vec<u32>,
}

impl AdjacencyList {
  /// Creates the list of a graph of `count` nodes from links packed by [`Self::pack`], in any order.
  ///
  /// Repeated links are kept once, and a node's links are sorted by target.
  pub(crate) fn new(count: usize, mut links: Vec<u64>) -> Self {
    links.sort_unstable();
    links.dedup();

    let mut starts: Vec<u32> = Vec::with_capacity(count + 1);
    let mut targets: Vec<u32> = Vec::with_capacity(links.len());

    starts.push(0);

    for link in links {
      let (from, to): (usize, u32) = ((link >> 32) as usize, link as u32);

      while starts.len() <= from {
        starts.push(targets.len() as u32);
      }

      targets.push(to);
    }

    starts.resize(count + 1, targets.len() as u32);

    Self { starts, targets }
  }

  /// Packs the link from node `from` to node `to`, so that links sort by their start.
  pub(crate) fn pack(from: u32, to: u32) -> u64 {
    (u64::from(from) << 32) | u64::from(to)
  }

  /// Returns the targets of `node`'s links, or none past the nodes.
  pub(crate) fn get(&self, node: u32) -> &[u32] {
    let node: usize = node as usize;

    match (self.starts.get(node), self.starts.get(node + 1)) {
      (Some(start), Some(end)) => &self.targets[*start as usize..*end as usize],
      _ => &[],
    }
  }

  /// Returns the size of the list in bytes.
  pub(crate) fn get_size(&self) -> usize {
    (self.starts.len() + self.targets.len()) * size_of::<u32>()
  }
}
