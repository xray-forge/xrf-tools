use serde::Serialize;
use xrf_archive::ArchiveReadPolicy;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtensionOf;

use crate::describe::chunks::ArchiveChunksDescription;
use crate::describe::description::{ArchiveDescribeError, ArchiveDescribeScope, ArchiveFormatDescription};
use crate::describe::source::{ArchiveDescribeSource, ArchiveDescribedFormat, ArchiveEntryReader};

/// Description of one entry, with the scope its references were looked up in.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveFileDescription {
  pub scope: ArchiveDescribeScope,
  pub format: ArchiveFormatDescription,
}

impl ArchiveFileDescription {
  /// Describes one entry of the browsed subject, reading no more of it into memory than `policy` allows.
  ///
  /// An entry without a describer, or one too large to read whole, gives a refusal in the description rather than an
  /// error.
  ///
  /// # Errors
  ///
  /// Returns an error when the subject has no such file, or its describer cannot read it.
  pub fn of(source: &ArchiveDescribeSource<'_>, name: &str, policy: &ArchiveReadPolicy) -> XrfResult<Self> {
    let size: u64 = source
      .get_size_of(name)
      .ok_or_else(|| XrfError::not_found(format!("File '{name}' is not held by the open subject")))?;

    let format: ArchiveFormatDescription = match ArchiveDescribedFormat::of(name) {
      None => Self::describe_container(source, name, size, policy)?,
      // The size limit covers describers that hold the whole entry. One that seeks reads only chunk headers, so it has
      // no limit, although an entry of a volume is still held whole. `reads_by_seeking` names those formats.
      Some(format) if !format.reads_by_seeking() && !policy.allows_describe_read(size) => {
        ArchiveFormatDescription::refuse(ArchiveDescribeError::TooLarge {
          size,
          maximum: policy.maximum_describe_size,
        })
      }
      // An entry that turns out to be another format falls back to the chunk tree, as an entry without a describer
      // does.
      Some(format) => match format.describe(source, name, policy)? {
        Some(description) => description,
        None => Self::describe_container(source, name, size, policy)?,
      },
    };

    Ok(Self {
      scope: source.get_scope(),
      format,
    })
  }

  /// Describes an entry without a describer by its chunk tree, or refuses it when it is no container.
  ///
  /// The size is checked before the entry is opened, because a volume returns an entry whole.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read.
  fn describe_container(
    source: &ArchiveDescribeSource<'_>,
    name: &str,
    size: u64,
    policy: &ArchiveReadPolicy,
  ) -> XrfResult<ArchiveFormatDescription> {
    if !policy.allows_chunk_tree_read(size) {
      return Ok(Self::refuse_chunk_tree(size, policy));
    }

    Ok(Self::describe_container_of(&mut source.open_entry(name)?, name, policy))
  }

  /// Describes the chunk tree of an entry that a describer opened and found to be another format, without reading it
  /// again.
  pub(crate) fn describe_container_of(
    entry: &mut ArchiveEntryReader,
    name: &str,
    policy: &ArchiveReadPolicy,
  ) -> ArchiveFormatDescription {
    let size: u64 = entry.size();

    if !policy.allows_chunk_tree_read(size) {
      return Self::refuse_chunk_tree(size, policy);
    }

    match ArchiveChunksDescription::of_entry(entry) {
      Some(description) => description.into(),
      None => ArchiveFormatDescription::refuse(ArchiveDescribeError::NoDescriber {
        extension: XrayExtensionOf::of(name).as_str().unwrap_or_default().to_owned(),
      }),
    }
  }

  /// Refuses an entry larger than the chunk tree limit.
  fn refuse_chunk_tree(size: u64, policy: &ArchiveReadPolicy) -> ArchiveFormatDescription {
    ArchiveFormatDescription::refuse(ArchiveDescribeError::TooLarge {
      size,
      maximum: policy.maximum_chunk_tree_size,
    })
  }
}
