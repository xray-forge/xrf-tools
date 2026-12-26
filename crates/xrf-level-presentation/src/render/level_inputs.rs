use std::any::TypeId;
use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_collections::HashMap;
use xrf_session::{SessionPartId, SessionParts};
use xrf_streaming::{LoadNode, LoadPrerequisite, LoadPriority, LoadWorkers};

/// Builds of one snapshot's session parts, launched as inputs of the loads that read them, one node per part.
///
/// Loads asking for a part during its build share the node, so none waits for another's build inside the pool.
pub(crate) struct LevelInputs {
  nodes: Mutex<HashMap<TypeId, LoadNode<()>>>,
}

impl LevelInputs {
  pub(crate) fn new() -> Self {
    Self {
      nodes: Mutex::new(HashMap::new()),
    }
  }

  /// Returns the node building `part` with `build` once `inputs` settled.
  ///
  /// An earlier node is reused while it is pending or its part is still held in `parts`; otherwise a new one is
  /// launched.
  pub(crate) fn launch(
    &self,
    workers: &LoadWorkers,
    parts: &SessionParts,
    part: SessionPartId,
    inputs: &[&dyn LoadPrerequisite],
    build: impl FnOnce() + Send + 'static,
  ) -> LoadNode<()> {
    let mut nodes: MutexGuard<'_, HashMap<TypeId, LoadNode<()>>> = self.lock();
    let reused: Option<&LoadNode<()>> = nodes
      .get(&part.get_type_id())
      .filter(|node| node.is_pending() || parts.is_held(part));

    if let Some(node) = reused {
      return node.clone();
    }

    let node: LoadNode<()> = workers.launch(LoadPriority::Critical, part.get_name(), inputs, build);

    nodes.insert(part.get_type_id(), node.clone());

    node
  }

  // A poisoned lock is safe to use: nodes are inserted whole.
  fn lock(&self) -> MutexGuard<'_, HashMap<TypeId, LoadNode<()>>> {
    self.nodes.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
