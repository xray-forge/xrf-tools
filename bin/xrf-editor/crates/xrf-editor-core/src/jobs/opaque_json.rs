/// TypeScript type of an undescribed JSON value: `unknown`.
///
/// `serde_json::Value` cannot be exported directly, because Specta inlines it and a self-referential inline type has no
/// finite TypeScript form.
#[cfg(feature = "typescript-bindings")]
pub(super) struct OpaqueJson;

#[cfg(feature = "typescript-bindings")]
impl specta::Type for OpaqueJson {
  fn definition(_: &mut specta::Types) -> specta::datatype::DataType {
    specta::datatype::DataType::Reference(specta_typescript::define("unknown"))
  }
}
