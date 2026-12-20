use std::sync::{Arc, Mutex};

use crate::LoadPriority;
use crate::loading::dispatch::queued_loads::QueuedLoads;

/// Queues one load per name, each recording its name in `ran` when run.
fn queue(loads: &mut QueuedLoads, ran: &Arc<Mutex<Vec<&'static str>>>, queued: &[(&'static str, LoadPriority)]) {
  for &(name, priority) in queued {
    let ran: Arc<Mutex<Vec<&'static str>>> = Arc::clone(ran);

    loads.push(priority, Box::new(move || ran.lock().unwrap().push(name)));
  }
}

#[test]
fn hands_over_a_higher_class_first_and_one_class_in_the_order_submitted() {
  let (mut loads, ran) = (QueuedLoads::default(), Arc::new(Mutex::new(Vec::new())));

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

  while let Some(work) = loads.pop(usize::MAX) {
    work();
  }

  assert_eq!(
    *ran.lock().unwrap(),
    ["critical", "later critical", "normal", "later normal", "background"]
  );
}

#[test]
fn hands_over_no_more_than_its_bound_until_one_finishes() {
  let (mut loads, ran) = (QueuedLoads::default(), Arc::new(Mutex::new(Vec::new())));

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
  let (mut loads, ran) = (QueuedLoads::default(), Arc::new(Mutex::new(Vec::new())));

  queue(&mut loads, &ran, &[("a", LoadPriority::Normal)]);
  loads.close();

  assert!(loads.is_closed());
  assert!(loads.pop(usize::MAX).is_none());
}
