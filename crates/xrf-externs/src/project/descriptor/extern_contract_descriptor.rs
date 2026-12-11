use super::{ExternParameterDescriptor, ExternReturnDescriptor};

/// The mutually exclusive contracts an extern can expose.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, serde::Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ExternContractDescriptor {
  Callable {
    parameters: Vec<ExternParameterDescriptor>,
    returns: ExternReturnDescriptor,
  },
  Value {
    typing: String,
  },
}
