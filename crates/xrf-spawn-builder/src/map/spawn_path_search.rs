use crate::map::spawn_ai_map::SpawnAiMap;

/// A visited node, `CGraphVertex` in the bucket list's storage.
#[derive(Clone, Copy)]
struct SearchNode {
  /// Number of the search that visited the node; an older number means unvisited.
  search: u32,
  g: f32,
  h: f32,
  f: f32,
  parent: u32,
  is_open: bool,
  bucket: u32,
  previous: u32,
  next: u32,
}

/// Level path search of xrAI, `CAStar` over `CLevelGraph` with the straight line path manager. Buffers are reused
/// across searches.
///
/// The path decides an edge's weight, so every rule matches xrAI's, ties included:
/// - A step costs the size of a cell.
/// - The estimate is twice the cell size times the Manhattan distance in cells to the goal, measured from the expanded
///   node rather than the neighbour. It is not admissible, and closed nodes are never reopened.
/// - The open list is `CDataStorageBucketList`: 8,192 buckets over `f` from 0 to 1,000, each sorted by `f` with a new
///   node ahead of equals.
pub(crate) struct SpawnPathSearch {
  nodes: Vec<SearchNode>,
  buckets: Vec<u32>,
  search: u32,
  minimum_bucket: usize,
}

impl SpawnPathSearch {
  const BUCKETS: usize = 8 * 1024;
  const MAX_BUCKET_VALUE: f32 = 1000.0;
  /// `SStraightLineParams::max_range`: the search fails when its best `f` reaches it.
  pub(crate) const MAX_RANGE: f32 = 6000.0;
  const NONE: u32 = u32::MAX;

  pub(crate) fn new(map: &SpawnAiMap) -> Self {
    Self {
      nodes: vec![
        SearchNode {
          search: 0,
          g: 0.0,
          h: 0.0,
          f: 0.0,
          parent: Self::NONE,
          is_open: false,
          bucket: 0,
          previous: Self::NONE,
          next: Self::NONE,
        };
        map.get_node_count()
      ],
      buckets: vec![Self::NONE; Self::BUCKETS],
      search: 0,
      minimum_bucket: Self::BUCKETS,
    }
  }

  /// Finds the path from `start` to `goal`, both included; `None` when the search fails.
  pub(crate) fn find(&mut self, map: &SpawnAiMap, start: u32, goal: u32) -> Option<Vec<u32>> {
    self.begin();

    let cell: f32 = map.get_header().size;
    let goal_cell: (i64, i64) = map.get_node_cell(goal);
    // Estimate shared by all neighbours of the expanded node (`x1`, `z1`).
    let estimate = |from: (i64, i64)| 2.0 * cell * ((goal_cell.0 - from.0).abs() + (goal_cell.1 - from.1).abs()) as f32;
    let first_estimate: f32 = estimate(map.get_node_cell(start));

    self.visit(start, 0.0, first_estimate, Self::NONE);

    while self.advance_minimum() {
      let best: u32 = self.buckets[self.minimum_bucket];

      if self.nodes[best as usize].f >= Self::MAX_RANGE {
        return None;
      }

      if best == goal {
        return Some(self.get_path(goal));
      }

      self.pop_best();
      self.expand(map, best, estimate(map.get_node_cell(best)), |_| true);
    }

    None
  }

  /// Floods the map from `start` (`CLevelFlooderPathManager`) and returns the closed nodes in order, `start` first.
  ///
  /// Reaches only nodes whose cell is within `radius` of the cell of `start`, compared in whole cells:
  /// `iFloor(radius² / cell² + 0.5)`.
  pub(crate) fn flood(&mut self, map: &SpawnAiMap, start: u32, radius: f32) -> Vec<u32> {
    self.begin();

    let cell: f32 = map.get_header().size;
    let limit: i64 = (radius * radius / (cell * cell) + 0.5).floor() as i64;
    let origin: (i64, i64) = map.get_node_cell(start);
    let mut closed: Vec<u32> = Vec::new();

    self.visit(start, 0.0, 0.0, Self::NONE);

    while self.advance_minimum() {
      let best: u32 = self.buckets[self.minimum_bucket];

      closed.push(best);
      self.pop_best();
      self.expand(map, best, 0.0, |node| {
        let (x, z) = map.get_node_cell(node);

        (x - origin.0) * (x - origin.0) + (z - origin.1) * (z - origin.1) <= limit
      });
    }

    closed
  }

  /// Starts a search with no visited nodes and empty buckets.
  fn begin(&mut self) {
    self.search += 1;
    self.buckets.fill(Self::NONE);
    self.minimum_bucket = Self::BUCKETS;
  }

  /// Expands the closed node `best`: opens each new accessible neighbour with estimate `h` and relinks an open one now
  /// reached by a shorter path.
  fn expand(&mut self, map: &SpawnAiMap, best: u32, h: f32, is_accessible: impl Fn(u32) -> bool) {
    let g: f32 = self.nodes[best as usize].g + map.get_header().size;

    for neighbour in map.get_neighbours(best) {
      if !is_accessible(neighbour) {
        continue;
      }

      let node: SearchNode = self.nodes[neighbour as usize];

      if node.search != self.search {
        self.visit(neighbour, g, h, best);
      } else if node.is_open && node.g > g {
        self.unlink(neighbour);

        let node: &mut SearchNode = &mut self.nodes[neighbour as usize];

        node.g = g;
        node.f = g + node.h;
        node.parent = best;
        self.link(neighbour);
      }
    }
  }

  /// Visits a node for the first time and opens it.
  fn visit(&mut self, index: u32, g: f32, h: f32, parent: u32) {
    self.nodes[index as usize] = SearchNode {
      search: self.search,
      g,
      h,
      f: g + h,
      parent,
      is_open: true,
      bucket: 0,
      previous: Self::NONE,
      next: Self::NONE,
    };
    self.link(index);
  }

  /// Returns the bucket for `f` (`compute_bucket_id`).
  fn get_bucket(f: f32) -> usize {
    if f >= Self::MAX_BUCKET_VALUE {
      Self::BUCKETS - 1
    } else if f <= 0.0 {
      0
    } else {
      (Self::BUCKETS as f32 * f / Self::MAX_BUCKET_VALUE) as usize
    }
  }

  /// Links a node into the bucket of its `f` (`add_to_bucket`), ahead of the first node whose `f` is not smaller.
  fn link(&mut self, index: u32) {
    let f: f32 = self.nodes[index as usize].f;
    let bucket: usize = Self::get_bucket(f);

    self.minimum_bucket = self.minimum_bucket.min(bucket);
    self.nodes[index as usize].bucket = bucket as u32;

    let (mut previous, mut next): (u32, u32) = (Self::NONE, self.buckets[bucket]);

    while next != Self::NONE && self.nodes[next as usize].f < f {
      previous = next;
      next = self.nodes[next as usize].next;
    }

    self.nodes[index as usize].previous = previous;
    self.nodes[index as usize].next = next;

    if next != Self::NONE {
      self.nodes[next as usize].previous = index;
    }

    if previous == Self::NONE {
      self.buckets[bucket] = index;
    } else {
      self.nodes[previous as usize].next = index;
    }
  }

  /// Removes a node from its bucket.
  fn unlink(&mut self, index: u32) {
    let SearchNode {
      previous, next, bucket, ..
    } = self.nodes[index as usize];

    if previous == Self::NONE {
      self.buckets[bucket as usize] = next;
    } else {
      self.nodes[previous as usize].next = next;
    }

    if next != Self::NONE {
      self.nodes[next as usize].previous = previous;
    }
  }

  /// Closes the best node, the first of the lowest bucket.
  fn pop_best(&mut self) {
    let best: u32 = self.buckets[self.minimum_bucket];

    self.unlink(best);
    self.nodes[best as usize].is_open = false;
  }

  /// Advances to the lowest non-empty bucket (`is_opened_empty`); returns false when none is left.
  fn advance_minimum(&mut self) -> bool {
    while self.minimum_bucket < Self::BUCKETS && self.buckets[self.minimum_bucket] == Self::NONE {
      self.minimum_bucket += 1;
    }

    self.minimum_bucket < Self::BUCKETS
  }

  /// Returns the path to the goal in walking order, by following parents (`get_node_path`).
  fn get_path(&self, goal: u32) -> Vec<u32> {
    let mut path: Vec<u32> = Vec::new();
    let mut node: u32 = goal;

    while node != Self::NONE {
      path.push(node);
      node = self.nodes[node as usize].parent;
    }

    path.reverse();
    path
  }
}
