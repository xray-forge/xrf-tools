use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use tauri::ipc::{Channel, InvokeResponseBody};
use uuid::Uuid;
use xrf_job::{JobHandle, JobOutcome, JobProgress, JobScope};

use crate::jobs::job_description::JobDescription;
use crate::jobs::job_registration::JobRegistration;
use crate::jobs::job_registry::JobRegistry;
use crate::jobs::job_start::JobStart;
use crate::jobs::tests::kinds;
use crate::jobs::{JobPhase, JobResource};

fn new_registry() -> Arc<JobRegistry> {
  Arc::new(JobRegistry::new())
}

/// Creates a registry whose reporting does not depend on the clock: zero reports on every request, an hour never does.
fn new_registry_reporting_every(interval: Duration) -> Arc<JobRegistry> {
  Arc::new(JobRegistry::with_interval(interval))
}

fn new_resources(names: &[&str]) -> Vec<JobResource> {
  names
    .iter()
    .map(|name| JobResource::file(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(name)))
    .collect()
}

fn new_watching_channel() -> (Channel<JobProgress>, Arc<Mutex<Vec<String>>>) {
  let received: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
  let sent: Arc<Mutex<Vec<String>>> = Arc::clone(&received);

  let channel: Channel<JobProgress> = Channel::new(move |body: InvokeResponseBody| {
    if let InvokeResponseBody::Json(json) = body {
      sent.lock().expect("recorded sends").push(json);
    }

    Ok(())
  });

  (channel, received)
}

#[test]
fn a_registered_job_is_listed_as_running() {
  let registry: Arc<JobRegistry> = new_registry();
  let id: Uuid = Uuid::new_v4();

  let (_job, _running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(id, kinds::ARCHIVES_PACK).with_resources(new_resources(&["gamedata.db"])))
    .expect("nothing else holds the destination");

  let listed: Vec<JobDescription> = registry.list();

  assert_eq!(listed.len(), 1);
  assert_eq!(listed[0].id, id);
  assert_eq!(listed[0].kind, kinds::ARCHIVES_PACK);
  assert_eq!(listed[0].outcome, None);
  assert!(!listed[0].is_cancel_requested);
}

#[test]
fn a_held_lease_key_refuses_the_second_job_and_names_the_first() {
  let registry: Arc<JobRegistry> = new_registry();

  let (_job, _first): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["gamedata.db"])))
    .expect("the first job takes the destination");

  let refused: String = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["gamedata.db"])))
    // The handle is dropped because only the refusal is under test.
    .map(|_| ())
    .expect_err("the destination is taken");

  assert!(refused.contains("archives.pack"), "names the holder, got {refused:?}");
  assert!(refused.contains("gamedata.db"), "names what is held, got {refused:?}");
}

#[test]
fn an_unrelated_destination_runs_alongside() {
  let registry: Arc<JobRegistry> = new_registry();

  let (_job, _first): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["a"])))
    .expect("first destination");

  let (_job, _second): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["b"])))
    .expect("a different destination is not held");

  assert_eq!(registry.list().len(), 2);
}

#[test]
fn an_action_group_admits_one_job() {
  let registry: Arc<JobRegistry> = new_registry();

  let (_job, _first): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::GAMEDATA_VERIFY).with_exclusion_group("xray-gamedata.verify"))
    .expect("the first verification");

  assert!(
    registry
      .register(JobStart::new(Uuid::new_v4(), kinds::GAMEDATA_VERIFY).with_exclusion_group("xray-gamedata.verify"))
      .is_err(),
    "a constant key admits one job at a time"
  );
}

#[test]
fn a_refused_registration_takes_none_of_its_keys() {
  let registry: Arc<JobRegistry> = new_registry();

  let (_job, _holder): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["taken"])))
    .expect("the holder");

  assert!(
    registry
      .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["free", "taken"])))
      .is_err()
  );

  registry
    .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["free"])))
    .expect("the free key was never taken by the refused registration");
}

#[test]
fn dropping_a_registration_releases_its_leases() {
  let registry: Arc<JobRegistry> = new_registry();

  {
    let (_job, _running): (JobHandle, JobRegistration) = registry
      .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["out"])))
      .expect("the first job");
  }

  registry
    .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["out"])))
    .expect("the destination was released with the job");
}

#[test]
fn a_concluded_job_is_retained_with_its_outcome() {
  let registry: Arc<JobRegistry> = new_registry();
  let id: Uuid = Uuid::new_v4();

  {
    let (_job, mut running): (JobHandle, JobRegistration) = registry
      .register(JobStart::new(id, kinds::ARCHIVES_UNPACK))
      .expect("nothing is held");

    running.conclude(JobOutcome::Completed, None);
  }

  let listed: Vec<JobDescription> = registry.list();

  assert_eq!(listed.len(), 1);
  assert_eq!(listed[0].id, id);
  assert_eq!(listed[0].outcome, Some(JobOutcome::Completed));
}

#[test]
fn a_registration_dropped_without_a_conclusion_is_recorded_as_failed() {
  // An early return or a panic in the command drops the registration without a conclusion.
  let registry: Arc<JobRegistry> = new_registry();

  drop(
    registry
      .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK))
      .expect("nothing is held"),
  );

  assert_eq!(registry.list()[0].outcome, Some(JobOutcome::Failed));
}

#[test]
fn a_failed_conclusion_carries_why() {
  let registry: Arc<JobRegistry> = new_registry();

  {
    let (_job, mut running): (JobHandle, JobRegistration) = registry
      .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK))
      .expect("nothing is held");

    running.conclude_with::<(), String>(&Err(String::from("volume cap refuses particles.xr")), false);
  }

  let listed: Vec<JobDescription> = registry.list();

  assert_eq!(listed[0].outcome, Some(JobOutcome::Failed));
  assert_eq!(listed[0].error.as_deref(), Some("volume cap refuses particles.xr"));
}

#[test]
fn a_result_that_succeeded_after_a_cancellation_concludes_as_cancelled() {
  // A cancelled operation returns `Ok` with what it managed to do, so the registry is told of the cancellation
  // separately.
  let registry: Arc<JobRegistry> = new_registry();

  {
    let (_job, mut running): (JobHandle, JobRegistration) = registry
      .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_UNPACK))
      .expect("nothing is held");

    running.conclude_with::<u8, String>(&Ok(1), true);
  }

  assert_eq!(registry.list()[0].outcome, Some(JobOutcome::Cancelled));
}

#[test]
fn cancelling_a_running_job_reaches_its_handle() {
  let registry: Arc<JobRegistry> = new_registry();
  let id: Uuid = Uuid::new_v4();
  let (handle, _running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(id, kinds::ARCHIVES_UNPACK))
    .expect("nothing is held");

  assert!(registry.cancel(id), "a running job is expected to stop");
  assert!(handle.is_cancelled());
  assert!(registry.list()[0].is_cancel_requested);
}

#[test]
fn a_cancel_that_arrives_before_its_job_still_lands() {
  let registry: Arc<JobRegistry> = new_registry();
  let id: Uuid = Uuid::new_v4();
  assert!(!registry.cancel(id), "nothing is running under that identity yet");

  let (handle, _running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(id, kinds::ARCHIVES_PACK))
    .expect("nothing is held");

  assert!(handle.is_cancelled(), "the waiting cancel was applied at registration");
  assert!(registry.list()[0].is_cancel_requested);
}

#[test]
fn an_identity_starts_one_job() {
  // Tauri sends a command again when a page reload fails its request, so a start can come back after its job finished.
  let registry: Arc<JobRegistry> = new_registry();
  let id: Uuid = Uuid::new_v4();

  registry.cancel(id);

  let (first, mut running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(id, kinds::ARCHIVES_PACK))
    .expect("nothing is held");

  assert!(first.is_cancelled(), "the waiting cancel was applied at registration");
  assert!(
    registry.register(JobStart::new(id, kinds::ARCHIVES_PACK)).is_err(),
    "refused while running"
  );

  running.conclude(JobOutcome::Completed, None);
  drop(running);

  assert!(!registry.cancel(id), "the job has finished");
  assert!(
    registry.register(JobStart::new(id, kinds::ARCHIVES_PACK)).is_err(),
    "refused once finished"
  );
}

#[test]
fn the_retained_listing_is_bounded_and_keeps_the_newest() {
  let registry: Arc<JobRegistry> = new_registry();

  for index in 0..40 {
    let (_job, mut running): (JobHandle, JobRegistration) = registry
      .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_request(&index))
      .expect("nothing is held");

    running.conclude(JobOutcome::Completed, None);
  }

  let listed: Vec<JobDescription> = registry.list();

  assert_eq!(listed.len(), 20);
  assert_eq!(listed[0].request, Some(json!(39)), "newest finished job first");
  assert_eq!(listed[19].request, Some(json!(20)));
}

#[test]
fn a_finished_job_never_releases_a_lease_a_later_job_holds() {
  let registry: Arc<JobRegistry> = new_registry();
  let (_job, first): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["out"])))
    .expect("the first job");

  drop(first);

  let (_job, _second): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["out"])))
    .expect("released with the first job");

  assert!(
    registry
      .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_resources(new_resources(&["out"])))
      .is_err(),
    "the second job still holds it"
  );
}

#[test]
fn a_running_job_reports_the_progress_of_its_own_handle() {
  let registry: Arc<JobRegistry> = new_registry();
  let (handle, _running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_UNPACK))
    .expect("nothing is held");

  assert!(registry.list()[0].progress.is_none(), "no level has been entered yet");

  let writing = handle.enter("write", Some(10));

  writing.advance();

  let listed: Vec<JobDescription> = registry.list();
  let progress = listed[0].progress.as_ref().expect("a level is entered");

  assert_eq!(progress.scopes[0].id, "write");
  assert_eq!(progress.scopes[0].completed, 1);
}

#[test]
fn attaching_points_a_running_job_at_the_channel_that_asked() {
  let registry: Arc<JobRegistry> = new_registry();
  let id: Uuid = Uuid::new_v4();
  let (channel, received) = new_watching_channel();

  let (handle, _running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(id, kinds::ARCHIVES_PACK))
    .expect("nothing is held");

  let writing: JobScope = handle.enter("write", Some(2));

  writing.advance();

  assert!(
    received.lock().expect("recorded sends").is_empty(),
    "nothing was watching before the attach"
  );
  assert!(registry.attach(id, channel), "the job is running");

  // Entering a level always reports, while units are throttled to one report per interval and would race the clock.
  drop(handle.enter("verify", None));

  let sent: Vec<String> = received.lock().expect("recorded sends").clone();

  assert!(!sent.is_empty(), "the job reports to the channel that attached");
  assert!(
    sent.iter().any(|snapshot| snapshot.contains("verify")),
    "the snapshot describes the job that attached, got {sent:?}"
  );
}

#[test]
fn attaching_to_a_job_that_is_not_running_answers_no() {
  let registry: Arc<JobRegistry> = new_registry();
  let (channel, _received) = new_watching_channel();

  assert!(!registry.attach(Uuid::new_v4(), channel));
}

#[test]
fn a_completed_job_retains_the_answer_it_gave() {
  let registry: Arc<JobRegistry> = new_registry();

  {
    let (_job, mut running): (JobHandle, JobRegistration) = registry
      .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK))
      .expect("nothing is held");

    running.conclude_with::<Value, String>(&Ok(json!({ "volumes": 3 })), false);
  }

  assert_eq!(registry.list()[0].result, Some(json!({ "volumes": 3 })));
}

#[test]
fn a_failed_job_retains_no_answer_because_it_gave_none() {
  let registry: Arc<JobRegistry> = new_registry();

  {
    let (_job, mut running): (JobHandle, JobRegistration) = registry
      .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK))
      .expect("nothing is held");

    running.conclude_with::<Value, String>(&Err(String::from("volume cap refuses particles.xr")), false);
  }

  assert_eq!(registry.list()[0].result, None);
}

#[test]
fn a_cancelled_job_retains_what_it_managed_to_do() {
  let registry: Arc<JobRegistry> = new_registry();

  {
    let (_job, mut running): (JobHandle, JobRegistration) = registry
      .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_UNPACK))
      .expect("nothing is held");

    running.conclude_with::<Value, String>(&Ok(json!({ "extracted": 12 })), true);
  }

  let listed: Vec<JobDescription> = registry.list();

  assert_eq!(listed[0].outcome, Some(JobOutcome::Cancelled));
  assert_eq!(listed[0].result, Some(json!({ "extracted": 12 })));
}

#[test]
fn a_running_job_describes_what_it_was_asked_to_do() {
  let registry: Arc<JobRegistry> = new_registry();

  let (_job, _running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_request(&json!({ "source": "c:\\gamedata" })))
    .expect("nothing is held");

  assert_eq!(registry.list()[0].request, Some(json!({ "source": "c:\\gamedata" })));
}

#[test]
fn a_finished_job_still_describes_what_it_was_asked_to_do() {
  let registry: Arc<JobRegistry> = new_registry();

  {
    let (_job, mut running): (JobHandle, JobRegistration) = registry
      .register(JobStart::new(Uuid::new_v4(), kinds::ARCHIVES_PACK).with_request(&json!({ "name": "textures" })))
      .expect("nothing is held");

    running.conclude(JobOutcome::Completed, None);
  }

  let listed: Vec<JobDescription> = registry.list();

  assert_eq!(listed[0].outcome, Some(JobOutcome::Completed));
  assert_eq!(listed[0].request, Some(json!({ "name": "textures" })));
}

#[test]
fn a_job_that_described_nothing_carries_nothing() {
  let registry: Arc<JobRegistry> = new_registry();

  let (_job, _running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::GAMEDATA_VERIFY))
    .expect("nothing is held");

  assert_eq!(registry.list()[0].request, None);
}

#[test]
fn reports_a_running_job_that_has_emitted_nothing_of_its_own() {
  let registry: Arc<JobRegistry> = new_registry_reporting_every(Duration::ZERO);
  let (channel, received): (Channel<JobProgress>, Arc<Mutex<Vec<String>>>) = new_watching_channel();

  let (job, _running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::CONFIGS_VERIFY).with_progress(channel))
    .expect("the job registers");

  // Entering a phase reports once; the later reports come from the registry.
  let _preparing: JobScope = job.enter(JobPhase::PREPARE, None);
  let entered: usize = received.lock().expect("recorded sends").len();

  registry.report_live();
  registry.report_live();

  let sent: Vec<String> = received.lock().expect("recorded sends").clone();

  assert_eq!(sent.len(), entered + 2, "each ask reaches the watcher");
  assert!(
    sent.last().expect("a snapshot was sent").contains(JobPhase::PREPARE),
    "the snapshot names the phase the job is in: {sent:?}"
  );
}

#[test]
fn does_not_report_a_job_that_has_spoken_recently() {
  let registry: Arc<JobRegistry> = new_registry_reporting_every(Duration::from_secs(3600));
  let (channel, received): (Channel<JobProgress>, Arc<Mutex<Vec<String>>>) = new_watching_channel();

  let (job, _running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::CONFIGS_VERIFY).with_progress(channel))
    .expect("the job registers");

  let _preparing: JobScope = job.enter(JobPhase::PREPARE, None);
  let entered: usize = received.lock().expect("recorded sends").len();

  registry.report_live();

  assert_eq!(
    received.lock().expect("recorded sends").len(),
    entered,
    "the job had spoken within its interval, so the ask added nothing"
  );
}

#[test]
fn reports_nothing_for_a_job_that_is_between_phases() {
  let registry: Arc<JobRegistry> = new_registry_reporting_every(Duration::ZERO);
  let (channel, received): (Channel<JobProgress>, Arc<Mutex<Vec<String>>>) = new_watching_channel();

  let (_job, _running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::CONFIGS_VERIFY).with_progress(channel))
    .expect("the job registers");

  registry.report_live();

  assert!(received.lock().expect("recorded sends").is_empty());
}

#[test]
fn stops_reporting_a_job_that_has_finished() {
  let registry: Arc<JobRegistry> = new_registry_reporting_every(Duration::ZERO);
  let (channel, received): (Channel<JobProgress>, Arc<Mutex<Vec<String>>>) = new_watching_channel();

  let (job, mut running): (JobHandle, JobRegistration) = registry
    .register(JobStart::new(Uuid::new_v4(), kinds::CONFIGS_VERIFY).with_progress(channel))
    .expect("the job registers");

  let preparing: JobScope = job.enter(JobPhase::PREPARE, None);

  drop(preparing);
  running.conclude(JobOutcome::Completed, None);

  let settled: usize = received.lock().expect("recorded sends").len();

  registry.report_live();

  assert_eq!(received.lock().expect("recorded sends").len(), settled);
}

/// The hour-long interval keeps the reporting thread from reporting a second time during the test.
#[test]
fn starting_reporting_twice_leaves_one_reporter() {
  let registry: Arc<JobRegistry> = new_registry_reporting_every(Duration::from_secs(3600)).start_reporting();

  assert!(
    Arc::ptr_eq(&registry, &Arc::clone(&registry).start_reporting()),
    "the second start answers with the registry it was given"
  );
}
