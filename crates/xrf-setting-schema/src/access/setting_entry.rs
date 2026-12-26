use crate::access::setting_value::SettingValue;

/// Setting listed under a node: the serialized names leading to it from that node, and its value, `None` while unset.
#[derive(Clone, Debug, PartialEq)]
pub struct SettingEntry {
  pub keys: Vec<&'static str>,
  pub value: Option<SettingValue>,
}
