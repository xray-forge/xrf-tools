use crate::xray_lua_value::XrayLuaValue;

/// Call chained onto another's result, such as `:blend(...)` in `shader:begin(...):blend(...)`.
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

  /// Returns the argument at a zero-based position.
  pub fn argument(&self, at: usize) -> Option<&XrayLuaValue> {
    self.arguments.get(at)
  }
}
