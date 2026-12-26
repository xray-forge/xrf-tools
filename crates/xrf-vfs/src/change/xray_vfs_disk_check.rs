use std::time::Instant;

use xrf_collections::{BTreeSet, HashMap};

use crate::change::XrayChange;
use crate::mount::{XrayMount, XrayMountId};
use crate::search::XrayLookupScope;
use crate::source::XrayFileStamp;
use crate::vfs::XrayVfs;
use crate::vfs::cache::XrayStampedCopy;

impl XrayVfs {
  /// Lists retained loose copies whose file changed on disk since it was read, in the mounts `scopes` reach, as changes
  /// for [`Self::apply`]. Files without a retained value are not checked.
  pub(crate) fn list_changed_on_disk(&self, scopes: &[XrayLookupScope]) -> Vec<XrayChange> {
    // todo: Watch the mounted loose roots and apply each change as it lands, which also sees files created and deleted
    //  behind every reader, so an open need not look.
    let started: Instant = Instant::now();
    let mounts: HashMap<u64, &XrayMount> = scopes
      .iter()
      .flat_map(|scope| self.mounts_in(scope))
      .filter(|mount| mount.is_writable())
      .map(|mount| (mount.get_opening(), mount))
      .collect();
    let copies: Vec<XrayStampedCopy> = self.get_cache().list_stamped(|opening| mounts.contains_key(&opening));
    // Each file is checked once, however many values were parsed from it.
    let mut looked: HashMap<(u64, &str), Option<XrayFileStamp>> = HashMap::new();
    let mut changed: BTreeSet<(XrayMountId, String)> = BTreeSet::new();

    for copy in &copies {
      let mount: &XrayMount = mounts[&copy.opening];
      let Ok(logical_path) = mount.to_logical_path(&copy.path) else {
        continue;
      };

      // A value of an older revision is never served to readers of this snapshot.
      if copy.revision != self.get_revisions().get_file(mount.get_id(), &logical_path) {
        continue;
      }

      let now: Option<XrayFileStamp> = *looked
        .entry((copy.opening, copy.path.as_str()))
        .or_insert_with(|| mount.get_source().get_stamp(&copy.path));

      if now != Some(copy.stamp) {
        changed.insert((mount.get_id(), logical_path.into_owned()));
      }
    }

    log::debug!(
      "Looked at {} retained loose file(s) on disk in {:.1?}: {} changed",
      looked.len(),
      started.elapsed(),
      changed.len()
    );

    changed
      .into_iter()
      .filter_map(|(mount, path)| XrayChange::modified(mount, &path).ok())
      .collect()
  }
}
