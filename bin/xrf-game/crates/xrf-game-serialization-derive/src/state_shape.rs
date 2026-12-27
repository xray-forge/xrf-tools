use crate::state_fields::StateFields;
use crate::state_variant::StateVariant;

/// Shape of a serialized type: a struct of named fields, or an enum.
pub(crate) enum StateShape {
  Struct(StateFields),
  Enum(Vec<StateVariant>),
}
