/// The directed links of a graph whose nodes count from zero, each node's in one run (compressed sparse row).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct AdjacencyList {
  /// Where each node's run starts in `targets`, and past the last node where the last run ends.
  starts: Vec<u32>,
  targets: Vec<u32>,
}

impl AdjacencyList {
  /// Creates the list of a graph of `count` nodes from its links packed by [`Self::pack`], in any order and repeated
  /// as they come; each is kept once, a node's in the order of where they lead.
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

  /// Packs the link leading `from` one node `to` another, so links sort by where they start.
  pub(crate) fn pack(from: u32, to: u32) -> u64 {
    (u64::from(from) << 32) | u64::from(to)
  }

  /// Returns where `node`'s links lead; none past the nodes.
  pub(crate) fn get(&self, node: u32) -> &[u32] {
    let node: usize = node as usize;

    match (self.starts.get(node), self.starts.get(node + 1)) {
      (Some(start), Some(end)) => &self.targets[*start as usize..*end as usize],
      _ => &[],
    }
  }

  /// Bytes the list takes.
  pub(crate) fn get_size(&self) -> usize {
    (self.starts.len() + self.targets.len()) * size_of::<u32>()
  }
}
