use std::fmt::Write;

use specta::datatype::NamedDataType;

use crate::enumerations::enumeration_member::EnumerationMember;
use crate::enumerations::enumeration_subject::EnumerationSubject;
use crate::typescript::TypeScriptSyntax;

/// TypeScript enum of one type, with its members in Rust declaration order.
pub(crate) struct Enumeration {
  pub subject: EnumerationSubject,
  pub members: Vec<EnumerationMember>,
}

impl Enumeration {
  /// Returns the enum name of a type: its own name with an `E` prefix.
  pub(super) fn enum_name(type_name: &str) -> String {
    format!("E{type_name}")
  }

  /// Returns whether the enum can replace the type itself, and not only its tag.
  pub(super) fn is_type_itself(&self) -> bool {
    self.subject == EnumerationSubject::Identities
  }

  /// Renders the type's declaration: the enum, followed by the union.
  pub(super) fn render(&self, named: &NamedDataType, union: &str) -> String {
    let name: String = Self::enum_name(&named.name);

    match &self.subject {
      EnumerationSubject::Identities => {
        let mut declaration: String = self.render_enum(
          &name,
          TypeScriptSyntax::render_docs(&named.docs, named.deprecated.as_ref(), ""),
        );

        let _ = writeln!(declaration);
        let _ = writeln!(
          declaration,
          "/** Every `{name}` as the spelling it crosses IPC as, for a value no member has narrowed. */"
        );
        let _ = writeln!(declaration, "export type {} = `${{{name}}}`;", named.name);

        declaration
      }
      // The union below carries the type's own docs, so the enum describes only the tag.
      EnumerationSubject::Discriminant { tag } => {
        let docs: String = format!(
          "/** Every `{tag}` the `{}` union is told apart by, so a switch or a comparison names one. */\n",
          named.name
        );

        format!("{}\n{union}", self.render_enum(&name, docs))
      }
    }
  }

  /// Renders the `export enum` declaration with `docs` above it.
  fn render_enum(&self, name: &str, docs: String) -> String {
    let mut declaration: String = docs;

    let _ = writeln!(declaration, "export enum {name} {{");

    for member in &self.members {
      declaration.push_str(&TypeScriptSyntax::render_docs(
        &member.docs,
        member.deprecated.as_ref(),
        "  ",
      ));

      let _ = writeln!(
        declaration,
        "  {} = {},",
        member.name,
        TypeScriptSyntax::render_string(&member.value)
      );
    }

    let _ = writeln!(declaration, "}}");

    declaration
  }
}
