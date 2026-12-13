use crate::access::setting_value::SettingValue;

/// One of the settings under a node and what it holds: its keys from that node down, each a group's serialized name as
/// its description names it, and its value, none while an optional one is unset.
#[derive(Clone, Debug, PartialEq)]
pub struct SettingEntry {
  pub keys: Vec<&'static str>,
  pub value: Option<SettingValue>,
}
