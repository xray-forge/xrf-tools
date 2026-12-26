use crate::xray_lua_value::XrayLuaValue;

/// Meaning of a bare name where a script uses it: the innermost local or parameter of that name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrayLuaBinding {
  /// A local bound to a literal string, `local tex_base = "water\\water_water"`.
  String(String),
  /// A parameter of an enclosing function, by argument index; a method's implicit `self` is index 0.
  Parameter { index: usize },
  /// A local bound to anything else.
  Other,
}

impl From<&XrayLuaValue> for XrayLuaBinding {
  /// Returns the binding of a local assigned this value: a string when the value is one or refers to one.
  fn from(value: &XrayLuaValue) -> Self {
    match value {
      XrayLuaValue::String(value)
      | XrayLuaValue::Local {
        binding: Self::String(value),
        ..
      } => Self::String(value.clone()),
      _ => Self::Other,
    }
  }
}
