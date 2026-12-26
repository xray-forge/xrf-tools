use xrf_math::Vector3d;
use xrf_spawn::{AlifeObject, GraphCrossTable, GraphVertex, Patrol, PatrolPoint, SpawnFile};

use crate::verify::game_spawn_difference::GameSpawnDifference;
use crate::verify::game_spawn_entity_comparer::GameSpawnEntityComparer;
use crate::verify::game_spawn_part::GameSpawnPart;
use crate::verify::spawn_node_point::SpawnNodePoint;

/// Finds differences between two spawns that change how a game starts: levels, graph, entities, artefact points and
/// patrols.
///
/// Ignores what xrAI leaves to chance: both GUIDs, the order of patrols, the game vertex of a patrol point over no
/// node, and uninitialised update fields. Also ignores rounding, the order of entities and line endings in custom data.
pub struct GameSpawnVerifier;

impl GameSpawnVerifier {
  /// Largest difference between two equal numbers; a millimetre for lengths.
  pub(super) const TOLERANCE: f64 = 0.001;

  /// Largest relative difference between two equal edge weights. Two paths of one length can go around a corner either
  /// way, and the one taken decides the weight.
  const WEIGHT_TOLERANCE: f64 = 0.01;

  /// Node of a patrol point over no node.
  const NO_NODE: u32 = u32::MAX;

  /// Returns the differences of `built` from `reference`, at most one per part.
  pub fn verify(built: &SpawnFile, reference: &SpawnFile) -> Vec<GameSpawnDifference> {
    Self::verify_opt(built, reference, |_, _| false)
  }

  /// Compares as [`Self::verify`] does, but ignores the position and direction of an entity when `is_placed_alike`
  /// returns true for its level's name and its own.
  ///
  /// Use it for objects whose placement was compared in another way, such as a breakable, which stands at a box that
  /// each build fits anew around its glass.
  pub fn verify_opt(
    built: &SpawnFile,
    reference: &SpawnFile,
    is_placed_alike: impl Fn(&str, &str) -> bool,
  ) -> Vec<GameSpawnDifference> {
    let (graph, reference_graph) = (&built.graphs, &reference.graphs);

    [
      GameSpawnPart {
        name: "levels",
        built: &graph.levels,
        reference: &reference_graph.levels,
      }
      .compare_by_name(
        |level| &level.name,
        |level, other| {
          let is_same: bool =
            level.id == other.id && level.section == other.section && Self::is_near(&level.offset, &other.offset);

          (!is_same).then(|| String::from("its id, section or offset is another"))
        },
      ),
      GameSpawnPart {
        name: "graph vertices",
        built: &graph.vertices,
        reference: &reference_graph.vertices,
      }
      .compare_by_place(|vertex, other| {
        if vertex.level_id != other.level_id || vertex.level_vertex_id != other.level_vertex_id {
          Some(format!(
            "it stands on node {} of level {}, the reference on {} of {}",
            vertex.level_vertex_id, vertex.level_id, other.level_vertex_id, other.level_id
          ))
        } else if !Self::is_near(&vertex.level_point, &other.level_point)
          || !Self::is_near(&vertex.game_point, &other.game_point)
        {
          Some(String::from("it stands elsewhere"))
        } else {
          let is_same: bool = vertex.vertex_type == other.vertex_type
            && vertex.edges_count == other.edges_count
            && vertex.level_points_count == other.level_points_count;

          (!is_same).then(|| String::from("its type, edges or level points are others"))
        }
      }),
      GameSpawnPart {
        name: "graph edges",
        built: &graph.edges,
        reference: &reference_graph.edges,
      }
      .compare_by_place(|edge, other| {
        let (weight, other_weight) = (f64::from(edge.distance), f64::from(other.distance));

        if edge.game_vertex_id != other.game_vertex_id {
          Some(format!(
            "it leads to vertex {}, the reference to {}",
            edge.game_vertex_id, other.game_vertex_id
          ))
        } else {
          ((weight - other_weight).abs() > weight.max(other_weight) * Self::WEIGHT_TOLERANCE)
            .then(|| format!("it weighs {weight}, the reference {other_weight}"))
        }
      }),
      GameSpawnPart {
        name: "level points",
        built: &graph.points,
        reference: &reference_graph.points,
      }
      .compare_by_place(|point, other| Self::compare_point(&point.into(), &other.into())),
      GameSpawnPart {
        name: "cross tables",
        built: &graph.cross_tables,
        reference: &reference_graph.cross_tables,
      }
      .compare_by_place(Self::compare_cross_tables),
      Self::verify_entities(&built.alife_spawn.objects, &reference.alife_spawn.objects, |entity| {
        Self::find_level(built, entity).is_some_and(|level| is_placed_alike(level, &entity.header.name))
      }),
      GameSpawnPart {
        name: "artefact points",
        built: &built.artefact_spawn.nodes,
        reference: &reference.artefact_spawn.nodes,
      }
      .compare_by_place(|point, other| Self::compare_point(&point.into(), &other.into())),
      GameSpawnPart {
        name: "patrols",
        built: &built.patrols.patrols,
        reference: &reference.patrols.patrols,
      }
      .compare_by_name(|patrol| &patrol.name, Self::compare_patrols),
    ]
    .into_iter()
    .flatten()
    .collect()
  }

  /// Compares entities by name as [`Self::verify`] does, ignoring the position and direction of those `is_placed_alike`
  /// accepts. Returns `None` when they are equal. Also works on the objects of a level's spawn list.
  pub fn verify_entities(
    built: &[AlifeObject],
    reference: &[AlifeObject],
    is_placed_alike: impl Fn(&AlifeObject) -> bool,
  ) -> Option<GameSpawnDifference> {
    GameSpawnPart {
      name: "entities",
      built,
      reference,
    }
    .compare_by_name(
      |entity| &entity.header.name,
      |entity, other| GameSpawnEntityComparer::compare(entity, other, is_placed_alike(entity)),
    )
  }

  /// Returns the name of the level an entity's game vertex is on; `None` when the graph lacks the vertex.
  fn find_level<'a>(spawn: &'a SpawnFile, entity: &AlifeObject) -> Option<&'a str> {
    let vertex: &GraphVertex = spawn
      .graphs
      .vertices
      .get(usize::from(entity.inherited.get_abstract()?.game_vertex_id))?;

    spawn
      .graphs
      .levels
      .iter()
      .find(|level| level.id == vertex.level_id)
      .map(|level| level.name.as_str())
  }

  fn is_near(first: &Vector3d, second: &Vector3d) -> bool {
    [(first.x, second.x), (first.y, second.y), (first.z, second.z)]
      .into_iter()
      .all(|(first, second)| Self::is_one(first, second))
  }

  /// Returns whether two numbers are equal up to rounding. An unmeasured distance is a NaN, equal only to the same
  /// bits.
  fn is_one(first: f32, second: f32) -> bool {
    first.to_bits() == second.to_bits() || (f64::from(first) - f64::from(second)).abs() <= Self::TOLERANCE
  }

  fn compare_point(point: &SpawnNodePoint<'_>, other: &SpawnNodePoint<'_>) -> Option<String> {
    if point.node != other.node {
      Some(format!(
        "it stands on node {}, the reference on {}",
        point.node, other.node
      ))
    } else {
      (!Self::is_near(point.position, other.position) || !Self::is_one(point.distance, other.distance))
        .then(|| String::from("it stands elsewhere"))
    }
  }

  fn compare_cross_tables(table: &GraphCrossTable, other: &GraphCrossTable) -> Option<String> {
    if table.cells.len() != other.cells.len() {
      return Some(format!(
        "it is of {} nodes, the reference of {}",
        table.cells.len(),
        other.cells.len()
      ));
    }

    let count: usize = table
      .cells
      .iter()
      .zip(&other.cells)
      .filter(|(cell, other)| {
        // Copied out because a cell is packed.
        let (vertex, other_vertex, distance, other_distance) =
          (cell.game_vertex_id, other.game_vertex_id, cell.distance, other.distance);

        vertex != other_vertex || !Self::is_one(distance, other_distance)
      })
      .count();

    (count > 0).then(|| format!("{count} of its nodes are of another vertex or distance"))
  }

  fn compare_patrols(patrol: &Patrol, other: &Patrol) -> Option<String> {
    let is_same_point = |(point, other): (&PatrolPoint, &PatrolPoint)| {
      point.name == other.name
        && point.flags == other.flags
        && point.level_vertex_id == other.level_vertex_id
        && (point.game_vertex_id == other.game_vertex_id || point.level_vertex_id == Self::NO_NODE)
        && Self::is_near(&point.position, &other.position)
    };

    if patrol.points.len() != other.points.len() {
      Some(format!(
        "it is of {} points, the reference of {}",
        patrol.points.len(),
        other.points.len()
      ))
    } else if !patrol.points.iter().zip(&other.points).all(is_same_point) {
      Some(String::from("a point of it stands or is named otherwise"))
    } else {
      (patrol.links != other.links).then(|| String::from("its points are linked otherwise"))
    }
  }
}
