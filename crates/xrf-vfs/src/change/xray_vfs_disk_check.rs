use std::io::Result as IoResult;
use std::time::Instant;

use xrf_collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use xrf_error::XrfResult;

use crate::change::{XrayChange, XrayChangeKind, XrayWalkedMount};
use crate::mount::{XrayMount, XrayMountId};
use crate::search::XrayLookupScope;
use crate::source::{XrayAssetSource, XrayFileStamp};
use crate::vfs::XrayVfs;
use crate::vfs::cache::XrayStampedCopy;

impl XrayVfs {
  /// Lists the writable mounts the scopes reach that `known` holds too.
  pub(crate) fn list_known_writable(&self, known: &Self, scopes: &[XrayLookupScope]) -> Vec<XrayMountId> {
    let known: HashSet<u64> = known.get_mounts().iter().map(XrayMount::get_opening).collect();
    let mut seen: HashSet<XrayMountId> = HashSet::new();

    scopes
      .iter()
      .flat_map(|scope| self.mounts_in(scope))
      .filter(|mount| mount.is_writable() && known.contains(&mount.get_opening()) && seen.insert(mount.get_id()))
      .map(XrayMount::get_id)
      .collect()
  }

  /// Reads each of `mounts` again, in parallel on the caller's pool or on this thread. One that cannot be read is left
  /// out.
  pub(crate) fn read_mounts_again(&self, mounts: &[XrayMountId], is_parallel: bool) -> Vec<XrayWalkedMount> {
    mounts
      .iter()
      .filter_map(|id| {
        let read: XrfResult<Option<Box<dyn XrayAssetSource>>> = self.get_mount(*id).and_then(|mount| {
          if is_parallel {
            mount.get_source().read_again_parallel()
          } else {
            mount.get_source().read_again()
          }
        });
        let source: Box<dyn XrayAssetSource> = read
          .inspect_err(|error| log::warn!("Could not read a mount again: {error}"))
          .ok()??;

        Some(XrayWalkedMount { mount: *id, source })
      })
      .collect()
  }

  /// Returns this snapshot over the sources of `walked`, at the same revision.
  pub(crate) fn with_walked(&self, walked: Vec<XrayWalkedMount>) -> Self {
    let mut next: Self = self.fork();

    for XrayWalkedMount { mount, source } in walked {
      next.replace_source(mount, source);
    }

    next
  }

  /// Lists the files changed on disk behind this snapshot, as changes for [`Self::apply`]: those created or deleted in
  /// a mount of `walked`, and retained loose copies modified or deleted in the mounts `scopes` reach. A modified file
  /// without a retained value is not found.
  pub(crate) fn list_changed_on_disk(&self, scopes: &[XrayLookupScope], walked: &[XrayWalkedMount]) -> Vec<XrayChange> {
    let started: Instant = Instant::now();
    let mounts: HashMap<u64, &XrayMount> = scopes
      .iter()
      .flat_map(|scope| self.mounts_in(scope))
      .filter(|mount| mount.is_writable())
      .map(|mount| (mount.get_opening(), mount))
      .collect();
    let copies: Vec<XrayStampedCopy> = self.get_cache().list_stamped(|opening| mounts.contains_key(&opening));
    // Each file is checked once, however many values were parsed from it.
    let mut looked: HashMap<(u64, &str), IoResult<Option<XrayFileStamp>>> = HashMap::new();
    let mut changed: BTreeMap<(XrayMountId, String), XrayChangeKind> = self.list_moved_entries(walked);

    for copy in &copies {
      let mount: &XrayMount = mounts[&copy.opening];
      let Ok(logical_path) = mount.to_logical_path(&copy.path) else {
        continue;
      };

      // A value of an older revision is never served to readers of this snapshot.
      if copy.revision != self.get_revisions().get_file(mount.get_id(), &logical_path) {
        continue;
      }

      let now: &IoResult<Option<XrayFileStamp>> = looked
        .entry((copy.opening, copy.path.as_str()))
        .or_insert_with(|| mount.get_source().get_stamp(&copy.path));

      let kind: XrayChangeKind = match now {
        Ok(Some(stamp)) if *stamp == copy.stamp => continue,
        // Another file may have taken the identity of the one that is gone.
        Ok(None) if Self::is_walked(walked, mount.get_id(), &copy.path) => XrayChangeKind::Modified,
        Ok(None) => XrayChangeKind::Deleted,
        // A file that cannot be inspected still exists, so it is read again, which reports the reason.
        Ok(Some(_)) | Err(_) => XrayChangeKind::Modified,
      };

      changed.insert((mount.get_id(), logical_path.into_owned()), kind);
    }

    log::debug!(
      "Compared {} mount(s) and {} retained loose file(s) with the disk in {:.1?}: {} changed",
      walked.len(),
      looked.len(),
      started.elapsed(),
      changed.len()
    );

    changed
      .into_iter()
      .filter_map(|((mount, path), kind)| XrayChange::new(mount, &path, kind).ok())
      .collect()
  }

  /// Lists by logical path the entries that `walked` holds and this snapshot does not, and the other way round.
  fn list_moved_entries(&self, walked: &[XrayWalkedMount]) -> BTreeMap<(XrayMountId, String), XrayChangeKind> {
    let mut moved: BTreeMap<(XrayMountId, String), XrayChangeKind> = BTreeMap::new();

    for XrayWalkedMount { mount: id, source } in walked {
      let Ok(mount) = self.get_mount(*id) else {
        continue;
      };
      let held: BTreeSet<String> = mount.get_source().list_entries(None).collect();
      let found: BTreeSet<String> = source.list_entries(None).collect();
      let created = found.difference(&held).map(|path| (path, XrayChangeKind::Created));
      let deleted = held.difference(&found).map(|path| (path, XrayChangeKind::Deleted));

      for (path, kind) in created.chain(deleted) {
        if let Ok(logical_path) = mount.to_logical_path(path) {
          moved.insert((*id, logical_path.into_owned()), kind);
        }
      }
    }

    moved
  }

  fn is_walked(walked: &[XrayWalkedMount], mount: XrayMountId, path: &str) -> bool {
    walked.iter().any(|it| it.mount == mount && it.source.contains(path))
  }
}
