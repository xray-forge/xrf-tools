use std::cmp::Ordering;

use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};
use xrf_vfs::XrayAsset;

use crate::patch::ArchivePatchOptions;
use crate::patch::compare::{
  ArchivePatchChange, ArchivePatchDecision, ArchivePatchOrigins, ArchivePatchPending, ArchivePatchSide,
};
use crate::patch::config::ArchivePatchScope;
use crate::patch::world::{ArchivePatchChecksum, ArchivePatchRole, ArchivePatchWorld};

/// Differences between two mounted sides, with counts.
#[derive(Debug, Default)]
pub(crate) struct ArchivePatchComparison {
  pub(crate) added: Vec<ArchivePatchChange>,
  pub(crate) modified: Vec<ArchivePatchChange>,
  pub(crate) unchanged: usize,
  /// Number of entry pairs for which a payload was read to compute a checksum.
  pub(crate) payloads_read: usize,
  /// Volumes and loose roots the entries were read from.
  pub(crate) origins: ArchivePatchOrigins,
  /// Number of base entries in scope.
  base_listed: usize,
  target_listed: usize,
}

impl ArchivePatchComparison {
  /// Compares the entries of two sides in one pass over their sorted engine names.
  ///
  /// # Errors
  ///
  /// Returns the first payload read error in the order of the names, whatever order the workers ran in.
  pub(crate) fn of(
    base: &ArchivePatchWorld,
    target: &ArchivePatchWorld,
    scope: &ArchivePatchScope,
    job: &JobHandle,
    is_verifying_payload: bool,
  ) -> XrfResult<Self> {
    let base_entries: Vec<XrayAsset> = base.list_scoped(scope);
    let target_entries: Vec<XrayAsset> = target.list_scoped(scope);

    let comparing: JobScope = job.enter(ArchivePatchOptions::PHASE_COMPARE, Some(target_entries.len() as u64));
    let mut comparison: Self = Self {
      base_listed: base_entries.len(),
      target_listed: target_entries.len(),
      ..Self::default()
    };
    let (mut left, mut right) = (0usize, 0usize);
    let mut pending: Vec<ArchivePatchPending> = Vec::new();

    while let Some(order) = Self::next(&base_entries[left..], &target_entries[right..]) {
      if job.is_cancelled() {
        break;
      }

      match order {
        Ordering::Less => {
          // A patch cannot remove an entry, so one that only the base holds is not reported.
          left += 1;
        }
        Ordering::Greater => {
          let entry: &XrayAsset = &target_entries[right];
          let side: ArchivePatchSide = target.to_side(entry, &mut comparison.origins);

          comparison
            .added
            .push(ArchivePatchChange::added(Self::name_of(entry), side));

          right += 1;
          comparing.advance();
        }
        Ordering::Equal => {
          comparison.plan_pair(base, target, &base_entries[left], &target_entries[right], &mut pending);

          left += 1;
          right += 1;
        }
      }
    }

    comparison.settle(base, target, pending, &comparing, job, is_verifying_payload)?;

    Ok(comparison)
  }

  /// Compares the pairs of equal size in parallel and records the results in the order of `pending`.
  ///
  /// # Errors
  ///
  /// Returns the first read error in that order.
  fn settle(
    &mut self,
    base: &ArchivePatchWorld,
    target: &ArchivePatchWorld,
    pending: Vec<ArchivePatchPending>,
    comparing: &JobScope,
    job: &JobHandle,
    is_verifying_payload: bool,
  ) -> XrfResult<()> {
    // Runs on the pool the caller installed, and collecting an indexed iterator keeps the order of `pending`.
    let decided: Vec<XrfResult<ArchivePatchDecision>> = pending
      .par_iter()
      .map(|entry| {
        if job.is_cancelled() {
          return Ok(ArchivePatchDecision::cancelled());
        }

        let decision: XrfResult<ArchivePatchDecision> = Self::decide(base, target, &entry.name, is_verifying_payload);

        comparing.advance();

        decision
      })
      .collect();

    for (entry, decision) in pending.into_iter().zip(decided) {
      let decision: ArchivePatchDecision = decision?;

      if decision.is_payload_read {
        self.payloads_read += 1;
      }

      if decision.is_alike {
        self.unchanged += 1;
      } else {
        self
          .modified
          .push(ArchivePatchChange::modified(&entry.name, entry.base, entry.target));
      }
    }

    Ok(())
  }

  /// Returns the engine names of the added and modified entries, sorted.
  pub(crate) fn to_carried_names(&self) -> Vec<&str> {
    let mut names: Vec<&str> = self
      .added
      .iter()
      .chain(self.modified.iter())
      .map(|change| change.name.as_str())
      .collect();

    names.sort_unstable();

    names
  }

  /// Returns the parent directories of the carried entries, sorted and unique, for the directory rows of the patch.
  ///
  /// The walk up from each name stops at a directory already recorded, because its parents were recorded with it.
  pub(crate) fn list_carried_directories(carried: &[&str]) -> Vec<String> {
    let mut directories: BTreeSet<String> = BTreeSet::new();

    for name in carried {
      let mut ancestor: &str = name;

      while let Some((parent, _)) = ancestor.rsplit_once('\\') {
        if !directories.insert(parent.to_owned()) {
          break;
        }

        ancestor = parent;
      }
    }

    directories.into_iter().collect()
  }

  pub(crate) fn get_carried_count(&self) -> usize {
    self.added.len() + self.modified.len()
  }

  /// Returns the total unpacked bytes of the added and modified target entries.
  pub(crate) fn get_carried_size(&self) -> u64 {
    self
      .added
      .iter()
      .chain(self.modified.iter())
      .filter_map(|change| change.target.as_ref())
      .map(|side| side.size)
      .sum()
  }

  /// Returns the number of entries in scope on one side.
  pub(crate) const fn get_listed_count(&self, role: ArchivePatchRole) -> usize {
    match role {
      ArchivePatchRole::Base => self.base_listed,
      ArchivePatchRole::Target => self.target_listed,
    }
  }

  /// Compares the next names of both sides, or returns `None` when both are used up. A side that ran out counts as
  /// greater.
  fn next(base: &[XrayAsset], target: &[XrayAsset]) -> Option<Ordering> {
    match (base.first(), target.first()) {
      (Some(base), Some(target)) => Some(Self::name_of(base).cmp(Self::name_of(target))),
      (Some(_), None) => Some(Ordering::Less),
      (None, Some(_)) => Some(Ordering::Greater),
      (None, None) => None,
    }
  }

  /// Records a pair of different size as modified, and adds a pair of equal size to `pending`.
  ///
  /// Origins are interned here and not in the parallel phase, because they are the only shared mutable state.
  fn plan_pair(
    &mut self,
    base: &ArchivePatchWorld,
    target: &ArchivePatchWorld,
    base_entry: &XrayAsset,
    target_entry: &XrayAsset,
    pending: &mut Vec<ArchivePatchPending>,
  ) {
    let name: &str = Self::name_of(target_entry);
    let base_side: ArchivePatchSide = base.to_side(base_entry, &mut self.origins);
    let target_side: ArchivePatchSide = target.to_side(target_entry, &mut self.origins);

    if base_side.size == target_side.size {
      pending.push(ArchivePatchPending {
        name: name.to_owned(),
        base: base_side,
        target: target_side,
      });

      return;
    }

    self
      .modified
      .push(ArchivePatchChange::modified(name, base_side, target_side));
  }

  /// Compares two entries of equal size by checksum, and by bytes when `is_verifying_payload` is set.
  fn decide(
    base: &ArchivePatchWorld,
    target: &ArchivePatchWorld,
    name: &str,
    is_verifying_payload: bool,
  ) -> XrfResult<ArchivePatchDecision> {
    let base_checksum: ArchivePatchChecksum = base.read_checksum(name)?;
    let target_checksum: ArchivePatchChecksum = target.read_checksum(name)?;
    let is_payload_read: bool = base_checksum.is_hashed() || target_checksum.is_hashed();

    if base_checksum.get_value() != target_checksum.get_value() {
      return Ok(ArchivePatchDecision {
        is_alike: false,
        is_payload_read,
      });
    }

    // The engine trusts an equal CRC32 too, so two more full reads are optional.
    let is_alike: bool = if is_verifying_payload {
      base.read_bytes(name)? == target.read_bytes(name)?
    } else {
      true
    };

    Ok(ArchivePatchDecision {
      is_alike,
      is_payload_read,
    })
  }

  /// Returns the engine name of an entry.
  fn name_of(asset: &XrayAsset) -> &str {
    asset.get_logical_path().as_str()
  }
}

#[cfg(test)]
mod tests {
  use super::ArchivePatchComparison;

  #[test]
  fn every_ancestor_of_a_carried_entry_is_listed_once() {
    assert_eq!(
      ArchivePatchComparison::list_carried_directories(&["configs\\weapons\\ak74.ltx", "configs\\system.ltx"]),
      ["configs", "configs\\weapons"]
    );
  }

  #[test]
  fn an_entry_at_the_root_contributes_no_directory() {
    assert!(ArchivePatchComparison::list_carried_directories(&["system.ltx"]).is_empty());
  }
}
