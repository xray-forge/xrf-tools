use std::io::Result as IoResult;
use std::time::Instant;

use xrf_collections::{BTreeMap, HashMap};

use crate::change::{XrayChange, XrayChangeKind};
use crate::mount::{XrayMount, XrayMountId};
use crate::search::XrayLookupScope;
use crate::source::XrayFileStamp;
use crate::vfs::XrayVfs;
use crate::vfs::cache::XrayStampedCopy;

impl XrayVfs {
  /// Lists retained loose copies whose file changed or was deleted on disk since it was read, in the mounts `scopes`
  /// reach, as changes for [`Self::apply`]. Files without a retained value are not checked.
  pub(crate) fn list_changed_on_disk(&self, scopes: &[XrayLookupScope]) -> Vec<XrayChange> {
    // todo: Watch the mounted loose roots and apply each change as it lands, which also sees files created on disk
    //  and deleted ones nothing has read, so an open need not look.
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
    let mut changed: BTreeMap<(XrayMountId, String), XrayChangeKind> = BTreeMap::new();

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
        Ok(None) => XrayChangeKind::Deleted,
        // A file that cannot be inspected still exists, so it is read again, which reports the reason.
        Ok(Some(_)) | Err(_) => XrayChangeKind::Modified,
      };

      changed.insert((mount.get_id(), logical_path.into_owned()), kind);
    }

    log::debug!(
      "Looked at {} retained loose file(s) on disk in {:.1?}: {} changed",
      looked.len(),
      started.elapsed(),
      changed.len()
    );

    changed
      .into_iter()
      .filter_map(|((mount, path), kind)| XrayChange::new(mount, &path, kind).ok())
      .collect()
  }
}
