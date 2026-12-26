use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;
use xrf_spawn::{
  AlifeBuiltDestination, AlifeBuiltFields, AlifeObject, AlifeObjectInherited, GraphVertex, SpawnGraphsChunk,
};

use crate::entity::spawn_level_entities::SpawnLevelEntities;
use crate::merge::spawn_merge_level::SpawnMergeLevel;

/// Links level changers to their destinations, `CLevelSpawnConstructor::fill_level_changers`: the named graph point of
/// the target level, its game vertex and node.
pub(crate) struct SpawnLevelChangerLinks;

impl SpawnLevelChangerLinks {
  /// Tolerance per axis between a vertex's level point and its graph point, `Fvector::similar`.
  const SIMILAR: f32 = 0.001;

  /// Links every level changer of `entities`, which parallel `levels`, through the merged `graph`.
  ///
  /// # Errors
  ///
  /// Returns an error when a level changer leads to a level not built or a graph point its level lacks, or when the
  /// point has no game vertex. xrAI's release build lists the first two unlinked and asserts on the third.
  pub(crate) fn fill(
    levels: &[SpawnMergeLevel<'_>],
    entities: &mut [SpawnLevelEntities],
    graph: &SpawnGraphsChunk,
  ) -> XrfResult {
    let targets: Vec<Vec<AlifeObject>> = entities.iter().map(|level| level.graph_points.clone()).collect();

    for (level, level_entities) in levels.iter().zip(entities.iter_mut()) {
      for object in &mut level_entities.objects {
        let AlifeObjectInherited::SeLevelChanger(changer) = &object.inherited else {
          continue;
        };
        let name: &str = &object.header.name;
        let Some(target) = levels.iter().position(|level| level.name == changer.dest_level_name) else {
          return Err(XrfError::invalid(format!(
            "Level changer {name} on level {} leads to level {}, which is not built",
            level.name, changer.dest_level_name
          )));
        };
        let Some(point) = targets[target]
          .iter()
          .find(|point| point.header.name == changer.dest_graph_point)
        else {
          return Err(XrfError::invalid(format!(
            "Level changer {name} on level {} names graph point {}, which level {} lacks",
            level.name, changer.dest_graph_point, changer.dest_level_name
          )));
        };
        let Some((vertex_id, vertex)) = Self::find_vertex(graph, levels[target].id, &point.header.position) else {
          return Err(XrfError::invalid(format!(
            "Level changer {name} on level {} leads to graph point {} of level {}, which has no game vertex",
            level.name, changer.dest_graph_point, changer.dest_level_name
          )));
        };
        let mut fields: AlifeBuiltFields = object.get_built_fields();

        fields.destination = Some(AlifeBuiltDestination {
          game_vertex_id: vertex_id,
          level_vertex_id: vertex.level_vertex_id,
          position: point.header.position,
          direction: point.header.direction,
        });
        object.set_built_fields(&fields);
      }
    }

    Ok(())
  }

  /// Finds the first vertex of the level whose level point is at `position`.
  fn find_vertex<'a>(
    graph: &'a SpawnGraphsChunk,
    level_id: u8,
    position: &Vector3d<f32>,
  ) -> Option<(u16, &'a GraphVertex)> {
    // The merge checked that vertex ids fit in 16 bits.
    (0..=u16::MAX)
      .zip(&graph.vertices)
      .find(|(_, vertex)| vertex.level_id == level_id && vertex.level_point.similar(position, Self::SIMILAR))
  }
}
