use crate::xray_lua_value::XrayLuaValue;

/// What a bare name means where a script uses it, by Lua's own scoping: the innermost local or parameter of that name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrayLuaBinding {
  /// A local bound to a literal string, `local tex_base = "water\\water_water"`.
  String(String),
  /// A parameter of an enclosing function, whose value the function's caller supplies: the argument at `index`, the
  /// implicit `self` of a method being the first.
  Parameter { index: usize },
  /// A local bound to anything else.
  Other,
}

impl From<&XrayLuaValue> for XrayLuaBinding {
  /// What a local assigned this value holds: the string it is, or binds, and nothing known otherwise.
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
