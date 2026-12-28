use xray_spawn::{AlifeBuiltFields, AlifeObject, AlifeObjectInherited, ArtefactSpawnPoint};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;

use crate::entity::spawn_ai_locations::SpawnAiLocations;
use crate::entity::spawn_artefact_buffer::SpawnArtefactBuffer;
use crate::entity::spawn_level_vertices::SpawnLevelVertices;
use crate::game_spawn::game_spawn_level::GameSpawnLevel;
use crate::map::spawn_path_search::SpawnPathSearch;
use crate::merge::spawn_merge_level::SpawnMergeLevel;
use crate::merge::spawn_random::SpawnRandom;

/// Entities of a level as `CLevelSpawnConstructor::Execute` leaves them: placed on the AI map, with artefact points for
/// anomalous zones and nodes for level changers.
///
/// Graph points are kept apart, for level changers of other levels to link to.
pub(crate) struct SpawnLevelEntities {
  pub(crate) objects: Vec<AlifeObject>,
  /// Artefact points of each object, parallel to `objects`; `None` unless the object is an anomalous zone.
  pub(crate) artefacts: Vec<Option<Vec<ArtefactSpawnPoint>>>,
  pub(crate) graph_points: Vec<AlifeObject>,
}

impl SpawnLevelEntities {
  /// Height in metres a position is raised by before its node is looked up, `y_shift_correction`.
  pub(crate) const Y_SHIFT: f32 = 0.15;
  /// `eGameIDSingle`, the game type bit of objects a single player game loads.
  const SINGLE_PLAYER: u16 = 1;

  /// Builds the level's entities, drawing the zones' shuffles from `random`.
  ///
  /// # Errors
  ///
  /// Returns an error when the level holds no entity (`load_objects`).
  pub(crate) fn build(
    root: &GameSpawnLevel<'_>,
    vertices: &SpawnLevelVertices,
    random: &mut SpawnRandom,
  ) -> XrfResult<Self> {
    let level: &SpawnMergeLevel<'_> = &root.merge;
    let mut entities: Self = Self::load(root.objects);

    if entities.objects.is_empty() {
      return Err(XrfError::invalid(format!(
        "Level {} holds no entity a single player game loads",
        level.name
      )));
    }
    let mut search: SpawnPathSearch = SpawnPathSearch::new(level.map);
    let mut buffer: SpawnArtefactBuffer = SpawnArtefactBuffer::default();

    // xrAI runs each step over all objects in turn. One loop gives the same result, as only the draws share state and
    // they keep the object order.
    for object in &mut entities.objects {
      Self::place(level, vertices, object);
      entities.artefacts.push(Self::draw_artefacts(
        level,
        vertices,
        object,
        &mut search,
        &mut buffer,
        random,
      ));

      if matches!(object.inherited, AlifeObjectInherited::SeLevelChanger(_)) {
        let node: u32 = level.map.place(&Self::raise(&object.header.position));

        Self::set_node(level, vertices, object, node);
      }
    }

    Ok(entities)
  }

  /// Collects the single player objects (`load_objects`), with graph points set apart.
  fn load(list: &[AlifeObject]) -> Self {
    let mut entities: Self = Self {
      objects: Vec::new(),
      artefacts: Vec::new(),
      graph_points: Vec::new(),
    };

    for object in list {
      if matches!(object.inherited, AlifeObjectInherited::CseAlifeGraphPoint(_)) {
        entities.graph_points.push(object.clone());
        continue;
      }

      if object.header.game_type & Self::SINGLE_PLAYER == 0 {
        continue;
      }

      entities.objects.push(object.clone());
    }

    entities
  }

  /// Places an object (`correct_objects`). An object that uses AI locations takes the node under its raised position
  /// and moves onto it when outside its cell; any other takes the level's first vertex.
  fn place(level: &SpawnMergeLevel<'_>, vertices: &SpawnLevelVertices, object: &mut AlifeObject) {
    if !SpawnAiLocations::is_used(object) {
      let mut fields: AlifeBuiltFields = object.get_built_fields();

      fields.game_vertex_id = fields.game_vertex_id.map(|_| vertices.first);
      fields.distance = fields.distance.map(|_| 0.0);
      fields.level_vertex_id = fields.level_vertex_id.map(|_| vertices.first_node);
      object.set_built_fields(&fields);
      return;
    }

    let raised: Vector3d<f32> = Self::raise(&object.header.position);
    let node: u32 = level.map.place(&raised);

    if !level.map.is_inside(node, &raised) {
      object.move_to(level.map.get_node_position(node), object.header.direction);
    }

    Self::set_node(level, vertices, object, node);
  }

  /// Draws the artefact points of an anomalous zone (`generate_artefact_spawn_positions`); `None` for any other object.
  ///
  /// Looks the zone's node up again unless its unraised position is inside it, then shuffles the nodes within the
  /// zone's offline radius and takes the first `artefact_spawn_count`.
  fn draw_artefacts(
    level: &SpawnMergeLevel<'_>,
    vertices: &SpawnLevelVertices,
    object: &mut AlifeObject,
    search: &mut SpawnPathSearch,
    buffer: &mut SpawnArtefactBuffer,
    random: &mut SpawnRandom,
  ) -> Option<Vec<ArtefactSpawnPoint>> {
    let (radius, count): (f32, u16) = match &object.inherited {
      AlifeObjectInherited::CseAlifeAnomalousZone(zone) => {
        (zone.base.offline_interactive_radius, zone.base.artefact_spawn_count)
      }
      AlifeObjectInherited::CseAlifeZoneVisual(zone) => {
        (zone.base.offline_interactive_radius, zone.base.artefact_spawn_count)
      }
      _ => return None,
    };
    let position: Vector3d<f32> = object.header.position;
    let current: u32 = object.get_built_fields().level_vertex_id.unwrap_or(u32::MAX);
    let node: u32 = if (current as usize) < level.map.get_node_count() && level.map.is_inside(current, &position) {
      current
    } else {
      level.map.place(&position)
    };

    Self::set_node(level, vertices, object, node);

    let flooded: Vec<u32> = search.flood(level.map, node, radius);
    let kept: usize = buffer.fill(&flooded, |candidate| {
      Self::distance_squared(&level.map.get_node_position(candidate), &position) <= radius * radius
    });

    random.shuffle(buffer.get_mut(kept));

    Some(
      buffer
        .read(usize::from(count))
        .iter()
        .map(|node| ArtefactSpawnPoint {
          position: level.map.get_node_position(*node),
          level_vertex_id: *node,
          distance: level.cells.get(*node as usize).map_or(0.0, |cell| cell.distance),
        })
        .collect(),
    )
  }

  /// Sets an object's node, with the game vertex and distance of the node's cell.
  fn set_node(level: &SpawnMergeLevel<'_>, vertices: &SpawnLevelVertices, object: &mut AlifeObject, node: u32) {
    let cell = level.cells[node as usize];
    let mut fields: AlifeBuiltFields = object.get_built_fields();

    fields.game_vertex_id = fields
      .game_vertex_id
      .map(|_| cell.get_game_vertex_id().offset_by(vertices.first));
    fields.distance = fields.distance.map(|_| cell.distance);
    fields.level_vertex_id = fields.level_vertex_id.map(|_| node);
    object.set_built_fields(&fields);
  }

  /// Returns whether the object is the actor, `CSE_ALifeCreatureActor`.
  pub(crate) fn is_actor(object: &AlifeObject) -> bool {
    matches!(
      object.inherited,
      AlifeObjectInherited::SeActor(_) | AlifeObjectInherited::ClearSkySeActor(_)
    )
  }

  /// Raises a position by [`Self::Y_SHIFT`] for a node lookup.
  pub(crate) fn raise(position: &Vector3d<f32>) -> Vector3d<f32> {
    Vector3d::new(position.x, position.y + Self::Y_SHIFT, position.z)
  }

  /// `Fvector::distance_to_sqr`.
  fn distance_squared(a: &Vector3d<f32>, b: &Vector3d<f32>) -> f32 {
    let (dx, dy, dz) = (a.x - b.x, a.y - b.y, a.z - b.z);

    dx * dx + dy * dy + dz * dz
  }
}
