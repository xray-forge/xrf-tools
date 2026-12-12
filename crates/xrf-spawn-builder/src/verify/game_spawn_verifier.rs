use xrf_math::Vector3d;
use xrf_spawn::{AlifeObject, GraphCrossTable, GraphVertex, Patrol, PatrolPoint, SpawnFile};

use crate::verify::game_spawn_difference::GameSpawnDifference;
use crate::verify::game_spawn_entity_comparer::GameSpawnEntityComparer;
use crate::verify::game_spawn_part::GameSpawnPart;
use crate::verify::spawn_node_point::SpawnNodePoint;

/// Tells how a game starts from one spawn otherwise than from another: their levels, graph, entities, artefact points
/// and patrols.
///
/// What xrAI leaves to chance is no difference: both GUIDs, the patrols' order, the game vertex of a patrol point over
/// no node, and the members of an update packet it writes uninitialised. Nor is what rounding alone moves, the
/// entities' order, or a line ending in an entity's custom data.
pub struct GameSpawnVerifier;

impl GameSpawnVerifier {
  /// How far apart two positions, distances or other numbers are one: a millimetre, where they are lengths.
  pub(super) const TOLERANCE: f64 = 0.001;

  /// How far apart the weights of an edge are one, as a part of the greater: paths of one length lead two ways round a
  /// corner, and an edge is weighed by the one taken.
  const WEIGHT_TOLERANCE: f64 = 0.01;

  /// The node of a patrol point that has none.
  const NO_NODE: u32 = u32::MAX;

  /// What of `built` differs from `reference`, one difference a part at most.
  pub fn verify(built: &SpawnFile, reference: &SpawnFile) -> Vec<GameSpawnDifference> {
    Self::verify_opt(built, reference, |_, _| false)
  }

  /// [`Self::verify`], but for where an entity stands and turns wherever `is_placed_alike`, given the name of its
  /// level and its own, says that its placement was held otherwise: a breakable's, which stands at a box each build
  /// fits anew, by where its glass stands in the world.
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

  /// How the entities `built` differ from `reference`, each against the one of its name, as [`Self::verify`] holds a
  /// game spawn's, but for where one stands and turns wherever `is_placed_alike` says so of it; none where alike. A
  /// level's spawn lists the entities a game spawn is built of, and is held so.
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

  /// The name of the level `entity` of `spawn` stands on, by its game vertex; none for an entity on no vertex the
  /// graph holds.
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

  /// Whether two numbers are one but for rounding; a distance nothing measured is no number, and one with itself alone.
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
        // Copied out, as a cell is packed.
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
