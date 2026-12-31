use std::sync::Arc;

use crate::appearance::attached_model::AttachedModel;

/// Appearance of an item's model by what is fitted to the item: the nodes it hides, and the models that hang on it.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct ItemAppearance {
  /// Nodes of the model that are not shown.
  pub hidden_nodes: Vec<Arc<str>>,
  /// Models at its sockets, each after the one it hangs on.
  pub attachments: Vec<AttachedModel>,
}
