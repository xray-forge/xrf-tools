use std::fmt::{self, Display, Formatter};

use serde::{Deserialize, Serialize};
use xrf_setting_schema::{SettingRefusal, SettingScalar, SettingValue};

/// A GPU identified by its PCI vendor and device IDs. D3D12 and Vulkan report the same IDs; two identical cards share
/// one identity.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderGpu {
  pub vendor: u32,
  pub device: u32,
}

impl RenderGpu {
  /// The name of the list a host supplies a GPU setting's values under: the machine's adapters.
  pub const LIST: &'static str = "gpus";

  /// The identity of the GPU an adapter runs on.
  pub fn of(info: &wgpu::AdapterInfo) -> Self {
    Self {
      vendor: info.vendor,
      device: info.device,
    }
  }
}

/// A GPU's vendor and device IDs in hexadecimal, as PCI lists them (`10de:2684`): how a log and a setting name it.
impl Display for RenderGpu {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{:04x}:{:04x}", self.vendor, self.device)
  }
}

/// A GPU as a setting's word, as it displays.
impl SettingScalar for RenderGpu {
  fn to_setting_value(&self) -> Option<SettingValue> {
    Some(SettingValue::Choice(self.to_string()))
  }

  fn from_setting_value(value: Option<SettingValue>) -> Result<Self, SettingRefusal> {
    let word: String = String::from_setting_value(value)?;
    let read = |id: &str| u32::from_str_radix(id, 16).ok();

    word
      .split_once(':')
      .and_then(|(vendor, device)| {
        Some(Self {
          vendor: read(vendor)?,
          device: read(device)?,
        })
      })
      .ok_or(SettingRefusal::Choice { value: word })
  }
}
