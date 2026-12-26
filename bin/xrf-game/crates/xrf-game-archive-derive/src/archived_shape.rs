use crate::archived_fields::ArchivedFields;
use crate::archived_variant::ArchivedVariant;

/// Shape of an archived type: a struct of named fields, or an enum.
pub(crate) enum ArchivedShape {
  Struct(ArchivedFields),
  Enum(Vec<ArchivedVariant>),
}
