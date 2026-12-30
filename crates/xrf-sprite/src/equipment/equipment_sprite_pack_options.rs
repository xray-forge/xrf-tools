use std::path::PathBuf;

use xrf_dds::ImageFormat;
use xrf_job::JobHandle;
use xrf_ltx::Ltx;

use crate::report::SpriteListener;

pub struct EquipmentSpritePackOptions {
  /// Receiver of progress and source of cancellation.
  pub job: JobHandle,
  /// Receiver of the run's notices as they occur, if any.
  pub listener: Option<SpriteListener>,
  pub ltx: Ltx,
  pub source: PathBuf,
  pub output_path: PathBuf,
  pub gamedata: Option<PathBuf>,
  pub dds_compression_format: ImageFormat,
  pub is_strict: bool,
}
