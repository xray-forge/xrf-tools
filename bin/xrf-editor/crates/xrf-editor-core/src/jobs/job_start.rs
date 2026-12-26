use serde::Serialize;
use serde_json::Value;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_job::JobProgress;

use crate::jobs::{JobKind, JobResource};

/// Description of a job to start.
pub struct JobStart {
  /// Identity, created by the frontend before the command is sent, so a cancellation can arrive before the job.
  pub(super) id: Uuid,
  /// Kind of work, by which a rebuilt view finds its run again.
  pub(super) kind: JobKind,
  /// Destinations the job holds exclusively while it runs; a second job for the same one is refused.
  pub(super) resources: Vec<JobResource>,
  /// Group in which one job runs at a time, regardless of destinations.
  pub(super) exclusion_group: Option<String>,
  /// Serialized request, which the registry never reads.
  pub(super) request: Option<Value>,
  /// Channel of the page watching the job, or `None` without one.
  pub(super) progress: Option<Channel<JobProgress>>,
}

impl JobStart {
  /// Creates a job of `kind` under `id`, without claims, request or watcher.
  pub fn new(id: Uuid, kind: JobKind) -> Self {
    Self {
      id,
      kind,
      resources: Vec::new(),
      exclusion_group: None,
      request: None,
      progress: None,
    }
  }

  /// Claims `resources` for as long as the job runs.
  pub fn with_resources(mut self, resources: Vec<JobResource>) -> Self {
    self.resources = resources;

    self
  }

  /// Allows one job of this kind at a time, across all windows.
  pub fn with_kind_exclusion(self) -> Self {
    let kind: JobKind = self.kind;

    self.with_exclusion_group(kind.as_str())
  }

  /// Allows one job of `group` at a time, across all windows, for kinds that exclude each other.
  pub fn with_exclusion_group(mut self, group: impl Into<String>) -> Self {
    self.exclusion_group = Some(group.into());

    self
  }

  /// Records the request for the listing. One that cannot be serialized is logged and left out.
  pub fn with_request<T: Serialize>(mut self, request: &T) -> Self {
    self.request = serde_json::to_value(request)
      .inspect_err(|error| log::warn!("Job request was not retained: {error}"))
      .ok();

    self
  }

  /// Reports progress to `progress` until another page attaches.
  pub fn with_progress(mut self, progress: Channel<JobProgress>) -> Self {
    self.progress = Some(progress);

    self
  }

  /// Returns the job's identity.
  pub fn get_id(&self) -> Uuid {
    self.id
  }

  /// Returns the job's kind.
  pub fn get_kind(&self) -> JobKind {
    self.kind
  }
}
