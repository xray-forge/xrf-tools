use std::borrow::Cow;

use specta::datatype::{DataType, Deprecated, NamedDataType, Variant};
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};

/// Member of a generated TypeScript enum.
pub(crate) struct EnumerationMember {
  /// Rust variant name in screaming snake case.
  pub name: String,
  /// Rust variant name, reported when two members collide.
  pub variant: String,
  /// Serialized spelling of the variant, which is what crosses IPC.
  pub value: String,
  pub docs: Cow<'static, str>,
  pub deprecated: Option<Deprecated>,
}

impl EnumerationMember {
  /// Pairs each Rust variant with the spelling it serializes as.
  ///
  /// # Errors
  ///
  /// Returns an error when `source` is not an enum, or its number of variants differs from the serialized ones.
  pub(super) fn pair(named: &NamedDataType, source: &NamedDataType, spellings: Vec<&str>) -> XrfResult<Vec<Self>> {
    let Some(DataType::Enum(rust)) = source.ty.as_ref() else {
      return Err(XrfError::invalid(format!(
        "`{}` renders as a list of identities but was collected as another shape",
        named.name
      )));
    };
    let variants: Vec<&(Cow<'static, str>, Variant)> =
      rust.variants.iter().filter(|(_, variant)| !variant.skip).collect();

    if variants.len() != spellings.len() {
      return Err(XrfError::invalid(format!(
        "`{}` declares {} variants in Rust and serializes {}; they can no longer be paired by position",
        named.name,
        variants.len(),
        spellings.len()
      )));
    }

    Ok(
      variants
        .into_iter()
        .zip(spellings)
        .map(|((variant, declared), spelling)| Self {
          name: Self::member_name(variant),
          variant: variant.to_string(),
          value: spelling.to_string(),
          docs: declared.docs.clone(),
          deprecated: declared.deprecated.clone(),
        })
        .collect(),
    )
  }

  /// Converts a Rust variant name to its member name.
  pub(super) fn member_name(variant: &str) -> String {
    let characters: Vec<char> = variant.chars().collect();
    let mut member: String = String::with_capacity(variant.len() + 4);

    for (index, character) in characters.iter().copied().enumerate() {
      let previous: Option<char> = index.checked_sub(1).map(|index| characters[index]);
      let next: Option<char> = characters.get(index + 1).copied();
      let starts_word: bool = character.is_ascii_uppercase()
        && previous.is_some_and(|previous| {
          previous.is_ascii_lowercase()
            || previous.is_ascii_digit()
            || (previous.is_ascii_uppercase() && next.is_some_and(|next| next.is_ascii_lowercase()))
        });

      if starts_word {
        member.push('_');
      }

      member.extend(character.to_uppercase());
    }

    member
  }

  /// Checks that no two variants share a member name.
  ///
  /// # Errors
  ///
  /// Returns an error naming both Rust variants when two `members` share a name.
  pub(super) fn ensure_distinct(name: &str, members: &[Self]) -> XrfResult {
    let mut claimed: BTreeMap<&str, &str> = BTreeMap::new();

    for member in members {
      if let Some(previous) = claimed.insert(&member.name, &member.variant) {
        return Err(XrfError::invalid(format!(
          "`{name}` variants `{previous}` and `{}` both name the member `{}`. Rename one of the Rust variants.",
          member.variant, member.name
        )));
      }
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::borrow::Cow;

  use xrf_error::XrfResult;

  use super::EnumerationMember;

  fn member(variant: &str, value: &str) -> EnumerationMember {
    EnumerationMember {
      name: EnumerationMember::member_name(variant),
      variant: variant.to_string(),
      value: value.to_string(),
      docs: Cow::Borrowed(""),
      deprecated: None,
    }
  }

  #[test]
  fn a_word_starts_where_a_capital_follows_a_lower_case_letter() {
    assert_eq!(EnumerationMember::member_name("AiCrow"), "AI_CROW");
    assert_eq!(EnumerationMember::member_name("EnvMod"), "ENV_MOD");
    assert_eq!(EnumerationMember::member_name("PsStatic"), "PS_STATIC");
    assert_eq!(EnumerationMember::member_name("GeomX"), "GEOM_X");
  }

  #[test]
  fn a_word_starts_where_an_initialism_runs_into_one() {
    // A run of capitals ends before a capital followed by a lower-case letter, so this breaks into `WSTM` and `Gun`.
    assert_eq!(EnumerationMember::member_name("WSTMGun"), "WSTM_GUN");
    assert_eq!(EnumerationMember::member_name("CForm"), "C_FORM");
  }

  #[test]
  fn a_word_starts_where_a_capital_follows_a_digit() {
    assert_eq!(EnumerationMember::member_name("GF1S"), "GF1_S");
    assert_eq!(EnumerationMember::member_name("SOG7B"), "SOG7_B");
    // A digit starts no word, so a model number stays whole.
    assert_eq!(EnumerationMember::member_name("SM209"), "SM209");
    assert_eq!(EnumerationMember::member_name("Anm1"), "ANM1");
  }

  #[test]
  fn a_single_word_keeps_its_one_member() {
    assert_eq!(EnumerationMember::member_name("Thm"), "THM");
    assert_eq!(EnumerationMember::member_name("S"), "S");
  }

  #[test]
  fn a_trailing_underscore_survives_because_it_is_the_spelling() {
    assert_eq!(EnumerationMember::member_name("S_"), "S_");
    assert_eq!(EnumerationMember::member_name("Seq_"), "SEQ_");
  }

  #[test]
  fn a_member_is_derived_from_the_rust_identifier_and_not_from_the_wire_spelling() {
    assert_eq!(member("EnvMod", "env_mod").name, "ENV_MOD");
    assert_eq!(member("CForm", "cform").name, "C_FORM");
  }

  #[test]
  fn distinct_members_are_accepted() -> XrfResult {
    EnumerationMember::ensure_distinct("XrayExtension", &[member("EnvMod", "env_mod"), member("Ogf", "ogf")])
  }

  #[test]
  fn a_collision_names_the_rust_variants_rather_than_the_spellings_they_serialize_as() {
    let error: String = EnumerationMember::ensure_distinct(
      "XrayExtension",
      &[member("EnvMod", "env_mod"), member("Env_Mod", "envmod")],
    )
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

    assert!(
      error.contains("`XrayExtension` variants `EnvMod` and `Env_Mod` both name the member `ENV_MOD`."),
      "{error}"
    );
  }
}
