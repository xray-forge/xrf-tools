use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::{StagedFile, format_path};

use crate::change::transaction::{XrayTransactionTarget, XrayTransactionWrite, XrayUnchangedFile, XrayWriteContent};
use crate::input::XrayInputRecord;
use crate::path::XrayLogicalPath;
use crate::search::{XrayLookupScope, XraySearch, XraySearchKey};
use crate::source::XrayFileStamp;
use crate::vfs::XrayVfs;

/// One gesture's writes and deletes, committed all at once or not at all through [`XrayVfs::commit`].
// todo: Tag a transaction with the owner that issued it (the application's session scope), so undoing it is that
//  owner's alone.
#[derive(Clone, Debug)]
pub struct XrayTransaction {
  key: XraySearchKey,
  writes: Vec<XrayTransactionWrite>,
  expected: Option<XrayInputRecord>,
  unchanged: Vec<XrayUnchangedFile>,
  is_in_place: bool,
}

impl XrayTransaction {
  /// An empty transaction addressing paths as `search` reads them.
  pub fn new(search: &XraySearch) -> Self {
    Self {
      key: XraySearchKey::of(search.get_search_paths()),
      writes: Vec::new(),
      expected: None,
      unchanged: Vec::new(),
      is_in_place: false,
    }
  }

  /// Writes `bytes` at a logical path, replacing an earlier write or delete of it in this transaction.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is not a valid X-Ray logical path.
  pub fn with_write(self, path: &str, bytes: impl Into<Vec<u8>>) -> XrfResult<Self> {
    Ok(self.with(
      XrayTransactionTarget::Path(XrayLogicalPath::new(path)?),
      Some(XrayWriteContent::Bytes(bytes.into())),
    ))
  }

  /// Writes `bytes` to the file at `file` on disk, in every writable loose mount of the search whose root holds it,
  /// whichever copy of its logical path the search answers with: for a writer that names files on disk. Refused at
  /// commit where no such mount holds it ([`XraySearch::holds_file`]).
  pub fn with_file_write(self, file: impl Into<PathBuf>, bytes: impl Into<Vec<u8>>) -> Self {
    self.with(
      XrayTransactionTarget::File(file.into()),
      Some(XrayWriteContent::Bytes(bytes.into())),
    )
  }

  /// Writes a file streamed into `staged`, for content too large to hold in memory. It must be staged under
  /// [`StagedFile::name_sibling`] beside the target; the first commit spends it, publishing it on success and removing
  /// it on failure.
  pub fn with_staged_file_write(self, staged: StagedFile) -> Self {
    let target: PathBuf = staged.get_target().to_path_buf();

    self.with(
      XrayTransactionTarget::File(target),
      Some(XrayWriteContent::Staged(Arc::new(Mutex::new(Some(staged))))),
    )
  }

  /// Deletes the loose file a logical path resolves to, replacing an earlier write of it in this transaction.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is not a valid X-Ray logical path.
  pub fn with_delete(self, path: &str) -> XrfResult<Self> {
    Ok(self.with(XrayTransactionTarget::Path(XrayLogicalPath::new(path)?), None))
  }

  /// Refuses the commit when any input `record` holds answers differently by then: what the author read moved under it.
  pub fn with_expected(mut self, record: &XrayInputRecord) -> Self {
    self.expected = Some(record.clone());

    self
  }

  /// Refuses the commit unless the file at `file` still looks as its author read it: `fingerprint` as
  /// [`XrayFileStamp::get_fingerprint`] gave it then, or `None` where nothing was there. For an author that names files
  /// on disk by the stamp it read them under, outside any [`XrayInputRecord`].
  pub fn with_unchanged_file(mut self, file: impl Into<PathBuf>, fingerprint: Option<u64>) -> Self {
    self.unchanged.push(XrayUnchangedFile {
      file: file.into(),
      fingerprint,
    });

    self
  }

  /// Refuses the commit unless a writable loose copy answers for every logical path it writes, so each lands in the
  /// file the search answers with rather than in a new one created ahead of an archived copy.
  pub fn with_write_in_place(mut self) -> Self {
    self.is_in_place = true;

    self
  }

  pub fn is_empty(&self) -> bool {
    self.writes.is_empty()
  }

  pub(crate) fn is_in_place(&self) -> bool {
    self.is_in_place
  }

  pub(crate) fn get_scopes(&self) -> &[XrayLookupScope] {
    self.key.get_scopes()
  }

  pub(crate) fn get_writes(&self) -> &[XrayTransactionWrite] {
    &self.writes
  }

  /// Fails when what the author read no longer answers as it did in `vfs`, or a file it read changed on disk.
  pub(crate) fn check_expected(&self, vfs: &XrayVfs) -> XrfResult<()> {
    for unchanged in &self.unchanged {
      let fingerprint: Option<u64> = XrayFileStamp::read(&unchanged.file)?.map(|stamp| stamp.get_fingerprint());

      if fingerprint != unchanged.fingerprint {
        return Err(XrfError::invalid(format!(
          "refusing a stale change: '{}' changed on disk since it was read",
          format_path(&unchanged.file)
        )));
      }
    }

    let Some(expected) = &self.expected else {
      return Ok(());
    };

    // Named by text order, since the record keeps no order of its own and a refusal should read the same every time.
    let moved: Vec<String> = expected.list_moved_in(vfs).iter().map(ToString::to_string).collect();

    match moved.iter().min() {
      None => Ok(()),
      Some(first) => Err(XrfError::invalid(format!(
        "refusing a stale change: {} input(s) changed since they were read, {first} first",
        moved.len()
      ))),
    }
  }

  fn with(mut self, target: XrayTransactionTarget, content: Option<XrayWriteContent>) -> Self {
    match self.writes.iter_mut().find(|write| write.target == target) {
      Some(write) => write.content = content,
      None => self.writes.push(XrayTransactionWrite { target, content }),
    }

    self
  }
}
