use std::borrow::Cow;
use std::path::{Path, PathBuf};

use xrf_collections::{BTreeMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::{HostRelativePath, format_path};

use crate::change::disk::XrayDiskSwap;
use crate::change::transaction::XrayTransactionTarget;
use crate::change::{XrayChange, XrayChangeKind, XrayChangeSet, XrayTransaction};
use crate::input::XrayRevision;
use crate::mount::{XrayMount, XrayMountId};
use crate::path::normalize;
use crate::search::XrayLookupScope;
use crate::source::{XrayAssetSource, XraySourceKind};
use crate::vfs::XrayVfs;

impl XrayVfs {
  /// Writes a transaction to disk, every file or none, and returns the next snapshot with what changed.
  ///
  /// # Errors
  ///
  /// Returns an error, with nothing on disk changed, when an expectation of the transaction no longer holds,
  /// [`HostRelativePath`] refuses a written path, no writable mount can take a path, a delete names a path without a
  /// loose winner, or a file cannot be staged or swapped.
  pub fn commit(&self, transaction: &XrayTransaction) -> XrfResult<(Self, XrayChangeSet)> {
    transaction.check_expected(self)?;
    self.check_written_names(transaction)?;

    let mut swap: XrayDiskSwap = XrayDiskSwap::default();
    let mut changes: Vec<XrayChange> = Vec::with_capacity(transaction.get_writes().len());

    // todo: Keep what each write replaces (the bytes the winner held, or that none did), so an undo can commit it back.
    for write in transaction.get_writes() {
      let (placed, target): (Vec<XrayChange>, PathBuf) = match &write.target {
        XrayTransactionTarget::Path(path) => {
          let (change, target) = self.place_write(transaction, path.as_str(), write.content.is_some())?;

          (vec![change], target)
        }
        XrayTransactionTarget::File(file) => self.place_file_write(transaction.get_scopes(), file)?,
      };

      swap.stage(target, write.content.as_ref())?;
      changes.extend(placed);
    }

    swap.swap()?;

    self.apply(changes)
  }

  /// Returns the snapshot after `changes` that are already on disk, writing nothing. Without changes the revision
  /// stays.
  ///
  /// # Errors
  ///
  /// Returns an error, keeping everything this snapshot retains, when a change names an unknown mount, a path outside
  /// the mount's base, or an archive.
  pub fn apply(&self, changes: Vec<XrayChange>) -> XrfResult<(Self, XrayChangeSet)> {
    // todo: Let a change carry bytes, so an edit to an open buffer applies in memory with nothing on disk written.
    if changes.is_empty() {
      return Ok((self.fork(), XrayChangeSet::new(self.get_revision(), changes)));
    }

    // The lineage issues the revision, so two changes branched from this snapshot never share one.
    let revision: XrayRevision = self.get_cache().issue_revision(self.get_revision());
    let mut next: Self = self.fork();
    let mut changed: Vec<(&XrayMount, &str)> = Vec::with_capacity(changes.len());
    let mut structural: BTreeMap<XrayMountId, (Vec<&str>, Vec<&str>)> = BTreeMap::new();

    for change in &changes {
      let (mount, source_path): (&XrayMount, &str) = self.locate_change(change)?;
      let path: &str = change.get_path().as_str();

      next.get_revisions_mut().set_file(mount.get_id(), path, revision);
      changed.push((mount, source_path));

      if change.is_structural() {
        next
          .get_revisions_mut()
          .set_directories_above(mount.get_id(), path, revision);

        let (created, deleted) = structural.entry(mount.get_id()).or_default();

        match change.get_kind() {
          XrayChangeKind::Created => created.push(source_path),
          XrayChangeKind::Deleted => deleted.push(source_path),
          XrayChangeKind::Modified => {}
        }
      }
    }

    for (id, (created, deleted)) in structural {
      let source: Box<dyn XrayAssetSource> = self.get_mount(id)?.get_source().with_changes(&created, &deleted)?;

      next.replace_source(id, source);
    }

    // Dropped last, because the lineage shares one cache and this snapshot's readers lose the values too.
    for (mount, source_path) in changed {
      next.forget_retained(mount, source_path);
    }

    next.set_revision(revision);

    Ok((next, XrayChangeSet::new(revision, changes)))
  }

  /// Returns the loose mount a change names and the changed path in its source.
  fn locate_change<'a>(&'a self, change: &'a XrayChange) -> XrfResult<(&'a XrayMount, &'a str)> {
    let mount: &XrayMount = self.get_mount(change.get_mount())?;
    let path: &str = change.get_path().as_str();

    if mount.get_kind() == XraySourceKind::Archive {
      // todo: Open a changed volume set again and move every entry it holds, for a check that sees one change.
      return Err(XrfError::unsupported(format!(
        "cannot apply a change to '{path}': archive '{}' cannot take one in place",
        mount.get_label()
      )));
    }

    let source_path: &str = mount.to_source_path(path).ok_or_else(|| {
      XrfError::invalid(format!(
        "cannot apply a change to '{path}': it falls outside the base of mount '{}'",
        mount.get_label()
      ))
    })?;

    Ok((mount, source_path))
  }

  /// Refuses a write to a name Windows would redirect, such as a device's. Existing files with such names can still be
  /// read and deleted.
  fn check_written_names(&self, transaction: &XrayTransaction) -> XrfResult<()> {
    for write in transaction.get_writes().iter().filter(|write| write.content.is_some()) {
      match &write.target {
        XrayTransactionTarget::Path(path) => {
          HostRelativePath::new(path.as_str(), "Written path")?;
        }
        // Only the path below the mount's root is checked; the root itself is the user's choice.
        XrayTransactionTarget::File(file) => {
          for (_, source_path) in self.list_writable_holding(transaction.get_scopes(), file) {
            HostRelativePath::new(&source_path, "Written path")?;
          }
        }
      }
    }

    Ok(())
  }

  /// Chooses the mount and file for a write or delete of a logical path. A new file is never placed behind the winning
  /// copy, where no lookup would see it.
  fn place_write(&self, transaction: &XrayTransaction, path: &str, is_write: bool) -> XrfResult<(XrayChange, PathBuf)> {
    let scopes: &[XrayLookupScope] = transaction.get_scopes();
    let winner: Option<&XrayMount> = scopes
      .iter()
      .find_map(|scope| self.get_winner_in_scope(scope, path))
      .map(|(mount, _)| mount);

    let mount: &XrayMount = match (winner, is_write) {
      (Some(mount), _) if mount.is_writable() => mount,
      (_, false) => {
        return Err(XrfError::invalid(format!(
          "cannot delete '{path}': no writable loose mount the search reaches answers for it"
        )));
      }
      (Some(winner), true) if transaction.is_in_place() => {
        return Err(XrfError::invalid(format!(
          "cannot write '{path}' in place: the copy answering for it is in '{}', which takes no writes",
          winner.get_label()
        )));
      }
      (None, true) if transaction.is_in_place() => {
        return Err(XrfError::not_found(format!(
          "cannot write '{path}' in place: nothing the search reaches answers for it"
        )));
      }
      (winner, true) => self.find_writable_for(scopes, path, winner)?,
    };

    let source_path: &str = mount
      .to_source_path(path)
      .expect("a mount answering for a path, or chosen for it, holds it under its base");
    let target: PathBuf = mount.get_source().get_writable_path(source_path).ok_or_else(|| {
      XrfError::invalid(format!(
        "cannot write '{path}': mount '{}' keeps no file on disk for it",
        mount.get_label()
      ))
    })?;
    let change: XrayChange = match (is_write, mount.get_source().contains(source_path)) {
      (false, _) => XrayChange::deleted(mount.get_id(), path)?,
      (true, true) => XrayChange::modified(mount.get_id(), path)?,
      (true, false) => XrayChange::created(mount.get_id(), path)?,
    };

    // The snapshot holds no file there, so one on disk appeared after it was taken. Replacing it would lose bytes
    // nobody has read, so the change is refused as stale.
    // todo: Swap a created file into place exclusively, linking rather than renaming, so one that appears between this
    //  check and the swap is refused too.
    if change.get_kind() == XrayChangeKind::Created && target.exists() {
      return Err(XrfError::invalid(format!(
        "refusing a stale change: '{}' appeared on disk after this snapshot was taken, and writing '{path}' would \
         replace it unread",
        format_path(&target)
      )));
    }

    Ok((change, target))
  }

  /// Places a write of a host file, as a change in every writable loose mount the scopes reach whose root holds it,
  /// since each indexes its own copy.
  fn place_file_write(&self, scopes: &[XrayLookupScope], file: &Path) -> XrfResult<(Vec<XrayChange>, PathBuf)> {
    let changes: Vec<XrayChange> = self
      .list_writable_holding(scopes, file)
      .into_iter()
      .map(|(mount, source_path)| {
        let path: Cow<'_, str> = mount.to_logical_path(&source_path)?;

        if mount.get_source().contains(&source_path) {
          XrayChange::modified(mount.get_id(), &path)
        } else {
          XrayChange::created(mount.get_id(), &path)
        }
      })
      .collect::<XrfResult<Vec<XrayChange>>>()?;

    if changes.is_empty() {
      return Err(XrfError::invalid(format!(
        "cannot write '{}': no writable loose mount the search reaches holds it",
        format_path(file)
      )));
    }

    Ok((changes, file.to_path_buf()))
  }

  /// Lists every writable loose mount the scopes reach whose root holds `file`, once each in search order, with the
  /// path of the file in its source.
  pub(crate) fn list_writable_holding<'a>(
    &'a self,
    scopes: &'a [XrayLookupScope],
    file: &Path,
  ) -> Vec<(&'a XrayMount, String)> {
    let mut seen: HashSet<XrayMountId> = HashSet::new();

    scopes
      .iter()
      .flat_map(|scope| self.mounts_in(scope))
      .filter(|mount| mount.is_writable() && seen.insert(mount.get_id()))
      .filter_map(|mount| {
        let relative: &Path = file.strip_prefix(mount.get_source().get_root_path()).ok()?;
        let source_path: String = normalize(&relative.to_string_lossy()).ok()?.into_owned();

        Some((mount, source_path))
      })
      .collect()
  }

  /// Finds the first writable mount in search order that can hold `path`: its base covers the path, it does not ignore
  /// it, and it comes ahead of `winner`, the read-only mount that holds the path now.
  fn find_writable_for<'a>(
    &'a self,
    scopes: &[XrayLookupScope],
    path: &str,
    winner: Option<&XrayMount>,
  ) -> XrfResult<&'a XrayMount> {
    let mut is_behind: bool = false;
    // First writable mount that ignores the path, for the error; a file written there would never be found.
    let mut excluding: Option<(&XrayMount, &str)> = None;

    for mount in scopes
      .iter()
      .filter(|scope| {
        scope
          .get_prefix()
          .is_none_or(|prefix| crate::path::is_component_prefix(path, prefix))
      })
      .flat_map(|scope| self.mounts_in(scope))
    {
      is_behind |= winner.is_some_and(|winner| winner.get_id() == mount.get_id());

      let Some(source_path) = mount.to_source_path(path).filter(|_| mount.is_writable()) else {
        continue;
      };

      if let Some(prefix) = mount.get_source().find_ignored_prefix(source_path) {
        excluding = excluding.or(Some((mount, prefix)));

        continue;
      }

      return match winner.filter(|_| is_behind) {
        None => Ok(mount),
        Some(winner) => Err(XrfError::invalid(format!(
          "cannot write '{path}': the copy in '{}' answers for it ahead of every writable loose mount the search \
           reaches, so a file created in '{}' would stay unseen",
          winner.get_label(),
          mount.get_label()
        ))),
      };
    }

    Err(match excluding {
      Some((mount, prefix)) => XrfError::invalid(format!(
        "cannot write '{path}': mount '{}' leaves out '{prefix}', so a file created there would stay unseen",
        mount.get_label()
      )),
      None => XrfError::invalid(format!(
        "cannot write '{path}': no writable loose mount the search reaches can hold it"
      )),
    })
  }

  pub(super) fn get_mount(&self, id: XrayMountId) -> XrfResult<&XrayMount> {
    self
      .get_mounts()
      .get(id.0)
      .ok_or_else(|| XrfError::invalid(format!("no mount {id:?} in this snapshot")))
  }
}
