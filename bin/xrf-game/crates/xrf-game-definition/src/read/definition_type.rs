use crate::read::definition_part::DefinitionPart;
use crate::schema::definition_kind::DefinitionKind;

/// Struct that a kind's definitions read into, implemented by `#[derive(Definition)]` with `#[definition(kind = ..)]`.
pub trait DefinitionType: DefinitionPart {
  type Kind: DefinitionKind;
}
