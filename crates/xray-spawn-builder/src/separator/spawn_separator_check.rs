use xray_level::LevelAiParts;
use xray_spawn::AlifeObject;
use xrf_collections::VecDeque;
use xrf_job::parallel::prelude::*;
use xrf_math::Aabb;

use crate::map::spawn_ai_map::SpawnAiMap;
use crate::separator::spawn_restrictor::SpawnRestrictor;
use crate::separator::spawn_separator_cut::SpawnSeparatorCut;

/// Finds flagged restrictors whose border, the nodes only partly inside, cuts AI map nodes off
/// (`CSpaceRestrictorWrapper::verify_connectivity`).
///
/// Each connected part of the map that the border touches is flooded into pieces around the border. The cut is every
/// node outside the restrictor that is not in the largest piece of its part.
///
/// GSC's check floods once, up to 6,000 m, from the first node outside the restrictor. It also fires on parts that were
/// already separate and on nodes it counts twice.
pub struct SpawnSeparatorCheck<'a> {
  map: &'a SpawnAiMap,
  /// Part of each node, named by the part's lowest node ([`LevelAiParts`]).
  parts: Vec<u32>,
}

impl<'a> SpawnSeparatorCheck<'a> {
  /// Marks a node in no piece: on the border, enclosed by it, or in an untouched part.
  const NO_PIECE: u32 = u32::MAX;

  pub fn new(map: &'a SpawnAiMap) -> Self {
    // The map holds exactly as many nodes as its header counts.
    let count: u32 = map.get_header().count;
    let mut parts: LevelAiParts = LevelAiParts::new(count);

    for node in 0..count {
      for neighbour in map.get_neighbours(node) {
        parts.join(node, neighbour);
      }
    }

    Self {
      map,
      parts: parts.into_names(),
    }
  }

  /// Returns the cuts of the flagged restrictors among `objects`, in object order; `level` names the level in each cut.
  pub fn find_cuts(&self, level: &str, objects: &[AlifeObject]) -> Vec<SpawnSeparatorCut> {
    let restrictors: Vec<SpawnRestrictor> = objects.iter().filter_map(SpawnRestrictor::from_object).collect();

    restrictors
      .par_iter()
      .filter_map(|restrictor| self.find_cut(level, restrictor))
      .collect()
  }

  fn find_cut(&self, level: &str, restrictor: &SpawnRestrictor) -> Option<SpawnSeparatorCut> {
    let bounds: Aabb = restrictor.get_bounds()?;
    let nodes: u32 = self.map.get_header().count;
    let count: usize = self.map.get_node_count();
    let mut is_held: Vec<bool> = vec![false; count];
    let mut is_border: Vec<bool> = vec![false; count];
    let mut touched: Vec<u32> = Vec::new();

    for node in self.map.get_nodes_within(&bounds) {
      let held: u8 = restrictor.count_held_points(self.map, node);

      is_held[node as usize] = held > 0;

      if held > 0 && held < SpawnRestrictor::NODE_POINTS {
        is_border[node as usize] = true;
        touched.push(self.parts[node as usize]);
      }
    }

    if touched.is_empty() {
      return None;
    }

    touched.sort_unstable();
    touched.dedup();

    let is_touched = |node: usize| touched.binary_search(&self.parts[node]).is_ok();
    // Piece of each flooded node; a piece's size counts only nodes outside the restrictor.
    let mut pieces: Vec<u32> = vec![Self::NO_PIECE; count];
    let mut piece_sizes: Vec<u32> = Vec::new();
    let mut piece_parts: Vec<u32> = Vec::new();
    let mut queue: VecDeque<u32> = VecDeque::new();
    let mut next_piece: u32 = 0;

    for start in 0..nodes {
      let index: usize = start as usize;

      if is_held[index] || pieces[index] != Self::NO_PIECE || !is_touched(index) {
        continue;
      }

      let piece: u32 = next_piece;
      let mut size: u32 = 0;

      next_piece += 1;
      pieces[index] = piece;
      queue.push_back(start);

      while let Some(node) = queue.pop_front() {
        size += u32::from(!is_held[node as usize]);

        for neighbour in self.map.get_neighbours(node) {
          if pieces[neighbour as usize] == Self::NO_PIECE && !is_border[neighbour as usize] {
            pieces[neighbour as usize] = piece;
            queue.push_back(neighbour);
          }
        }
      }

      piece_sizes.push(size);
      piece_parts.push(self.parts[index]);
    }

    // The largest piece of each part stays, the first of equals; the others are cut off.
    let mut kept: Vec<u32> = Vec::with_capacity(touched.len());

    for part in &touched {
      kept.extend(
        (0..next_piece)
          .filter(|piece| piece_parts[*piece as usize] == *part)
          .max_by_key(|piece| (piece_sizes[*piece as usize], std::cmp::Reverse(*piece))),
      );
    }

    let mut cut = (0..nodes).filter(|node| {
      let node: usize = *node as usize;

      !is_held[node] && pieces[node] != Self::NO_PIECE && !kept.contains(&pieces[node])
    });
    let first: u32 = cut.next()?;

    Some(SpawnSeparatorCut {
      level: level.to_owned(),
      restrictor: restrictor.name.clone(),
      nodes: cut.fold(1, |nodes, _| nodes + 1),
      first_node: first,
      first_position: self.map.get_node_position(first),
    })
  }
}
