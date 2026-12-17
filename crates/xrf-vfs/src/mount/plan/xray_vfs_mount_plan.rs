use xrf_error::XrfResult;
use xrf_fs::format_path;

use crate::mount::{XrayMountId, XrayMountPlan, XrayOpenedSources, XrayPlannedMount, XraySkippedMount};
use crate::source::XrayAssetSource;
use crate::vfs::XrayVfs;

impl XrayVfs {
  /// A snapshot holding what a plan mounts, for a test about one plan's sources.
  #[cfg(test)]
  pub(crate) fn from_plan(plan: &XrayMountPlan) -> XrfResult<Self> {
    let mut vfs: Self = Self::new();

    vfs.mount_plan(plan, &mut XrayOpenedSources::default())?;

    Ok(vfs)
  }

  /// Mounts each planned source that can be opened, in plan order, behind the mounts already present: as `opened` holds
  /// it, or opened here where it does not.
  pub(crate) fn mount_plan(
    &mut self,
    plan: &XrayMountPlan,
    opened: &mut XrayOpenedSources,
  ) -> XrfResult<Vec<XrayMountId>> {
    let mut mounted: Vec<XrayMountId> = Vec::with_capacity(plan.len());

    for planned in plan.get_mounts() {
      if self.planned_mount(planned).is_none() && self.skipped_mount(&planned.path, planned.kind).is_some() {
        continue;
      }

      match self.mount_planned(planned, opened) {
        Ok(id) => {
          self.record_origin(id, &planned.origin);
          mounted.push(id);
        }
        Err(error) => {
          log::warn!(
            "Skipping planned mount {} at {}: {error}",
            planned.origin,
            format_path(&planned.path)
          );

          self.record_skipped(
            planned.kind,
            XraySkippedMount {
              origin: planned.origin.clone(),
              path: planned.path.clone(),
              reason: error.to_string(),
            },
          );
        }
      }
    }

    Ok(mounted)
  }

  /// The mounts a plan produced, in plan order, where every source it names is settled already; `None` where one is
  /// not, which only [`Self::mount_plan`] can settle.
  pub(crate) fn find_mounted_plan(&self, plan: &XrayMountPlan) -> Option<Vec<XrayMountId>> {
    let mut mounted: Vec<XrayMountId> = Vec::with_capacity(plan.len());

    for planned in plan.get_mounts() {
      match self.planned_mount(planned) {
        Some(id) => mounted.push(id),
        None => {
          self.skipped_mount(&planned.path, planned.kind)?;
        }
      }
    }

    Some(mounted)
  }

  /// Forgets the recorded failures among the sources a plan names, so mounting it again tries them, and leaves every
  /// other plan's settled.
  pub(crate) fn forget_skipped_mounts_of(&mut self, plan: &XrayMountPlan) {
    self.forget_skipped(|path, kind| {
      plan
        .get_mounts()
        .iter()
        .any(|planned| planned.kind == kind && planned.path == path)
    });
  }

  /// The recorded failures among the sources a plan names, in plan order.
  pub(crate) fn list_skipped_mounts_of(&self, plan: &XrayMountPlan) -> Vec<XraySkippedMount> {
    plan
      .get_mounts()
      .iter()
      .filter(|planned| self.planned_mount(planned).is_none())
      .filter_map(|planned| self.skipped_mount(&planned.path, planned.kind))
      .cloned()
      .collect()
  }

  /// The sources a plan names that are neither mounted nor recorded as failed, in plan order.
  pub(crate) fn list_unsettled_of<'a>(&self, plan: &'a XrayMountPlan) -> impl Iterator<Item = &'a XrayPlannedMount> {
    plan.get_mounts().iter().filter(|planned| {
      self.planned_mount(planned).is_none() && self.skipped_mount(&planned.path, planned.kind).is_none()
    })
  }

  /// Mounts one planned source, or reuses the mount an earlier plan opened from its path.
  fn mount_planned(&mut self, planned: &XrayPlannedMount, opened: &mut XrayOpenedSources) -> XrfResult<XrayMountId> {
    // Checked before opening the source, because opening it is what indexes the tree or the name table.
    if let Some(existing) = self.planned_mount(planned) {
      log::debug!(
        "Reusing mount {existing:?} for already-mounted {} at {}",
        planned.origin,
        format_path(&planned.path)
      );

      return Ok(existing);
    }

    let source: Box<dyn XrayAssetSource> = opened.take(planned).unwrap_or_else(|| planned.open())?;
    let id: XrayMountId = self.mount(&planned.base, source)?;

    self.record_planned(planned, id);

    Ok(id)
  }
}
