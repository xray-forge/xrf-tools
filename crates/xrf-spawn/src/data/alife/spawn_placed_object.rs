use crate::data::alife::alife_object::AlifeObject;

/// Spawn object with its level.
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnPlacedObject {
  pub object: AlifeObject,
  /// Graph level id of its game vertex (`GraphLevel::id`); `None` without a game vertex or when the graph lacks it.
  pub level: Option<u8>,
}
