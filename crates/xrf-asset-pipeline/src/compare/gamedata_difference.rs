use std::fmt::{Display, Formatter, Result as FmtResult};

use serde::Serialize;
use xrf_vfs::XrayLogicalPath;

/// File that differs between two gamedata trees, with its size in each.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataDifference {
  pub path: XrayLogicalPath,
  pub size: u64,
  pub reference_size: u64,
  /// Description of the difference, when more than the bytes was compared.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub reason: Option<String>,
}

impl Display for GamedataDifference {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    write!(
      formatter,
      "{}: {} bytes, the reference {}",
      self.path, self.size, self.reference_size
    )?;

    match &self.reason {
      Some(reason) => write!(formatter, "; {reason}"),
      None => Ok(()),
    }
  }
}
