use serde::Serialize;
use xrf_game_definition::Definition;

use crate::slot::equip_type_kind::EquipTypeKind;

/// Equip type: a name that items have and slots take, such as `rifle`. An item fits every slot that takes one of its
/// types.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq, Serialize)]
#[definition(kind = EquipTypeKind)]
pub struct EquipTypeDefinition {}
