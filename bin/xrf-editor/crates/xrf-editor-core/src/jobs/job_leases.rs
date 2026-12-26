use uuid::Uuid;
use xrf_collections::BTreeMap;

use crate::jobs::job_resource::JobResource;

/// Exclusive claims of one job: its exclusion group and its write destinations, compared independently.
struct HeldLeases {
  group: Option<String>,
  resources: Vec<JobResource>,
}

/// Claims of every running job, by job identity.
#[derive(Default)]
pub(super) struct JobLeases {
  held: BTreeMap<Uuid, HeldLeases>,
}

impl JobLeases {
  /// Returns a job whose claims conflict with the requested ones, with the group or destination in conflict. It takes
  /// nothing.
  pub(super) fn find_conflict(&self, group: Option<&str>, resources: &[JobResource]) -> Option<(Uuid, String)> {
    for (id, held) in &self.held {
      if let Some(group) = group
        && held.group.as_deref() == Some(group)
      {
        return Some((*id, group.to_owned()));
      }

      for resource in resources {
        if held.resources.iter().any(|other| resource.overlaps(other)) {
          return Some((*id, resource.describe()));
        }
      }
    }

    None
  }

  /// Records the claims of a job. Call it under the registry lock that covered [`Self::find_conflict`].
  pub(super) fn take(&mut self, id: Uuid, group: Option<String>, resources: Vec<JobResource>) {
    self.held.insert(id, HeldLeases { group, resources });
  }

  pub(super) fn release(&mut self, id: Uuid) {
    self.held.remove(&id);
  }
}
