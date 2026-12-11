use std::fmt::{Display, Formatter, Result as FmtResult};

use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

/// One file two gamedata trees hold with other bytes, with its size in each.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataDifference {
  pub path: XrayLogicalPath,
  pub size: u64,
  pub reference_size: u64,
}

impl Display for GamedataDifference {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    write!(
      formatter,
      "{}: {} bytes, the reference {}",
      self.path, self.size, self.reference_size
    )
  }
}
