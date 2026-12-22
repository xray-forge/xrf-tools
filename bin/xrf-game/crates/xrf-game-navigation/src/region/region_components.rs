use crate::region::adjacency_list::AdjacencyList;

/// The strongly connected components of a region graph, found by Tarjan's algorithm: a walk between two regions of one
/// component is always possible both ways, while a drop no link leads back up joins two components one way.
pub(crate) struct RegionComponents {
  /// Component of each region, numbered after every component it leads to.
  pub(crate) of_regions: Vec<u32>,
  /// Which components each leads to.
  pub(crate) links: AdjacencyList,
}

impl RegionComponents {
  /// The component, or the place in the order visited, of a region without one yet.
  const NONE: u32 = u32::MAX;

  /// Finds the components of a graph of `count` regions linked by `links`.
  pub(crate) fn find(count: usize, links: &AdjacencyList) -> Self {
    let mut of_regions: Vec<u32> = vec![Self::NONE; count];
    // Each region's place in the order visited, and the earliest place still open it leads back to.
    let mut places: Vec<u32> = vec![Self::NONE; count];
    let mut lowest: Vec<u32> = vec![0; count];
    let mut open: Vec<u32> = Vec::new();
    // Regions being visited, each with how many of its links are done, in place of a recursion as deep as the level.
    let mut visits: Vec<Visit> = Vec::new();
    let (mut visited, mut components): (u32, u32) = (0, 0);

    for root in 0..count as u32 {
      if places[root as usize] != Self::NONE {
        continue;
      }

      visits.push(Visit { region: root, done: 0 });

      while let Some(visit) = visits.last_mut() {
        let region: u32 = visit.region;
        let at: usize = region as usize;

        if places[at] == Self::NONE {
          places[at] = visited;
          lowest[at] = visited;
          visited += 1;
          open.push(region);
        }

        if let Some(to) = links.get(region).get(visit.done) {
          visit.done += 1;

          if places[*to as usize] == Self::NONE {
            visits.push(Visit { region: *to, done: 0 });
          } else if of_regions[*to as usize] == Self::NONE {
            lowest[at] = lowest[at].min(places[*to as usize]);
          }

          continue;
        }

        visits.pop();

        if let Some(from) = visits.last() {
          let from: usize = from.region as usize;

          lowest[from] = lowest[from].min(lowest[at]);
        }

        if lowest[at] == places[at] {
          while let Some(member) = open.pop() {
            of_regions[member as usize] = components;

            if member == region {
              break;
            }
          }

          components += 1;
        }
      }
    }

    let links: Vec<u64> = (0..count as u32)
      .flat_map(|region| links.get(region).iter().map(move |to| (region, *to)))
      .map(|(from, to)| (of_regions[from as usize], of_regions[to as usize]))
      .filter(|(from, to)| from != to)
      .map(|(from, to)| AdjacencyList::pack(from, to))
      .collect();

    Self {
      links: AdjacencyList::new(components as usize, links),
      of_regions,
    }
  }
}

/// A region whose links are being followed.
struct Visit {
  region: u32,
  /// How many of its links were followed.
  done: usize,
}
