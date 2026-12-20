use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use xrf_job::testing::create_test_pool;
use xrf_session::{SessionPart, SessionPartId, SessionParts};
use xrf_streaming::{LoadNode, LoadWorkers};

use crate::render::level_inputs::LevelInputs;

const WAIT: Duration = Duration::from_secs(10);

struct BuiltPart;

impl SessionPart for BuiltPart {
  type Value = ();

  const NAME: &'static str = "built part";
}

fn wait_settled(node: &LoadNode<()>) {
  let started: Instant = Instant::now();

  while node.is_pending() {
    assert!(started.elapsed() < WAIT, "the part's build never settled");
    std::thread::sleep(Duration::from_millis(1));
  }
}

// Loads asking for a part together share its one build; one asking after it settled reuses it while the part is held,
// and builds again once the part was released.
#[test]
fn shares_a_part_build_reused_while_held_and_launches_another_once_released() {
  let workers: LoadWorkers = LoadWorkers::new(Arc::new(create_test_pool(2)));
  let inputs: LevelInputs = LevelInputs::new();
  let parts: Arc<SessionParts> = Arc::new(SessionParts::new());
  let builds: Arc<AtomicU32> = Arc::new(AtomicU32::new(0));
  let (open, gate): (Sender<()>, Receiver<()>) = channel();
  let gate: Arc<Mutex<Receiver<()>>> = Arc::new(Mutex::new(gate));
  let build = || {
    let (parts, builds, gate) = (Arc::clone(&parts), Arc::clone(&builds), Arc::clone(&gate));

    move || {
      let _ = gate.lock().unwrap_or_else(PoisonError::into_inner).recv_timeout(WAIT);
      parts.get_or_init::<BuiltPart>(|| ());
      builds.fetch_add(1, Ordering::AcqRel);
    }
  };

  let first: LoadNode<()> = inputs.launch(&workers, &parts, SessionPartId::of::<BuiltPart>(), &[], build());
  let second: LoadNode<()> = inputs.launch(&workers, &parts, SessionPartId::of::<BuiltPart>(), &[], build());

  let _ = open.send(());
  wait_settled(&first);
  wait_settled(&second);

  let held: LoadNode<()> = inputs.launch(&workers, &parts, SessionPartId::of::<BuiltPart>(), &[], build());

  assert!(!held.is_pending(), "a held part's settled node is reused");
  assert_eq!(builds.load(Ordering::Acquire), 1);

  parts.release::<BuiltPart>();

  let _ = open.send(());
  let rebuilt: LoadNode<()> = inputs.launch(&workers, &parts, SessionPartId::of::<BuiltPart>(), &[], build());

  wait_settled(&rebuilt);

  assert_eq!(builds.load(Ordering::Acquire), 2);
}
