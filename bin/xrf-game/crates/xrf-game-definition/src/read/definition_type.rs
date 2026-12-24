use crate::read::definition_part::DefinitionPart;
use crate::schema::definition_kind::DefinitionKind;

/// The struct a kind's definitions read into. `#[derive(Definition)]` with `#[definition(kind = ..)]` writes it.
pub trait DefinitionType: DefinitionPart {
  type Kind: DefinitionKind;
}
