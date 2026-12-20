use std::any::TypeId;
use std::sync::{Mutex, MutexGuard, PoisonError};

use xrf_collections::HashMap;
use xrf_session::{SessionPartId, SessionParts};
use xrf_streaming::{LoadNode, LoadPrerequisite, LoadPriority, LoadWorkers};

/// The session parts of one snapshot built as loads' inputs, one node per part: loads asking for a part while its build
/// is on its way share it, which ends before any of them runs, so none waits on another's build inside the pool. A part
/// asked for once its node settled reuses it while the part is held, and gets a build of its own where the part was
/// released since.
pub(crate) struct LevelInputs {
  nodes: Mutex<HashMap<TypeId, LoadNode<()>>>,
}

impl LevelInputs {
  pub(crate) fn new() -> Self {
    Self {
      nodes: Mutex::new(HashMap::new()),
    }
  }

  /// The node building `part` of `parts` by `build` once `inputs` settled, ahead of the loads that read it: the one on
  /// its way or settled with the part still held, else a new one.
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

  // The map holds whole nodes, each inserted or not, so a holder's panic leaves it sound.
  fn lock(&self) -> MutexGuard<'_, HashMap<TypeId, LoadNode<()>>> {
    self.nodes.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
