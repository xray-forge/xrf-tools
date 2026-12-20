use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use xrf_job::testing::create_test_pool;

use crate::loading::graph::load_cell::LoadCell;
use crate::loading::graph::load_producer::LoadProducer;
use crate::{LoadNode, LoadPriority, RenderWorkers};

const WAIT: Duration = Duration::from_secs(10);

fn workers() -> RenderWorkers {
  RenderWorkers::new(Arc::new(create_test_pool(2)))
}

/// A node settled by hand, standing for a load still on its way.
fn held(what: &'static str) -> (Arc<LoadCell<u32>>, LoadNode<u32>) {
  let cell: Arc<LoadCell<u32>> = Arc::new(LoadCell::new(what));

  (Arc::clone(&cell), LoadNode::new(cell))
}

fn wait_settled<T>(node: &LoadNode<T>) {
  let deadline: std::time::Instant = std::time::Instant::now() + WAIT;

  while node.is_pending() {
    assert!(
      std::time::Instant::now() < deadline,
      "{} never settled",
      node.get_what()
    );
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn queues_a_load_only_once_every_input_settled_and_hands_it_their_values() {
  let workers: RenderWorkers = workers();
  let (first_cell, first) = held("first");
  let (second_cell, second) = held("second");
  let (ran, runs): (Sender<()>, Receiver<()>) = channel();
  let ran: Mutex<Sender<()>> = Mutex::new(ran);
  let (augend, addend): (LoadNode<u32>, LoadNode<u32>) = (first.clone(), second.clone());
  let sum: LoadNode<u32> = workers.launch(LoadPriority::Normal, "sum", &[&first, &second], move || {
    let _ = ran.lock().unwrap_or_else(PoisonError::into_inner).send(());

    augend.get().copied().unwrap_or(0) + addend.get().copied().unwrap_or(0)
  });

  first_cell.settle(Some(2));

  assert!(
    runs.recv_timeout(Duration::from_millis(100)).is_err(),
    "ran with an input on its way"
  );
  assert!(sum.is_pending());

  second_cell.settle(Some(5));
  wait_settled(&sum);

  assert_eq!(sum.get(), Some(&7));
}

#[test]
fn runs_a_load_whose_input_ended_without_answering_reading_nothing_of_it() {
  let workers: RenderWorkers = workers();
  let cell: Arc<LoadCell<u32>> = Arc::new(LoadCell::new("input"));
  let input: LoadNode<u32> = LoadNode::new(Arc::clone(&cell));
  let read: LoadNode<u32> = input.clone();
  let answer: LoadNode<Option<u32>> =
    workers.launch(LoadPriority::Normal, "answer", &[&input], move || read.get().copied());

  // Its work dropped unrun, as a closing queue drops it, the input settles with nothing.
  drop(LoadProducer::new(cell));
  wait_settled(&answer);

  assert!(!input.is_pending());
  assert_eq!(input.get(), None);
  assert_eq!(answer.get(), Some(&None));
}

#[test]
fn moves_its_value_out_only_through_its_last_handle() {
  let workers: RenderWorkers = workers();
  let read: LoadNode<String> = workers.launch(LoadPriority::Critical, "read", &[], || String::from("level"));

  wait_settled(&read);

  let other: LoadNode<String> = read.clone();
  let read: LoadNode<String> = read.into_value().expect_err("another handle holds it");

  drop(other);

  // Its producer lets go a moment after settling.
  let deadline: std::time::Instant = std::time::Instant::now() + WAIT;
  let mut node: LoadNode<String> = read;

  loop {
    match node.into_value() {
      Ok(value) => {
        assert_eq!(value.as_deref(), Some("level"));

        break;
      }
      Err(back) => {
        assert!(std::time::Instant::now() < deadline, "its producer never let go");
        node = back;
      }
    }
  }
}

#[test]
fn never_runs_a_load_left_waiting_when_the_workers_go() {
  let workers: RenderWorkers = workers();
  let (cell, input) = held("input");
  let waiting: LoadNode<u32> = workers.launch(LoadPriority::Normal, "waiting", &[&input], || 1);

  drop(workers);
  cell.settle(Some(1));

  assert!(!waiting.is_pending());
  assert_eq!(waiting.get(), None);
}

#[test]
fn takes_a_list_of_loads_as_one_input_settled_once_every_one_has() {
  let workers: RenderWorkers = workers();
  let (first_cell, first) = held("first");
  let (second_cell, second) = held("second");
  let inputs: Vec<LoadNode<u32>> = vec![first, second];
  let none: Vec<LoadNode<u32>> = Vec::new();
  let after: LoadNode<u32> = workers.launch(LoadPriority::Normal, "after", &[&inputs, &none], || 1);

  first_cell.settle(Some(1));

  assert!(after.is_pending(), "ran with one of the list on its way");

  second_cell.settle(None);
  wait_settled(&after);

  assert_eq!(after.get(), Some(&1));
}
