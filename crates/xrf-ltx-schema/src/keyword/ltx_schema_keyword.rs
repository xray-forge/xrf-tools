use xrf_text::EditDistance;

use crate::keyword::ltx_schema_keyword_place::LtxSchemaKeywordPlace;

/// Keyword of a schema file. The reader's errors and the guide both come from this table.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum LtxSchemaKeyword {
  Kind,
  BuiltIn,
  Call,
  SchemaDescription,
  Value,
  FieldDescription,
  EnumDescriptions,
  Mapping,
  Type,
  Optional,
  Default,
  Minimum,
  Maximum,
  ExclusiveMinimum,
  ExclusiveMaximum,
  Unit,
  Enum,
  AnyOf,
  Items,
  MinItems,
  MaxItems,
  Tuple,
  Keys,
  Values,
  Reference,
}

impl LtxSchemaKeyword {
  /// Every keyword, in the order of the guide.
  pub const ALL: [Self; 25] = [
    Self::Kind,
    Self::BuiltIn,
    Self::Call,
    Self::SchemaDescription,
    Self::Value,
    Self::FieldDescription,
    Self::EnumDescriptions,
    Self::Mapping,
    Self::Type,
    Self::Optional,
    Self::Default,
    Self::Minimum,
    Self::Maximum,
    Self::ExclusiveMinimum,
    Self::ExclusiveMaximum,
    Self::Unit,
    Self::Enum,
    Self::AnyOf,
    Self::Items,
    Self::MinItems,
    Self::MaxItems,
    Self::Tuple,
    Self::Keys,
    Self::Values,
    Self::Reference,
  ];

  /// Keywords that say what a record takes, of which it has exactly one.
  pub(crate) const SHAPES: [Self; 7] = [
    Self::Type,
    Self::Enum,
    Self::AnyOf,
    Self::Items,
    Self::Tuple,
    Self::Values,
    Self::Reference,
  ];

  /// Returns the keyword written as `name` at `place`.
  ///
  /// # Errors
  ///
  /// Returns the reason there is none, with the nearest one.
  pub(crate) fn find(place: LtxSchemaKeywordPlace, name: &str) -> Result<Self, String> {
    let placed = || Self::ALL.into_iter().filter(|keyword| keyword.get_place() == place);

    placed()
      .find(|keyword| keyword.as_name() == name)
      .ok_or_else(|| Self::describe_unknown(place.describe(), name, placed().map(Self::as_name)))
  }

  /// Returns the reason `name` is no `what`, with the nearest of `names`.
  pub(crate) fn describe_unknown<'a>(what: &str, name: &str, names: impl IntoIterator<Item = &'a str>) -> String {
    match EditDistance::find_closest(name, names) {
      Some(closest) => format!("'{name}' is no {what}; did you mean '{closest}'?"),
      None => format!("'{name}' is no {what}"),
    }
  }

  /// Returns the name as a file writes it.
  pub fn as_name(self) -> &'static str {
    match self {
      Self::Kind => "@kind",
      Self::BuiltIn => "@built_in",
      Self::Call => "@call",
      Self::SchemaDescription => "@description",
      Self::Value => "@value",
      Self::FieldDescription => "description",
      Self::EnumDescriptions => "enum_descriptions",
      Self::Mapping => "mapping",
      Self::Type => "type",
      Self::Optional => "optional",
      Self::Default => "default",
      Self::Minimum => "minimum",
      Self::Maximum => "maximum",
      Self::ExclusiveMinimum => "exclusive_minimum",
      Self::ExclusiveMaximum => "exclusive_maximum",
      Self::Unit => "unit",
      Self::Enum => "enum",
      Self::AnyOf => "any_of",
      Self::Items => "items",
      Self::MinItems => "min_items",
      Self::MaxItems => "max_items",
      Self::Tuple => "tuple",
      Self::Keys => "keys",
      Self::Values => "values",
      Self::Reference => "reference",
    }
  }

  pub fn get_place(self) -> LtxSchemaKeywordPlace {
    match self {
      Self::Kind | Self::BuiltIn | Self::Call | Self::SchemaDescription | Self::Value => LtxSchemaKeywordPlace::Schema,
      Self::FieldDescription | Self::EnumDescriptions | Self::Mapping => LtxSchemaKeywordPlace::Field,
      _ => LtxSchemaKeywordPlace::Record,
    }
  }

  /// Returns the description for a person.
  pub fn get_help(self) -> &'static str {
    match self {
      Self::Kind => "Kind of definition the schema governs.",
      Self::BuiltIn => "Names of the kind that exist without a definition, so none may declare them.",
      Self::Call => "Field whose word names a call that stands for the part: `word(value, name = value)`.",
      Self::SchemaDescription => "Description of the schema.",
      Self::Value => "Type of the one value the schema describes, in place of fields.",
      Self::FieldDescription => "Description of the field.",
      Self::EnumDescriptions => "Description of one word of the field: `x.enum_descriptions.word`.",
      Self::Mapping => "Schema whose fields join when the field holds the word: `x.mapping.word`.",
      Self::Type => "Name of a type or of a schema.",
      Self::Optional => "`true` when the field may be left out.",
      Self::Default => "Value of the field when it is left out.",
      Self::Minimum => "Least number, itself allowed.",
      Self::Maximum => "Greatest number, itself allowed.",
      Self::ExclusiveMinimum => "Number that the value is above.",
      Self::ExclusiveMaximum => "Number that the value is below.",
      Self::Unit => "Unit of the number, for people.",
      Self::Enum => "Words, one of which is the value.",
      Self::AnyOf => "Types, any of which the value may have.",
      Self::Items => "Type of each item of a list.",
      Self::MinItems => "Least length of the list.",
      Self::MaxItems => "Greatest length of the list.",
      Self::Tuple => "Types of the values, in order, no more and no fewer.",
      Self::Keys => "Type of the names in a map, beside `values`.",
      Self::Values => "Type of the values in a map, each under a name of its own.",
      Self::Reference => "Schema that governs what the value names.",
    }
  }
}
