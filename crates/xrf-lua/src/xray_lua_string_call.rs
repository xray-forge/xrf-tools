/// Call passing literal strings, with the name of the function it calls.
///
/// `db.actor:give_info_portion("name")` names `give_info_portion`, `xr_effects.give_info(...)` names `give_info`, and
/// `hasInfoPortion("name")` names `hasInfoPortion`. A call through anything else, such as `handlers[key]("name")`,
/// names no function.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XrayLuaStringCall {
  function: Option<String>,
  arguments: Vec<String>,
}

impl XrayLuaStringCall {
  pub(crate) fn from_parts(function: Option<String>, arguments: Vec<String>) -> Self {
    Self { function, arguments }
  }

  /// Returns the name of the called function: a method, the last name of a dotted path, or a bare name.
  pub fn get_function(&self) -> Option<&str> {
    self.function.as_deref()
  }

  /// Returns the literal strings passed, in argument order, without the other arguments.
  pub fn get_arguments(&self) -> &[String] {
    &self.arguments
  }
}
