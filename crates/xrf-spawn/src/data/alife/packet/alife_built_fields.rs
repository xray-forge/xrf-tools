use xrf_math::Vector3d;

use crate::data::alife::spawn_id::SpawnId;
use crate::data::graph::game_vertex_id::GameVertexId;

/// Spawn packet fields xrAI fills in when it builds a game spawn (`CLevelSpawnConstructor`, `CGameSpawnConstructor`),
/// replacing the Level Editor's values. A field is `None` for a class without it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlifeBuiltFields {
  pub spawn_id: SpawnId,
  pub game_vertex_id: Option<GameVertexId>,
  /// Distance to the game vertex.
  pub distance: Option<f32>,
  pub level_vertex_id: Option<u32>,
  /// Destination of a level changer, taken from its destination graph point.
  pub destination: Option<AlifeBuiltDestination>,
  /// Offset of an anomalous zone into the game spawn's artefact spawn points.
  pub artefact_position_offset: Option<u32>,
}

/// Destination of a level changer as xrAI fills it in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlifeBuiltDestination {
  pub game_vertex_id: GameVertexId,
  pub level_vertex_id: u32,
  pub position: Vector3d,
  pub direction: Vector3d,
}

impl AlifeBuiltFields {
  /// Values set by a server entity's constructor, before xrAI fills them in.
  pub const UNBUILT: Self = Self {
    spawn_id: SpawnId::NONE,
    game_vertex_id: Some(GameVertexId::NONE),
    distance: Some(0.0),
    level_vertex_id: Some(u32::MAX),
    destination: Some(AlifeBuiltDestination {
      game_vertex_id: GameVertexId::NONE,
      level_vertex_id: u32::MAX,
      position: Vector3d::ZERO,
      direction: Vector3d::ZERO,
    }),
    artefact_position_offset: Some(0),
  };
}
