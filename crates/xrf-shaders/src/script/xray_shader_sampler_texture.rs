use xrf_lua::{XrayLuaBinding, XrayLuaValue};

/// Texture a script binds to a sampler, as far as it is known without running the script.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum XrayShaderSamplerTexture {
  /// Literal name, or a local set to one: a file such as `water\water_normal`, or an engine target such as
  /// `$user$sky0`.
  Named(String),
  /// Parameter of the function, by name and position, such as `t_base` for the surface's own texture.
  ///
  /// `_lua_Compile` passes the compiler, the first two textures and the detail texture.
  Parameter { name: String, index: usize },
  /// Name that no local or parameter defines, such as `t_rt`, so its value comes from the renderer's Lua state.
  Global(String),
  /// Anything else: an expression, a local set to one, or no texture.
  Unresolved,
}

impl XrayShaderSamplerTexture {
  /// Prefix of a target the engine binds itself, without a file.
  pub const ENGINE_TARGET_PREFIX: &'static str = "$";

  /// Reads the texture from a call's argument, `None` for a missing one.
  pub fn of(value: Option<&XrayLuaValue>) -> Self {
    match value {
      Some(
        XrayLuaValue::String(value)
        | XrayLuaValue::Local {
          binding: XrayLuaBinding::String(value),
          ..
        },
      ) => Self::Named(value.clone()),
      Some(XrayLuaValue::Local {
        binding: XrayLuaBinding::Parameter { index },
        name,
      }) => Self::Parameter {
        name: name.clone(),
        index: *index,
      },
      Some(XrayLuaValue::Name(name)) => Self::Global(name.clone()),
      _ => Self::Unresolved,
    }
  }

  /// Returns the texture's file name, or `None` for an engine target or a name not known.
  pub fn file(&self) -> Option<&str> {
    match self {
      Self::Named(name) if !name.starts_with(Self::ENGINE_TARGET_PREFIX) => Some(name),
      _ => None,
    }
  }
}
