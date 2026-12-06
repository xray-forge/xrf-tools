use crate::xray_lua_value::XrayLuaValue;

/// One call chained onto another's result: the `:blend(...)` of `shader:begin(...):blend(...)`.
#[derive(Clone, Debug, PartialEq)]
pub struct XrayLuaChainedCall {
  arguments: Vec<XrayLuaValue>,
  method: String,
}

impl XrayLuaChainedCall {
  pub(crate) fn from_parts(method: String, arguments: Vec<XrayLuaValue>) -> Self {
    Self { arguments, method }
  }

  pub fn method(&self) -> &str {
    &self.method
  }

  pub fn arguments(&self) -> &[XrayLuaValue] {
    &self.arguments
  }

  /// One argument by position, for a caller reading a call whose shape it knows.
  pub fn argument(&self, at: usize) -> Option<&XrayLuaValue> {
    self.arguments.get(at)
  }
}
