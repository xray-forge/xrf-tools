use std::path::PathBuf;

use xrf_dds::ImageFormat;
use xrf_fs::HostLinkPolicy;
use xrf_job::JobHandle;

use crate::report::SpriteListener;

/// Options of a texture description run, packing or unpacking.
pub struct DescriptionSpriteOptions {
  /// Receiver of progress; the run cannot be cancelled.
  pub job: JobHandle,
  /// Receiver of the run's notices, if any.
  pub listener: Option<SpriteListener>,
  pub description: PathBuf,
  pub base: PathBuf,
  pub output_path: PathBuf,
  pub dds_compression_format: ImageFormat,
  /// Names of the described files to process; empty processes every one.
  pub files: Vec<String>,
  pub is_strict: bool,
  /// Handling of a link already below `output_path`.
  pub link_policy: HostLinkPolicy,
  /// Whether existing sheets or sprites under `output_path` are replaced; otherwise one stops the run before it writes
  /// any.
  pub is_forced: bool,
}
