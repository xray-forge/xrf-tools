use std::cmp::Reverse;
use std::fmt::Display;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_collections::{HashMap, VecDeque};
use xrf_job::{JobHandle, JobOutcome, JobProgress, ProgressSink};
use xrf_units::{format_duration, wall_clock_millis};

use crate::execution::ExecutionState;
use crate::jobs::job_description::JobDescription;
use crate::jobs::job_leases::JobLeases;
use crate::jobs::job_progress_sink::JobProgressSink;
use crate::jobs::job_registration::JobRegistration;
use crate::jobs::job_result::JobResult;
use crate::jobs::job_start::JobStart;
use crate::jobs::{JobKind, JobResource};
use crate::tauri_result::TauriResult;

/// Number of finished jobs the listing keeps.
const RETAINED_JOBS: usize = 20;

/// Number of cancellations kept for jobs that have not registered yet.
const RETAINED_TOMBSTONES: usize = 32;

/// Running job.
struct LiveJob {
  kind: JobKind,
  lease_keys: Vec<String>,
  started_at: Instant,
  /// Start time on the wall clock, in milliseconds since the Unix epoch.
  started_at_epoch: u64,
  /// Handle the registry cancels the job and reads its progress through.
  handle: JobHandle,
  /// Destination of the job's progress, replaced when a reloaded page attaches.
  sink: Arc<JobProgressSink>,
  /// Request as the command described it, the only record of it once the page that sent it is gone.
  request: Option<Value>,
  is_cancel_requested: bool,
}

impl LiveJob {
  /// Describes the job for the listing, as running when `job_result` is absent and as finished otherwise.
  fn describe(&self, id: Uuid, job_result: Option<JobResult>) -> JobDescription {
    let (outcome, error, result) = match job_result {
      Some(job_result) => (Some(job_result.outcome), job_result.error, job_result.value),
      None => (None, None, None),
    };

    JobDescription {
      id,
      kind: self.kind,
      lease_keys: self.lease_keys.clone(),
      request: self.request.clone(),
      is_cancel_requested: self.is_cancel_requested,
      progress: self.handle.get_progress(),
      outcome,
      error,
      result,
      duration: self.started_at.elapsed(),
      started_at: self.started_at_epoch,
    }
  }
}

#[derive(Default)]
struct RegistryState {
  live: HashMap<Uuid, LiveJob>,
  leases: JobLeases,
  finished: VecDeque<JobDescription>,
  /// Cancellations that arrived before their job, newest last.
  tombstones: VecDeque<Uuid>,
}

/// Reason a job was not admitted.
enum JobError {
  /// Job identity that already started, running or finished.
  Repeated,
  /// Job that cannot start now, with the reason.
  Refused(String),
}

impl From<String> for JobError {
  fn from(reason: String) -> Self {
    Self::Refused(reason)
  }
}

impl RegistryState {
  /// Returns whether the job `id` was already started and is running or still listed as finished.
  fn is_known(&self, id: Uuid) -> bool {
    self.live.contains_key(&id) || self.has_finished(id)
  }

  /// Returns whether the job `id` is among the listed finished ones.
  fn has_finished(&self, id: Uuid) -> bool {
    self.finished.iter().any(|finished| finished.id == id)
  }

  /// Lists a finished job, dropping the oldest once the listing is full.
  fn retain_finished(&mut self, description: JobDescription) {
    self.finished.push_back(description);

    while self.finished.len() > RETAINED_JOBS {
      self.finished.pop_front();
    }
  }

  /// Keeps a cancellation for a job that has not registered yet, dropping the oldest once full.
  fn remember_cancel(&mut self, id: Uuid) {
    if self.tombstones.contains(&id) {
      return;
    }

    self.tombstones.push_back(id);

    while self.tombstones.len() > RETAINED_TOMBSTONES {
      self.tombstones.pop_front();
    }
  }

  /// Removes the cancellation waiting for the job `id`, and returns whether there was one.
  fn take_tombstone(&mut self, id: Uuid) -> bool {
    match self.tombstones.iter().position(|waiting| *waiting == id) {
      Some(index) => {
        self.tombstones.remove(index);

        true
      }
      None => false,
    }
  }
}

/// Registry of the running jobs, their exclusive claims, and the recently finished jobs.
pub struct JobRegistry {
  state: Mutex<RegistryState>,
  /// Interval at which running jobs report progress.
  interval: Duration,
  /// Whether the reporting thread runs, so a second start does nothing.
  is_reporting: AtomicBool,
}

impl JobRegistry {
  /// Creates a registry with the default progress interval of `xrf-job`.
  pub fn new() -> Self {
    Self::with_interval(JobHandle::DEFAULT_PROGRESS_INTERVAL)
  }

  /// Creates a registry whose jobs report at `interval`.
  pub fn with_interval(interval: Duration) -> Self {
    Self {
      state: Mutex::new(RegistryState::default()),
      interval,
      is_reporting: AtomicBool::new(false),
    }
  }

  /// Registers the job, runs `work` on the application's pool and records its result before releasing its leases.
  ///
  /// The answer is kept for the listing. `get_outcome` tells whether a successful answer is from a cancelled run.
  ///
  /// # Errors
  ///
  /// Returns an error when the job cannot start, the work fails, or the pool's task does not finish.
  pub async fn run<T, E, F>(
    self: &Arc<Self>,
    execution: &ExecutionState,
    start: JobStart,
    work: F,
    get_outcome: fn(&T) -> JobOutcome,
  ) -> TauriResult<T>
  where
    T: Serialize + Send + 'static,
    E: Display,
    F: FnOnce(JobHandle) -> Result<T, E> + Send + 'static,
  {
    let kind: JobKind = start.kind;
    let (job, registration): (JobHandle, JobRegistration) = self.register(start)?;

    execution
      .run_blocking(&format!("Job {kind}"), move || {
        registration.settle(work(job), get_outcome)
      })
      .await?
  }

  /// Runs a job as [`Self::run`] does, but outside the pool through [`ExecutionState::run_waiting`], for work that
  /// often waits on the render thread.
  ///
  /// # Errors
  ///
  /// Returns an error when the job cannot start, its worker cannot start, the work fails, or its task does not finish.
  pub async fn run_waiting<T, E, F>(
    self: &Arc<Self>,
    execution: &ExecutionState,
    start: JobStart,
    work: F,
    get_outcome: fn(&T) -> JobOutcome,
  ) -> TauriResult<T>
  where
    T: Serialize + Send + 'static,
    E: Display,
    F: FnOnce(JobHandle) -> Result<T, E> + Send + 'static,
  {
    let kind: JobKind = start.kind;
    let (job, registration): (JobHandle, JobRegistration) = self.register(start)?;

    execution
      .run_waiting(&format!("Job {kind}"), move || {
        registration.settle(work(job), get_outcome)
      })
      .await?
  }

  /// Registers a job without running it, for tests that check conflicts with its leases. Dropping the second value
  /// finishes the job and releases them.
  ///
  /// # Errors
  ///
  /// Returns an error when the job cannot start.
  #[cfg(any(test, feature = "fixtures"))]
  pub fn register_fixture(self: &Arc<Self>, start: JobStart) -> TauriResult<(JobHandle, impl Sized + use<>)> {
    self.register(start)
  }

  /// Registers the job as running, with its leases, and logs the start or its refusal.
  pub(crate) fn register(self: &Arc<Self>, start: JobStart) -> TauriResult<(JobHandle, JobRegistration)> {
    let id: Uuid = start.id;
    let kind: JobKind = start.kind;

    match self.admit(start) {
      Ok((handle, registration)) => {
        match handle.is_cancelled() {
          true => log::info!("Started job {kind} '{id}', already cancelled"),
          false => log::info!("Started job {kind} '{id}'"),
        }

        Ok((handle, registration))
      }
      // A repeated start is expected. Tauri sends a command again over `postMessage` when its custom-protocol request
      // fails, and a page reload fails every request in flight.
      Err(JobError::Repeated) => {
        log::info!("Ignored a repeated start of job {kind} '{id}'");

        Err(format!("Job '{id}' has already been started"))
      }
      Err(JobError::Refused(reason)) => {
        log::warn!("{reason}");

        Err(reason)
      }
    }
  }

  /// Takes the leases and lists the job as running, or returns the reason it cannot start.
  fn admit(self: &Arc<Self>, start: JobStart) -> Result<(JobHandle, JobRegistration), JobError> {
    let JobStart {
      id,
      kind,
      resources,
      exclusion_group,
      request,
      progress,
    } = start;

    let resources: Vec<JobResource> = resources.iter().map(JobResource::resolve).collect::<TauriResult<_>>()?;
    let mut lease_keys: Vec<String> = resources.iter().map(JobResource::describe).collect();

    if let Some(group) = &exclusion_group {
      lease_keys.push(group.clone());
    }

    let sink: Arc<JobProgressSink> = Arc::new(match progress {
      Some(channel) => JobProgressSink::new(channel),
      None => JobProgressSink::detached(),
    });

    let reporting: Arc<dyn ProgressSink> = Arc::clone(&sink) as Arc<dyn ProgressSink>;
    let handle: JobHandle = JobHandle::with_interval(reporting, self.interval);
    let mut state: MutexGuard<'_, RegistryState> = self.lock();

    if state.is_known(id) {
      return Err(JobError::Repeated);
    }

    if let Some((owner, taken)) = state.leases.find_conflict(exclusion_group.as_deref(), &resources) {
      let holder: Option<&LiveJob> = state.live.get(&owner);

      return Err(JobError::Refused(format!(
        "Cannot start {kind}: {} is already working on '{taken}'.",
        holder.map_or("another job", |job| job.kind.as_str())
      )));
    }

    // A cancellation that arrived first still counts, so the frontend can offer cancelling before the job is
    // acknowledged.
    if state.take_tombstone(id) {
      handle.cancel();
    }

    state.leases.take(id, exclusion_group, resources);

    let is_cancel_requested: bool = handle.is_cancelled();

    state.live.insert(
      id,
      LiveJob {
        kind,
        lease_keys,
        started_at: Instant::now(),
        started_at_epoch: wall_clock_millis(),
        handle: handle.clone(),
        sink,
        request,
        is_cancel_requested,
      },
    );

    Ok((handle, JobRegistration::new(Arc::clone(self), id)))
  }

  /// Sends a running job's progress to `channel` from now on, and returns whether the job is running.
  pub fn attach(&self, id: Uuid, channel: Channel<JobProgress>) -> bool {
    let state: MutexGuard<'_, RegistryState> = self.lock();

    let Some(job) = state.live.get(&id) else {
      return false;
    };

    job.sink.attach(channel);

    true
  }

  /// Cancels a running job and returns whether it was running. A cancellation for a job not registered yet is kept and
  /// applied when it registers.
  pub fn cancel(&self, id: Uuid) -> bool {
    let mut state: MutexGuard<'_, RegistryState> = self.lock();

    if let Some(job) = state.live.get_mut(&id) {
      job.is_cancel_requested = true;
      job.handle.cancel();

      let kind: JobKind = job.kind;

      drop(state);

      log::info!("Cancelling job {kind} '{id}'");

      return true;
    }

    // An unknown job may not have started yet, so its cancellation is kept. One for a job that never comes is dropped
    // later.
    if state.has_finished(id) {
      return false;
    }

    state.remember_cancel(id);

    false
  }

  /// Starts the thread that makes running jobs report at the interval, unless it already runs, and returns the
  /// registry.
  ///
  /// When the thread cannot start, jobs report only as they advance, and the next call tries again.
  pub fn start_reporting(self: Arc<Self>) -> Arc<Self> {
    if self.is_reporting.swap(true, Ordering::Relaxed) {
      return self;
    }

    let registry: Weak<Self> = Arc::downgrade(&self);
    let interval: Duration = self.interval;
    let spawned = thread::Builder::new().name("xrf-job-reports".into()).spawn(move || {
      // Upgraded only for one report, so the thread ends once the last owner drops the registry.
      while let Some(live) = registry.upgrade() {
        live.report_live();
        drop(live);
        thread::sleep(interval);
      }
    });

    if let Err(error) = spawned {
      log::error!("Running jobs will report only as they advance, as no thread asks them: {error}");
      self.is_reporting.store(false, Ordering::Relaxed);
    }

    self
  }

  /// Makes every running job report its progress when its interval has passed.
  pub(super) fn report_live(&self) {
    let live: Vec<JobHandle> = {
      let state: MutexGuard<'_, RegistryState> = self.lock();

      state.live.values().map(|job| job.handle.clone()).collect()
    };

    for handle in live {
      handle.report_if_due();
    }
  }

  /// Lists every job: running ones first, the longest-running at the top, then finished ones, newest first.
  pub fn list(&self) -> Vec<JobDescription> {
    let state: MutexGuard<'_, RegistryState> = self.lock();
    let mut running: Vec<JobDescription> = state.live.iter().map(|(id, job)| job.describe(*id, None)).collect();

    // Sorted because a map has no order. The longest-running job stays first while shorter ones come and go.
    running.sort_by_key(|job| Reverse(job.duration));
    running.extend(state.finished.iter().rev().cloned());

    running
  }

  /// Releases a job's leases and lists it as finished.
  pub(super) fn finish(&self, id: Uuid, job_result: JobResult) {
    let mut state: MutexGuard<'_, RegistryState> = self.lock();

    let Some(job) = state.live.remove(&id) else {
      return;
    };

    let kind: JobKind = job.kind;
    let duration: Duration = job.started_at.elapsed();
    let outcome: JobOutcome = job_result.outcome;
    let error: Option<String> = job_result.error.clone();

    state.leases.release(id);
    state.retain_finished(job.describe(id, Some(job_result)));

    drop(state);

    let elapsed: String = format_duration(duration);

    // Every ending passes through here, including a panic in the command, so the result is logged only here.
    match outcome {
      JobOutcome::Completed => log::info!("Completed job {kind} '{id}' in {elapsed}"),
      JobOutcome::Cancelled => log::info!("Cancelled job {kind} '{id}' after {elapsed}"),
      JobOutcome::Failed => match error {
        Some(error) => log::error!("Failed job {kind} '{id}' after {elapsed}: {error}"),
        None => log::error!("Failed job {kind} '{id}' after {elapsed}, reporting no reason"),
      },
    }
  }

  /// Locks the state, ignoring poison: it is the only record of the running jobs, and refusing access would block every
  /// later job.
  fn lock(&self) -> MutexGuard<'_, RegistryState> {
    self.state.lock().unwrap_or_else(PoisonError::into_inner)
  }
}

impl Default for JobRegistry {
  fn default() -> Self {
    Self::new()
  }
}
