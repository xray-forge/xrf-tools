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

/// Writes and deletes committed all at once or not at all through [`XrayVfs::commit`].
#[derive(Clone, Debug)]
pub struct XrayTransaction {
  // todo: Tag a transaction with the owner that issued it (the application's session scope), so undoing it is that
  //  owner's alone.
  key: XraySearchKey,
  writes: Vec<XrayTransactionWrite>,
  expected: Option<XrayInputRecord>,
  unchanged: Vec<XrayUnchangedFile>,
  is_in_place: bool,
}

impl XrayTransaction {
  /// Creates an empty transaction whose paths are addressed through the search paths of `search`.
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

  /// Writes `bytes` to the host path `file`, in every writable loose mount of the search whose root holds it, whichever
  /// copy wins its logical path. The commit is refused when no such mount holds it ([`XraySearch::holds_file`]).
  pub fn with_file_write(self, file: impl Into<PathBuf>, bytes: impl Into<Vec<u8>>) -> Self {
    self.with(
      XrayTransactionTarget::File(file.into()),
      Some(XrayWriteContent::Bytes(bytes.into())),
    )
  }

  /// Writes a file already streamed into `staged`, for content too large to hold in memory. It must be staged under a
  /// [`StagedFile::name_sibling`] name beside the target. The first commit spends it, publishing it on success and
  /// removing it on failure.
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

  /// Refuses the commit when the answer to any input in `record` has changed since it was read.
  pub fn with_expected(mut self, record: &XrayInputRecord) -> Self {
    self.expected = Some(record.clone());

    self
  }

  /// Refuses the commit unless the file at `file` still has the given `stamp`, compared to the millisecond, or is still
  /// absent for `None`. Use it for host files read outside any [`XrayInputRecord`].
  pub fn with_unchanged_file(mut self, file: impl Into<PathBuf>, stamp: Option<XrayFileStamp>) -> Self {
    self.unchanged.push(XrayUnchangedFile {
      file: file.into(),
      stamp: stamp.map(XrayFileStamp::to_milliseconds),
    });

    self
  }

  /// Refuses the commit unless a writable loose copy wins every logical path it writes, so none of them creates a file.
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

  /// Checks that the expected inputs have the same answers in `vfs` and the unchanged files the same stamps.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for the first difference, or an error when a file cannot be inspected.
  pub(crate) fn check_expected(&self, vfs: &XrayVfs) -> XrfResult<()> {
    for unchanged in &self.unchanged {
      let stamp: Option<XrayFileStamp> = XrayFileStamp::read(&unchanged.file)?.map(XrayFileStamp::to_milliseconds);

      if stamp != unchanged.stamp {
        return Err(XrfError::invalid(format!(
          "refusing a stale change: '{}' changed on disk since it was read",
          format_path(&unchanged.file)
        )));
      }
    }

    let Some(expected) = &self.expected else {
      return Ok(());
    };

    // Names the smallest by text, since the record has no order and the message should be the same every time.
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
