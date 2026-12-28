use xrf_error::{XrfError, XrfResult};

/// Property type on disk, `xrProperties` (`xrEngine/Properties.h`).
///
/// A property is its type as `u32`, a null-terminated name, and a value whose layout depends on the type alone, so
/// properties can be read without knowing the blender's class.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum ShaderBlenderPropertyKind {
  Marker = 0,
  Matrix = 1,
  Constant = 2,
  Texture = 3,
  Integer = 4,
  Float = 5,
  Bool = 6,
  Token = 7,
  ClassId = 8,
  Object = 9,
  /// `xrPID_STRING`, named to avoid confusion with Rust's `String`.
  Text = 10,
}

impl ShaderBlenderPropertyKind {
  /// Size in bytes of a `string64` field, the value of every type that holds a name.
  ///
  /// The `xrPID_*` comments say only the name is written, but `xrPWRITE_PROP` writes `sizeof(data)` for every type
  /// (`xrEngine/Properties.h`), and its fields, such as `IBlender::oT_Name`, are `string64`
  /// (`Layers/xrRender/Blender.h`).
  pub const TEXT_SIZE: usize = 64;

  /// Size in bytes of one `xrP_TOKEN::Item`: its ID and a `string64` label (`xrEngine/Properties.h`).
  pub const TOKEN_ITEM_SIZE: usize = size_of::<u32>() + Self::TEXT_SIZE;

  /// Returns the type of a raw discriminant.
  ///
  /// `xrPID_MARKER_TEMPLATE` (11) is refused: the engine and the SDK declare it but never use it, so its size is
  /// unknown, and a wrong guess would misread every property after it.
  ///
  /// # Errors
  ///
  /// Returns an error naming the discriminant when it is not one of the eleven known types.
  pub fn of(raw: u32) -> XrfResult<Self> {
    match raw {
      0 => Ok(Self::Marker),
      1 => Ok(Self::Matrix),
      2 => Ok(Self::Constant),
      3 => Ok(Self::Texture),
      4 => Ok(Self::Integer),
      5 => Ok(Self::Float),
      6 => Ok(Self::Bool),
      7 => Ok(Self::Token),
      8 => Ok(Self::ClassId),
      9 => Ok(Self::Object),
      10 => Ok(Self::Text),
      _ => Err(XrfError::unsupported(format!(
        "Shader blender property type {raw} is not supported"
      ))),
    }
  }

  pub const fn raw(self) -> u32 {
    self as u32
  }
}

#[cfg(test)]
mod tests {
  use crate::library::ShaderBlenderPropertyKind;

  #[test]
  fn refuses_a_property_type_the_engine_never_writes() {
    // `xrPID_MARKER_TEMPLATE` and above: declared or unknown types that nothing writes, so their size is unknown.
    assert_eq!(
      ShaderBlenderPropertyKind::of(11).unwrap_err().to_string(),
      "Unsupported error: Shader blender property type 11 is not supported"
    );
    assert!(ShaderBlenderPropertyKind::of(64).is_err());
  }

  #[test]
  fn round_trips_every_discriminant_it_accepts() {
    for raw in 0..=10 {
      assert_eq!(ShaderBlenderPropertyKind::of(raw).expect("type is known").raw(), raw);
    }
  }
}
