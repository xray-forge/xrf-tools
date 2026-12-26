use serde::Serialize;
use specta::datatype::DataType;
use specta::{Type, Types};

/// Constant exported to the frontend's bindings, registered by `#[xrf_ipc::constant]`.
pub struct IpcConstant {
  /// `module_path!()` of the declaration; its first segment names the owning crate.
  pub module_path: &'static str,
  pub name: &'static str,
  /// Doc comment, with its lines joined by `\n`.
  pub doc: &'static str,
  /// Serializes the value, or fails when it is not valid JSON.
  pub value: fn() -> serde_json::Result<serde_json::Value>,
  /// Returns the type's Specta definition and registers every named type it references, so a type only a constant uses
  /// is still declared.
  pub data_type: fn(&mut Types) -> DataType,
}

inventory::collect!(IpcConstant);

impl IpcConstant {
  /// Returns every constant registered in the binary, in no particular order.
  pub fn list() -> impl Iterator<Item = &'static Self> {
    inventory::iter::<Self>.into_iter()
  }

  /// Serializes a constant's value, failing when it is not valid JSON, such as a map with non-string keys.
  #[doc(hidden)]
  pub fn serialize_value<T: Serialize>(value: &T) -> serde_json::Result<serde_json::Value> {
    // Goes through text because `serde_json::to_value` widens an `f32` to `f64`, turning `0.1` into
    // `0.10000000149011612`.
    serde_json::from_str(&serde_json::to_string(value)?)
  }

  /// Returns the Specta definition of a constant's type and registers every named type it references into `types`.
  ///
  /// The type is inferred from the value, so the expansion does not have to name it.
  #[doc(hidden)]
  pub fn define_type<T: Type + ?Sized>(_value: &T, types: &mut Types) -> DataType {
    T::definition(types)
  }

  /// Returns `path` without its last segment, or `path` itself at a root.
  ///
  /// The expansion calls it from inside the hidden registration module to get the module declaring the constant.
  #[doc(hidden)]
  pub const fn enclosing_module(path: &'static str) -> &'static str {
    let bytes: &[u8] = path.as_bytes();
    let mut end: usize = bytes.len();

    while end >= 2 {
      if bytes[end - 2] == b':' && bytes[end - 1] == b':' {
        return path.split_at(end - 2).0;
      }

      end -= 1;
    }

    path
  }
}
