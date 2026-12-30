use std::sync::Arc;

use xrf_game_objects::ObjectId;

/// Model of an item that hangs at a socket of the one it is fitted to.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct AttachedModel {
  pub item: ObjectId,
  /// Item it is fitted to, whose model has the socket.
  pub parent: ObjectId,
  /// Node of the parent's model.
  pub socket: Arc<str>,
  pub visual: Arc<str>,
  /// Nodes of the model that are not shown.
  pub hidden_nodes: Vec<Arc<str>>,
}
