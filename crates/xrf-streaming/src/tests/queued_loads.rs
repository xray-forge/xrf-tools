use std::sync::{Arc, Mutex};

use crate::LoadPriority;
use crate::dispatch::queued_loads::QueuedLoads;
use crate::handle::load_handle_state::LoadHandleState;

/// Queues one load per name, each recording its name in `ran` when run.
fn queue(loads: &mut QueuedLoads, ran: &Arc<Mutex<Vec<&'static str>>>, queued: &[(&'static str, LoadPriority)]) {
  queue_as(loads, ran, queued, false);
}

/// Queues one load per name as [`queue`] does, `is_staging` saying whether each stages for the GPU.
fn queue_as(
  loads: &mut QueuedLoads,
  ran: &Arc<Mutex<Vec<&'static str>>>,
  queued: &[(&'static str, LoadPriority)],
  is_staging: bool,
) {
  for &(name, priority) in queued {
    let ran: Arc<Mutex<Vec<&'static str>>> = Arc::clone(ran);

    loads.push(
      Arc::new(LoadHandleState::root()),
      priority,
      true,
      is_staging,
      Box::new(move || ran.lock().unwrap().push(name)),
    );
  }
}

#[test]
fn hands_over_a_higher_class_first_and_one_class_in_the_order_submitted() {
  let (mut loads, ran) = (QueuedLoads::new(u64::MAX), Arc::new(Mutex::new(Vec::new())));

  queue(
    &mut loads,
    &ran,
    &[
      ("normal", LoadPriority::Normal),
      ("background", LoadPriority::Background),
      ("critical", LoadPriority::Critical),
      ("later normal", LoadPriority::Normal),
      ("later critical", LoadPriority::Critical),
    ],
  );

  while let Some(load) = loads.pop(usize::MAX) {
    (load.work)();
  }

  assert_eq!(
    *ran.lock().unwrap(),
    ["critical", "later critical", "normal", "later normal", "background"]
  );
}

#[test]
fn hands_over_no_more_than_its_bound_until_one_finishes() {
  let (mut loads, ran) = (QueuedLoads::new(u64::MAX), Arc::new(Mutex::new(Vec::new())));

  queue(
    &mut loads,
    &ran,
    &[
      ("a", LoadPriority::Normal),
      ("b", LoadPriority::Normal),
      ("c", LoadPriority::Normal),
    ],
  );

  assert!(loads.pop(2).is_some());
  assert!(loads.pop(2).is_some());
  assert!(loads.pop(2).is_none());

  loads.finish();

  assert!(loads.pop(2).is_some());
}

#[test]
fn lets_go_of_the_loads_waiting_once_closed() {
  let (mut loads, ran) = (QueuedLoads::new(u64::MAX), Arc::new(Mutex::new(Vec::new())));

  queue(&mut loads, &ran, &[("a", LoadPriority::Normal)]);

  assert_eq!(loads.close().len(), 1);
  assert!(loads.is_closed());
  assert!(loads.pop(usize::MAX).is_none());
}

#[test]
fn holds_loads_that_stage_back_while_the_staged_bytes_reach_their_budget() {
  let (mut loads, ran) = (QueuedLoads::new(100), Arc::new(Mutex::new(Vec::new())));

  queue_as(&mut loads, &ran, &[("staging", LoadPriority::Critical)], true);
  queue(&mut loads, &ran, &[("reading", LoadPriority::Background)]);
  loads.reserve_staging(100);

  while let Some(load) = loads.pop(usize::MAX) {
    (load.work)();
  }

  assert_eq!(*ran.lock().unwrap(), ["reading"]);

  loads.release_staging(40);

  while let Some(load) = loads.pop(usize::MAX) {
    (load.work)();
  }

  assert_eq!(*ran.lock().unwrap(), ["reading", "staging"]);
}

#[test]
fn hands_over_loads_that_stage_in_order_with_the_rest_within_budget() {
  let (mut loads, ran) = (QueuedLoads::new(100), Arc::new(Mutex::new(Vec::new())));

  queue(&mut loads, &ran, &[("normal", LoadPriority::Normal)]);
  queue_as(&mut loads, &ran, &[("critical staging", LoadPriority::Critical)], true);
  queue(&mut loads, &ran, &[("critical", LoadPriority::Critical)]);
  queue_as(&mut loads, &ran, &[("normal staging", LoadPriority::Normal)], true);

  while let Some(load) = loads.pop(usize::MAX) {
    (load.work)();
  }

  assert_eq!(
    *ran.lock().unwrap(),
    ["critical staging", "critical", "normal", "normal staging"]
  );
}
