use xrf_error::{XrfError, XrfResult};
use xrf_spawn::GraphCrossTableCell;

use crate::map::spawn_ai_map::SpawnAiMap;

/// A level's cross table, `CGameGraphBuilder::build_cross_table`: for every AI node, the game vertex whose graph point
/// reaches it first in link steps, and how far.
///
/// Each graph point in turn floods breadth first from its node, taking only nodes strictly nearer than their owner so
/// far, so a tie stays with the earlier point; a point always takes its own node. Unreached nodes keep the first
/// vertex and a distance of `u32::MAX`. xrAI keeps a distance row per graph point (zaton: 317 rows of 1.85 M), but
/// reads back only the owner's distance, so this keeps that alone.
pub struct SpawnCrossTable;

impl SpawnCrossTable {
  /// The cells of a level's cross table for graph points on `nodes`, in vertex order, vertices numbered from 0.
  ///
  /// # Errors
  ///
  /// Returns an error when there are more graph points than a game vertex id holds, or a node is not one of the map's.
  pub fn build(map: &SpawnAiMap, nodes: &[u32]) -> XrfResult<Vec<GraphCrossTableCell>> {
    let count: usize = map.get_node_count();

    if nodes.len() > usize::from(u16::MAX) + 1 {
      return Err(XrfError::invalid(format!(
        "A level of {} graph points is past the 65,536 game vertices a cross table names",
        nodes.len()
      )));
    }

    if let Some(node) = nodes.iter().find(|node| **node as usize >= count) {
      return Err(XrfError::invalid(format!(
        "A graph point stands on node {node} of a map of {count}"
      )));
    }

    // One flood from every graph point at once, a layer a step, gives what xrAI's flood from each point in turn gives:
    // a node takes the point fewest links away, the lowest-numbered of those as near, since a later point takes a node
    // only where strictly nearer. Nodes no point reaches keep vertex 0 and no distance, as `fill_marks` leaves them.
    let mut owners: Vec<u16> = vec![0; count];
    let mut owner_distances: Vec<u32> = vec![u32::MAX; count];
    let (mut fringe, mut next_fringe): (Vec<u32>, Vec<u32>) = (Vec::new(), Vec::new());

    for (vertex, start) in nodes.iter().enumerate() {
      if owner_distances[*start as usize] == u32::MAX {
        owners[*start as usize] = vertex as u16;
        owner_distances[*start as usize] = 0;
        fringe.push(*start);
      }
    }

    let mut distance: u32 = 0;

    while !fringe.is_empty() {
      for node in &fringe {
        let owner: u16 = owners[*node as usize];

        for next in map.get_neighbours(*node) {
          let next_index: usize = next as usize;

          if owner_distances[next_index] == u32::MAX {
            owners[next_index] = owner;
            owner_distances[next_index] = distance + 1;
            next_fringe.push(next);
          } else if owner_distances[next_index] == distance + 1 && owners[next_index] > owner {
            owners[next_index] = owner;
          }
        }
      }

      fringe.clear();
      std::mem::swap(&mut fringe, &mut next_fringe);
      distance += 1;
    }

    // `recursive_update` forgets the owner at a point's own node, so of points sharing a node the last keeps it, though
    // its neighbours stay the first's.
    for (vertex, start) in nodes.iter().enumerate() {
      owners[*start as usize] = vertex as u16;
    }

    let cell_size: f32 = map.get_header().size;

    Ok(
      owners
        .into_iter()
        .zip(owner_distances)
        .map(|(game_vertex_id, distance)| GraphCrossTableCell {
          game_vertex_id,
          distance: distance as f32 * cell_size,
        })
        .collect(),
    )
  }
}
