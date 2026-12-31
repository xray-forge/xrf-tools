use std::path::PathBuf;

use xrf_dds::ImageFormat;
use xrf_fs::HostLinkPolicy;
use xrf_image::RgbaImage;
use xrf_job::JobHandle;
use xrf_ltx::Ltx;

use crate::report::SpriteListener;

pub struct EquipmentSpriteUnpackOptions {
  /// Receiver of progress; the run cannot be cancelled.
  pub job: JobHandle,
  /// Receiver of the run's notices as they occur, if any.
  pub listener: Option<SpriteListener>,
  pub ltx: Ltx,
  pub source: RgbaImage,
  pub output_path: PathBuf,
  pub dds_compression_format: ImageFormat,
  /// Handling of a link already below `output_path`.
  pub link_policy: HostLinkPolicy,
  /// Whether existing icons under `output_path` are replaced; otherwise one stops the run before it writes any.
  pub is_forced: bool,
}
