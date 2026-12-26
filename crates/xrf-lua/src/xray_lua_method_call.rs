use crate::xray_lua_chained_call::XrayLuaChainedCall;
use crate::xray_lua_value::XrayLuaValue;

/// Lua method call with its receiver, arguments, chained calls and source line.
#[derive(Clone, Debug, PartialEq)]
pub struct XrayLuaMethodCall {
  arguments: Vec<XrayLuaValue>,
  /// Calls chained onto this one's result, in source order.
  chained: Vec<XrayLuaChainedCall>,
  /// Named function this call is written in.
  function: Option<String>,
  line_number: usize,
  method: String,
  receiver: String,
}

impl XrayLuaMethodCall {
  pub(crate) fn from_parts(
    line_number: usize,
    receiver: String,
    method: String,
    arguments: Vec<XrayLuaValue>,
    chained: Vec<XrayLuaChainedCall>,
    function: Option<String>,
  ) -> Self {
    Self {
      arguments,
      chained,
      function,
      line_number,
      method,
      receiver,
    }
  }

  pub fn line_number(&self) -> usize {
    self.line_number
  }

  pub fn method(&self) -> &str {
    &self.method
  }

  pub fn receiver(&self) -> &str {
    &self.receiver
  }

  pub fn arguments(&self) -> &[XrayLuaValue] {
    &self.arguments
  }

  pub fn chained(&self) -> &[XrayLuaChainedCall] {
    &self.chained
  }

  /// Returns the named function this call is written in, or `None` at the top level or in an anonymous function.
  pub fn function(&self) -> Option<&str> {
    self.function.as_deref()
  }

  /// Returns the first chained call named `method`.
  pub fn chained_call(&self, method: &str) -> Option<&XrayLuaChainedCall> {
    self.chained.iter().find(|call| call.method() == method)
  }

  /// Returns the arguments when all of them are literal strings.
  pub fn literal_string_arguments(&self) -> Option<Vec<String>> {
    self
      .arguments
      .iter()
      .map(|argument| argument.as_string().map(str::to_owned))
      .collect()
  }
}
