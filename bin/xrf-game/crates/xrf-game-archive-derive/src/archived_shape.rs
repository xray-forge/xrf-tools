use crate::archived_fields::ArchivedFields;
use crate::archived_variant::ArchivedVariant;

/// What an archived type is: a struct of named fields, or an enum of unit and named-field variants.
pub(crate) enum ArchivedShape {
  Struct(ArchivedFields),
  Enum(Vec<ArchivedVariant>),
}
