use std::borrow::Cow;

use specta::datatype::{DataType, Field, Fields, NamedDataType, Struct, Variant};

/// Role of a type's enum, which decides how it is declared and used.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum EnumerationSubject {
  /// Every variant is a bare name, so the enum replaces the type and the union derives from it.
  Identities,
  /// Union of object shapes told apart by the field `tag`. The enum names only that field's values and is declared
  /// before the union.
  Discriminant { tag: String },
}

impl EnumerationSubject {
  /// Returns the role of the enum `named` declares, with the serialized spelling of each variant, or `None` when it
  /// declares none.
  pub(super) fn of(named: &NamedDataType) -> Option<(Self, Vec<&str>)> {
    if let Some(spellings) = Self::get_identity_spellings(named) {
      return Some((Self::Identities, spellings));
    }

    let (tag, spellings) = Self::get_tagged_spellings(named)?;

    Some((Self::Discriminant { tag: tag.to_owned() }, spellings))
  }

  /// Returns the serialized spelling of every variant when none carries data, or `None` otherwise.
  ///
  /// One variant with data makes Specta render the type as a union of object shapes, which
  /// [`Self::get_tagged_spellings`] handles.
  fn get_identity_spellings(named: &NamedDataType) -> Option<Vec<&str>> {
    let Some(DataType::Enum(declared)) = named.ty.as_ref() else {
      return None;
    };
    let mut spellings: Vec<&str> = Vec::with_capacity(declared.variants.len());

    for (name, variant) in &declared.variants {
      if variant.skip {
        continue;
      }

      spellings.push(Self::get_identity_spelling(name, variant)?);
    }

    // An enum without variants renders as `never` and has no members.
    (!spellings.is_empty()).then_some(spellings)
  }

  /// Returns the tag field and every variant's serialized spelling when `named` is an internally tagged union whose
  /// variants all use one tag.
  ///
  /// Serde's container attributes are private to `specta-serde`, so the shape is read instead. An internally tagged
  /// variant renders as named fields holding a one-member literal with the variant's spelling; a newtype variant
  /// intersects such fields with its payload. No other tagging renders that way.
  fn get_tagged_spellings(named: &NamedDataType) -> Option<(&str, Vec<&str>)> {
    let Some(DataType::Enum(declared)) = named.ty.as_ref() else {
      return None;
    };
    let mut spellings: Vec<&str> = Vec::with_capacity(declared.variants.len());
    let mut tag: Option<&str> = None;

    for (name, variant) in &declared.variants {
      if variant.skip {
        continue;
      }

      let (field, spelling) = Self::get_tag_fields(&variant.fields)
        .into_iter()
        .find_map(|fields| Self::get_tag_field(fields, name))?;

      if *tag.get_or_insert(field) != field {
        return None;
      }

      spellings.push(spelling);
    }

    tag.filter(|_| !spellings.is_empty()).map(|tag| (tag, spellings))
  }

  /// Returns the groups of named fields that may hold a variant's tag: its own, or those of each struct its one field
  /// intersects.
  fn get_tag_fields(fields: &Fields) -> Vec<&[(Cow<'static, str>, Field)]> {
    match fields {
      Fields::Named(named) => vec![named.fields.as_slice()],
      Fields::Unnamed(unnamed) => match unnamed.fields.as_slice() {
        [only] => match only.ty.as_ref() {
          Some(DataType::Intersection(parts)) => parts
            .iter()
            .filter_map(|part| match part {
              DataType::Struct(Struct {
                fields: Fields::Named(named),
                ..
              }) => Some(named.fields.as_slice()),
              _ => None,
            })
            .collect(),
          _ => Vec::new(),
        },
        _ => Vec::new(),
      },
      Fields::Unit => Vec::new(),
    }
  }

  /// Finds the tag: the field holding the variant's spelling as a one-member literal.
  fn get_tag_field<'a>(fields: &'a [(Cow<'static, str>, Field)], variant: &str) -> Option<(&'a str, &'a str)> {
    fields
      .iter()
      .filter_map(|(field, declared)| {
        let DataType::Enum(literal) = declared.ty.as_ref()? else {
          return None;
        };

        match literal.variants.as_slice() {
          [(spelling, only)] if matches!(only.fields, Fields::Unit) => Some((field.as_ref(), spelling.as_ref())),
          _ => None,
        }
      })
      .find(|(_, spelling)| *spelling == variant)
  }

  /// Returns the serialized spelling of a variant, or `None` when it carries data.
  fn get_identity_spelling<'a>(name: &'a str, variant: &'a Variant) -> Option<&'a str> {
    match &variant.fields {
      Fields::Unit => Some(name),
      Fields::Unnamed(fields) => match fields.fields.as_slice() {
        [only] => match only.ty.as_ref()? {
          DataType::Enum(literal) => match literal.variants.as_slice() {
            [(spelling, wrapped)] if matches!(wrapped.fields, Fields::Unit) => Some(spelling.as_ref()),
            _ => None,
          },
          _ => None,
        },
        _ => None,
      },
      Fields::Named(_) => None,
    }
  }
}

#[cfg(test)]
mod tests {
  use std::borrow::Cow;

  use serde::Serialize;
  use specta::Types;
  use specta::datatype::{DataType, Enum, Field, NamedDataType, Variant};
  use xrf_error::XrfResult;

  use super::EnumerationSubject;
  use crate::typescript::TypeScriptFormat;

  fn enumeration(variants: Vec<(Cow<'static, str>, Variant)>) -> DataType {
    let mut declared: Enum = Enum::default();

    declared.variants = variants;

    DataType::Enum(declared)
  }

  fn tag_literal(spelling: &'static str) -> DataType {
    enumeration(vec![(Cow::Borrowed(spelling), Variant::unit())])
  }

  fn union(variants: Vec<(&'static str, Option<(&'static str, DataType)>)>) -> NamedDataType {
    let mut types: Types = Types::default();

    NamedDataType::new("Union", &mut types, |_, named| {
      named.ty = Some(enumeration(
        variants
          .into_iter()
          .map(|(spelling, tag)| {
            let variant: Variant = match tag {
              // The payload keeps the variant from being a bare name.
              Some((field, literal)) => Variant::named()
                .field(field, Field::new(literal))
                .field("payload", Field::new(tag_literal("payload")))
                .build(),
              None => Variant::unit(),
            };

            (Cow::Borrowed(spelling), variant)
          })
          .collect(),
      ));
    })
  }

  #[test]
  fn an_internally_tagged_union_names_its_discriminants() {
    let named: NamedDataType = union(vec![
      ("thm", Some(("kind", tag_literal("thm")))),
      ("unsupported", Some(("kind", tag_literal("unsupported")))),
    ]);

    assert_eq!(
      EnumerationSubject::of(&named),
      Some((
        EnumerationSubject::Discriminant {
          tag: String::from("kind")
        },
        vec!["thm", "unsupported"]
      ))
    );
  }

  #[derive(Serialize, specta::Type)]
  struct Bounds {
    min: f32,
    max: f32,
  }

  #[derive(Serialize, specta::Type)]
  #[serde(tag = "kind", rename_all = "camelCase")]
  #[expect(dead_code, reason = "only its type is mapped")]
  enum Setting {
    Flag,
    Number(Bounds),
    Choice { values: Vec<String> },
  }

  #[test]
  fn an_internally_tagged_union_with_a_newtype_variant_names_its_discriminants() -> XrfResult {
    let mut collected: Types = Types::default();

    <Setting as specta::Type>::definition(&mut collected);

    let types: Types = TypeScriptFormat::map(&collected)?;
    let named: &NamedDataType = types
      .into_sorted_iter()
      .find(|named| named.name == "Setting")
      .expect("the union is mapped");

    assert_eq!(
      EnumerationSubject::of(named),
      Some((
        EnumerationSubject::Discriminant {
          tag: String::from("kind")
        },
        vec!["flag", "number", "choice"]
      ))
    );

    Ok(())
  }

  #[test]
  fn a_variant_whose_tag_does_not_carry_its_own_spelling_is_not_a_discriminant() {
    // An adjacently tagged union nests its payload under a second field, so its tag literal does not carry the
    // variant's name.
    let named: NamedDataType = union(vec![("thm", Some(("kind", tag_literal("other"))))]);

    assert_eq!(EnumerationSubject::of(&named), None);
  }

  #[test]
  fn variants_disagreeing_about_the_tag_field_name_no_enum() {
    // A union with two tags has no single discriminant to declare.
    let named: NamedDataType = union(vec![
      ("thm", Some(("kind", tag_literal("thm")))),
      ("unsupported", Some(("type", tag_literal("unsupported")))),
    ]);

    assert_eq!(EnumerationSubject::of(&named), None);
  }

  #[test]
  fn a_union_of_bare_identities_is_the_type_rather_than_a_discriminant() {
    let named: NamedDataType = union(vec![("thm", None), ("unsupported", None)]);

    assert_eq!(
      EnumerationSubject::of(&named),
      Some((EnumerationSubject::Identities, vec!["thm", "unsupported"]))
    );
  }
}
