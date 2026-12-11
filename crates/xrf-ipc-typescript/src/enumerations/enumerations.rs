use std::collections::BTreeMap;
use std::panic::Location;

use specta::Types;
use specta::datatype::NamedDataType;
use xrf_error::{XrfError, XrfResult};

use crate::enumerations::enumeration::Enumeration;
use crate::enumerations::enumeration_member::EnumerationMember;
use crate::enumerations::enumeration_subject::EnumerationSubject;
use crate::typescript::TypeReference;

/// Every exported type that declares a TypeScript enum, keyed by the type's own name.
pub(crate) struct Enumerations {
  declared: BTreeMap<String, Enumeration>,
}

impl Enumerations {
  /// Resolves which collected types declare an enum, pairing the Rust variant names with the wire ones.
  ///
  /// # Errors
  ///
  /// When a mapped type has no Rust source, or its members cannot be paired or collide ([`EnumerationMember::pair`],
  /// [`EnumerationMember::ensure_distinct`]).
  pub(crate) fn resolve(collected: &Types, types: &Types) -> XrfResult<Self> {
    let sources: BTreeMap<(&str, Location<'static>), &NamedDataType> = collected
      .into_sorted_iter()
      .map(|named| ((named.module_path.as_ref(), named.location), named))
      .collect();
    let mut declared: BTreeMap<String, Enumeration> = BTreeMap::new();

    for named in types.into_sorted_iter() {
      let Some((subject, spellings)) = EnumerationSubject::of(named) else {
        continue;
      };

      // Located by declaration site rather than by name: a rename leaves the two views agreeing on nothing else.
      let source: &NamedDataType = sources
        .get(&(named.module_path.as_ref(), named.location))
        .ok_or_else(|| XrfError::invalid(format!("`{}` was mapped from no collected type", named.name)))?;
      let members: Vec<EnumerationMember> = EnumerationMember::pair(named, source, spellings)?;

      EnumerationMember::ensure_distinct(&named.name, &members)?;
      declared.insert(named.name.to_string(), Enumeration { subject, members });
    }

    Ok(Self { declared })
  }

  /// The enum `name` declares, or `None` for a type that declares none.
  pub(crate) fn enum_name_of(&self, name: &str) -> Option<String> {
    self.declared.contains_key(name).then(|| Enumeration::enum_name(name))
  }

  /// One type as the frontend declares it: whatever Specta rendered, with the enum this type declares.
  pub(crate) fn render(&self, named: &NamedDataType, union: &str) -> String {
    self
      .declared
      .get(named.name.as_ref())
      .map_or_else(|| union.to_owned(), |enumeration| enumeration.render(named, union))
  }

  /// `source` with each parameter of its wrappers typed by the enum of its type, where that enum is the type itself.
  ///
  /// What a wrapper answers keeps the union: a value off the wire is a raw string, which naming the enum would assert
  /// rather than check.
  ///
  /// # Errors
  ///
  /// When `source`, rendered for `module`, does not parse as TypeScript.
  pub(crate) fn rewrite_parameters(&self, module: &str, source: &str) -> XrfResult<String> {
    let mut rewritten: String = String::with_capacity(source.len());
    let mut copied: usize = 0;

    for TypeReference { name, range } in TypeReference::list_in_parameters(module, source)? {
      if self.declared.get(&name).is_some_and(Enumeration::is_type_itself) {
        rewritten.push_str(&source[copied..range.start]);
        rewritten.push_str(&Enumeration::enum_name(&name));
        copied = range.end;
      }
    }

    rewritten.push_str(&source[copied..]);

    Ok(rewritten)
  }
}

#[cfg(test)]
mod tests {
  use std::collections::BTreeMap;

  use xrf_error::XrfResult;

  use super::Enumerations;
  use crate::enumerations::enumeration::Enumeration;
  use crate::enumerations::enumeration_subject::EnumerationSubject;

  /// Two sets of identities, and a union told apart by its `kind`.
  fn enumerations() -> Enumerations {
    let declare = |name: &str, subject: EnumerationSubject| {
      (
        name.to_string(),
        Enumeration {
          subject,
          members: Vec::new(),
        },
      )
    };

    Enumerations {
      declared: BTreeMap::from([
        declare("XrayAssetType", EnumerationSubject::Identities),
        declare("DialogProjectMode", EnumerationSubject::Identities),
        declare(
          "Setting",
          EnumerationSubject::Discriminant {
            tag: String::from("kind"),
          },
        ),
      ]),
    }
  }

  fn rewrite(wrappers: &str) -> XrfResult<String> {
    enumerations().rewrite_parameters("fixture", &format!("export const commands = {{\n{wrappers}}};\n"))
  }

  #[test]
  fn a_parameter_is_rewritten_to_the_enum_at_any_depth() -> XrfResult {
    assert_eq!(
      rewrite(
        "  listAssets: (roots: XrayRoots, kinds: XrayAssetType[] | null) => __TAURI_INVOKE<XrayAsset[]>(ECommand.LIST, { roots, kinds }),\n"
      )?,
      "export const commands = {\n  listAssets: (roots: XrayRoots, kinds: EXrayAssetType[] | null) => __TAURI_INVOKE<XrayAsset[]>(ECommand.LIST, { roots, kinds }),\n};\n"
    );

    Ok(())
  }

  #[test]
  fn a_return_keeps_the_union_it_is_read_back_as() -> XrfResult {
    assert_eq!(
      rewrite(concat!(
        "  getProject: () => __TAURI_INVOKE<SessionRestore<Array<DialogProjectMode>>>(ECommand.GET),\n",
        "  openProject: (mode: DialogProjectMode): Promise<DialogProjectMode> => invokeRaw(ECommand.OPEN, { mode }),\n",
      ))?,
      concat!(
        "export const commands = {\n",
        "  getProject: () => __TAURI_INVOKE<SessionRestore<Array<DialogProjectMode>>>(ECommand.GET),\n",
        "  openProject: (mode: EDialogProjectMode): Promise<DialogProjectMode> => invokeRaw(ECommand.OPEN, { mode }),\n",
        "};\n",
      )
    );

    Ok(())
  }

  #[test]
  fn prose_and_a_union_of_shapes_are_left_alone() -> XrfResult {
    assert_eq!(
      rewrite("  /** Answers a DialogProjectMode. */\n  set: (mode: DialogProjectMode, to: Setting) => null,\n")?,
      "export const commands = {\n  /** Answers a DialogProjectMode. */\n  set: (mode: EDialogProjectMode, to: Setting) => null,\n};\n"
    );

    Ok(())
  }
}
