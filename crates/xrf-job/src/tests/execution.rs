use std::num::NonZeroUsize;
use std::str::FromStr;

use crate::execution::{ExecutionOrigin, ExecutionPlan, ExecutionRequest, HostProcessors};

fn read(text: &str) -> ExecutionRequest {
  ExecutionRequest::from_str(text).expect("the request is readable")
}

fn rejection(text: &str) -> String {
  ExecutionRequest::from_str(text)
    .expect_err("the request is rejected")
    .to_string()
}

fn workers(count: usize) -> NonZeroUsize {
  NonZeroUsize::new(count).expect("test counts are not zero")
}

fn host() -> NonZeroUsize {
  HostProcessors::count()
}

#[test]
fn reads_auto_whatever_case_and_spacing_it_arrives_in() {
  assert_eq!(read("auto"), ExecutionRequest::Auto);
  assert_eq!(read("AUTO"), ExecutionRequest::Auto);
  assert_eq!(read("  Auto  "), ExecutionRequest::Auto);
}

#[test]
fn reads_a_worker_count() {
  assert_eq!(read("1"), ExecutionRequest::Workers(workers(1)));
  assert_eq!(read("12"), ExecutionRequest::Workers(workers(12)));
}

#[test]
fn reads_a_share_of_the_host() {
  assert_eq!(read("50%"), ExecutionRequest::Share(workers(50)));
  assert_eq!(read("100%"), ExecutionRequest::Share(workers(100)));
  assert_eq!(read("25 %"), ExecutionRequest::Share(workers(25)));
}

#[test]
fn rejects_a_plan_with_no_workers_in_it() {
  assert!(rejection("0").contains("at least 1"));
  assert!(rejection("0%").contains("at least 1%"));
}

#[test]
fn accepts_the_ceiling_and_rejects_the_typo_above_it() {
  assert_eq!(
    read(&ExecutionRequest::MAX_WORKERS.to_string()),
    ExecutionRequest::Workers(workers(ExecutionRequest::MAX_WORKERS))
  );

  let rejected: String = rejection(&(ExecutionRequest::MAX_WORKERS + 1).to_string());

  assert!(rejected.contains(&ExecutionRequest::MAX_WORKERS.to_string()));
  assert!(rejected.contains("at most"));
}

#[test]
fn rejects_a_share_larger_than_the_machine() {
  assert!(rejection("150%").contains("at most 100%"));
}

#[test]
fn rejects_what_it_cannot_read_and_says_what_it_accepts() {
  for text in ["", "  ", "sequential", "half", "-4", "4.5", "%", "1e3", "4 workers"] {
    let rejected: String = rejection(text);

    assert!(rejected.contains("auto"), "{text} was rejected without naming `auto`");
    assert!(rejected.contains("50%"), "{text} was rejected without naming a share");
  }
}

#[test]
fn resolves_auto_to_the_host_without_claiming_anybody_chose_it() {
  let plan: ExecutionPlan = ExecutionRequest::Auto.resolve();

  assert_eq!(plan.get_workers(), host());
  assert_eq!(plan.get_origin(), ExecutionOrigin::Auto);
}

#[test]
fn resolves_a_named_count_to_itself_and_records_that_it_was_named() {
  let plan: ExecutionPlan = read("3").resolve();

  assert_eq!(plan.get_workers(), workers(3));
  assert_eq!(plan.get_origin(), ExecutionOrigin::Requested);
}

#[test]
fn resolves_a_full_share_to_the_whole_host() {
  let plan: ExecutionPlan = read("100%").resolve();

  assert_eq!(plan.get_workers(), host());
  assert_eq!(plan.get_origin(), ExecutionOrigin::Requested);
}

#[test]
fn rounds_a_share_down_but_never_away() {
  assert_eq!(
    read("50%").resolve().get_workers().get(),
    (host().get() / 2).max(1),
    "half of {} workers",
    host()
  );

  // On a host of fewer than a hundred workers the share rounds down to zero, so the clamp is what keeps this runnable.
  assert_eq!(
    read("1%").resolve().get_workers().get(),
    (host().get() / 100).max(1),
    "one per cent of {} workers",
    host()
  );
}

#[test]
fn never_resolves_a_share_past_the_machine_it_is_a_share_of() {
  // Parsing rejects this, but the variant can be built directly.
  let plan: ExecutionPlan = ExecutionRequest::Share(workers(500)).resolve();

  assert_eq!(plan.get_workers(), host());
}

#[test]
fn reports_a_plan_in_the_shape_a_report_carries() {
  let plan: ExecutionPlan = read("2").resolve();

  assert_eq!(
    serde_json::to_string(&plan).expect("a plan serializes"),
    r#"{"workers":2,"origin":"requested"}"#
  );

  assert_eq!(
    serde_json::to_string(&ExecutionRequest::Auto.resolve().get_origin()).expect("an origin serializes"),
    r#""auto""#
  );
}

mod bounds {
  use rayon::prelude::*;

  use super::{read, workers};

  #[test]
  fn bounds_nested_parallel_work_by_the_plan() {
    let observed: usize = read("3")
      .resolve()
      .install(|| {
        (0..32)
          .into_par_iter()
          .map(|_| {
            (0..32)
              .into_par_iter()
              .map(|_| rayon::current_num_threads())
              .max()
              .expect("the inner range is not empty")
          })
          .max()
          .expect("the outer range is not empty")
      })
      .expect("three workers start");

    assert_eq!(observed, 3);
  }

  #[test]
  fn answers_with_what_the_operation_returned() {
    let plan = read("2").resolve();

    assert_eq!(plan.get_workers(), workers(2));
    assert_eq!(plan.install(|| "done").expect("two workers start"), "done");
  }

  #[test]
  fn starts_each_worker_through_the_hook_under_its_name() {
    use std::sync::{Arc, Mutex};

    // Each hook's index and the name of its thread.
    let started: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&started);
    let pool = read("3")
      .resolve()
      .build_pool_with("xrf-test", move |index| {
        let thread = std::thread::current();
        let name: &str = thread.name().unwrap_or("unnamed");

        recorded
          .lock()
          .expect("the hooks do not panic")
          .push(format!("{index} on {name}"));
      })
      .expect("three workers start");

    assert_eq!(pool.broadcast(|_| ()).len(), 3);

    let mut started: Vec<String> = started.lock().expect("the hooks do not panic").clone();

    started.sort();
    assert_eq!(started, ["0 on xrf-test-0", "1 on xrf-test-1", "2 on xrf-test-2"]);
  }
}
