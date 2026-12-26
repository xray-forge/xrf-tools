use crate::manifest::ExternExport;
use crate::parse::ParsedExtern;
use crate::project::descriptor::extern_contract_descriptor::ExternContractDescriptor;
use crate::project::descriptor::extern_parameter_descriptor::ExternParameterDescriptor;
use crate::project::descriptor::extern_return_descriptor::ExternReturnDescriptor;
use crate::project::descriptor::extern_source_descriptor::ExternSourceDescriptor;

/// Extern declaration as the editor shows it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternDescriptor {
  pub name: String,
  pub description: Option<String>,
  pub source: ExternSourceDescriptor,
  #[serde(flatten)]
  pub contract: ExternContractDescriptor,
}

/// Converts a parsed declaration: a callable takes its description and return description from the JSDoc, a value its
/// description alone.
impl From<ParsedExtern> for ExternDescriptor {
  fn from(parsed: ParsedExtern) -> Self {
    let source: ExternSourceDescriptor = ExternSourceDescriptor::from(parsed.location);

    match parsed.export {
      ExternExport::Callable(callable) => {
        let (description, return_description) = callable
          .doc
          .map(|documentation| (documentation.description, documentation.returns))
          .unwrap_or_default();

        Self {
          name: parsed.name,
          description,
          source,
          contract: ExternContractDescriptor::Callable {
            parameters: callable
              .params
              .into_iter()
              .map(ExternParameterDescriptor::from)
              .collect(),
            returns: ExternReturnDescriptor {
              typing: callable.returns,
              description: return_description,
            },
          },
        }
      }
      ExternExport::Value(value) => Self {
        name: parsed.name,
        description: value.doc.and_then(|documentation| documentation.description),
        source,
        contract: ExternContractDescriptor::Value {
          typing: value.type_name,
        },
      },
    }
  }
}
