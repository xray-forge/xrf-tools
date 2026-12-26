use std::panic::Location;

use specta::Types;
use specta::datatype::NamedDataType;
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};

use crate::enumerations::enumeration::Enumeration;
use crate::enumerations::enumeration_member::EnumerationMember;
use crate::enumerations::enumeration_subject::EnumerationSubject;
use crate::typescript::TypeReference;

/// Enums of the exported types, by type name.
pub(crate) struct Enumerations {
  declared: BTreeMap<String, Enumeration>,
}

impl Enumerations {
  /// Resolves the types that declare an enum, pairing Rust variant names with their serialized spellings.
  ///
  /// # Errors
  ///
  /// Returns an error when a mapped type has no Rust source, or its members cannot be paired or collide.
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

      // Matched by declaration site, since a rename changes the name in only one of the two views.
      let source: &NamedDataType = sources
        .get(&(named.module_path.as_ref(), named.location))
        .ok_or_else(|| XrfError::invalid(format!("`{}` was mapped from no collected type", named.name)))?;
      let members: Vec<EnumerationMember> = EnumerationMember::pair(named, source, spellings)?;

      EnumerationMember::ensure_distinct(&named.name, &members)?;
      declared.insert(named.name.to_string(), Enumeration { subject, members });
    }

    Ok(Self { declared })
  }

  /// Returns the name of the enum a type declares, or `None` when it declares none.
  pub(crate) fn enum_name_of(&self, name: &str) -> Option<String> {
    self.declared.contains_key(name).then(|| Enumeration::enum_name(name))
  }

  /// Renders a type's declaration from Specta's `union`, with the type's enum when it has one.
  pub(crate) fn render(&self, named: &NamedDataType, union: &str) -> String {
    self
      .declared
      .get(named.name.as_ref())
      .map_or_else(|| union.to_owned(), |enumeration| enumeration.render(named, union))
  }

  /// Replaces parameter types in the wrappers of `source` by their enums, where the enum replaces the type.
  ///
  /// Return types keep the union, because a value received over IPC is an unchecked string.
  ///
  /// # Errors
  ///
  /// Returns an error when `source`, rendered for `module`, does not parse as TypeScript.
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
  use xrf_collections::BTreeMap;
  use xrf_error::XrfResult;

  use super::Enumerations;
  use crate::enumerations::enumeration::Enumeration;
  use crate::enumerations::enumeration_subject::EnumerationSubject;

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
