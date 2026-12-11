use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use specta::Types;
use specta::datatype::NamedDataType;
use xrf_error::{XrfError, XrfResult};

use crate::enumerations::Enumerations;
use crate::input::MirrorImports;
use crate::typescript::TypeReference;

/// Which module declares which type, split by whether a workspace crate owns it, and the rules that has to satisfy.
pub(crate) struct TypeOwnership<'a> {
  /// Type name, or a type's enum, to the bindings module declaring it.
  owners: BTreeMap<String, String>,
  /// Names of the types declared outside the workspace, which no bindings module can hold.
  ///
  /// Tauri Specta registers `std::result::Result` whether or not the error handling mode makes use of it. One
  /// that stays unreferenced is simply absent from the output; one that is referenced has nowhere to live.
  foreign: BTreeSet<String>,
  /// Bindings module to the types it declares.
  declared: BTreeMap<String, Vec<&'a NamedDataType>>,
  /// How an import names the module declaring a type.
  imports: &'a MirrorImports,
}

impl<'a> TypeOwnership<'a> {
  /// Resolves every type of `types`, and the enum `enumerations` declares beside it, to the module of its crate; an
  /// import of one names it as `imports` addresses it.
  ///
  /// # Errors
  ///
  /// When two types carry one name, in two modules or in one.
  pub(crate) fn resolve(types: &'a Types, enumerations: &Enumerations, imports: &'a MirrorImports) -> XrfResult<Self> {
    let mut ownership: Self = Self {
      owners: BTreeMap::new(),
      foreign: BTreeSet::new(),
      declared: BTreeMap::new(),
      imports,
    };

    for named in types.into_sorted_iter() {
      if named.ty.is_none() {
        continue;
      }

      let Some(module) = Self::find_module(&named.module_path) else {
        ownership.foreign.insert(named.name.to_string());

        continue;
      };

      ownership.declare(named.name.to_string(), &module)?;

      // Not a collected type of its own, yet a module naming it has to import it from wherever its type is declared.
      if let Some(enumeration) = enumerations.enum_name_of(&named.name) {
        ownership.declare(enumeration, &module)?;
      }

      ownership.declared.entry(module).or_default().push(named);
    }

    Ok(ownership)
  }

  /// The module owning what `module_path!()` places at `module_path`, named after its first segment, the declaring
  /// crate (`xrf_material` writes `xrf-material`); `None` for a crate outside the workspace, which has no module.
  pub(crate) fn find_module(module_path: &str) -> Option<String> {
    let declaring_crate: &str = module_path.split("::").next()?;

    declaring_crate
      .starts_with("xrf_")
      .then(|| declaring_crate.replace('_', "-"))
  }

  /// Every module declaring a type.
  pub(crate) fn list_modules(&self) -> impl Iterator<Item = &String> {
    self.declared.keys()
  }

  /// The types `module` declares, in Specta's sorted order.
  pub(crate) fn list_declared(&self, module: &str) -> impl Iterator<Item = &'a NamedDataType> {
    self.declared.get(module).into_iter().flatten().copied()
  }

  /// The module declaring a type, or a type's enum, of `name`, where one does.
  pub(crate) fn find_owner(&self, name: &str) -> Option<&str> {
    self.owners.get(name).map(String::as_str)
  }

  /// The types `source`, rendered for `module`, refers to and another module declares, each beside that module.
  ///
  /// # Errors
  ///
  /// When `source` does not parse as TypeScript, or refers to a type declared outside the workspace.
  pub(crate) fn find_references(&self, module: &str, source: &str) -> XrfResult<BTreeMap<&str, &str>> {
    let mut referenced: BTreeMap<&str, &str> = BTreeMap::new();
    let mut foreign: BTreeSet<&str> = BTreeSet::new();

    for TypeReference { name, .. } in TypeReference::list(module, source)? {
      if let Some((name, owner)) = self.owners.get_key_value(&name) {
        if owner != module {
          referenced.insert(name, owner);
        }
      } else if let Some(name) = self.foreign.get(&name) {
        foreign.insert(name);
      }
    }

    if foreign.is_empty() {
      return Ok(referenced);
    }

    Err(XrfError::invalid(format!(
      "{module} references {foreign:?}, declared outside the workspace. Give them a module before use."
    )))
  }

  /// Import statements pulling every one of `referenced` from the module that declares it.
  pub(crate) fn render_imports(&self, referenced: &BTreeMap<&str, &str>) -> String {
    let mut grouped: BTreeMap<&str, Vec<&str>> = BTreeMap::new();

    for (name, module) in referenced {
      grouped.entry(module).or_default().push(name);
    }

    grouped
      .into_iter()
      .map(|(module, names)| {
        format!(
          "import {{ {} }} from \"{}\";\n",
          names.join(", "),
          self.imports.type_module(module)
        )
      })
      .collect()
  }

  /// Fails when type modules would import each other.
  ///
  /// # Errors
  ///
  /// When `graph`, a module to the ones it imports, holds a cycle, naming the path that closes it.
  pub(crate) fn ensure_no_import_cycles(graph: &BTreeMap<&str, BTreeSet<&str>>) -> XrfResult {
    let mut settled: BTreeSet<&str> = BTreeSet::new();

    for module in graph.keys() {
      Self::walk_imports(module, graph, &mut Vec::new(), &mut settled)?;
    }

    Ok(())
  }

  /// Walks the modules `module` imports depth first, failing on one already on `path`.
  fn walk_imports<'g>(
    module: &'g str,
    graph: &BTreeMap<&'g str, BTreeSet<&'g str>>,
    path: &mut Vec<&'g str>,
    settled: &mut BTreeSet<&'g str>,
  ) -> XrfResult {
    if settled.contains(module) {
      return Ok(());
    }

    if path.contains(&module) {
      return Err(XrfError::invalid(format!(
        "Type modules import each other: {} -> {module}",
        path.join(" -> ")
      )));
    }

    path.push(module);

    for imported in graph.get(module).into_iter().flatten() {
      Self::walk_imports(imported, graph, path, settled)?;
    }

    path.pop();
    settled.insert(module);

    Ok(())
  }

  /// Records that `module` declares `name`.
  fn declare(&mut self, name: String, module: &str) -> XrfResult {
    match self.owners.entry(name) {
      Entry::Vacant(vacant) => {
        vacant.insert(module.to_string());

        Ok(())
      }
      Entry::Occupied(declared) if declared.get() == module => Err(XrfError::invalid(format!(
        "`{}` is declared twice in `{module}`",
        declared.key()
      ))),
      Entry::Occupied(declared) => Err(XrfError::invalid(format!(
        "`{}` is declared by both `{}` and `{module}`",
        declared.key(),
        declared.get()
      ))),
    }
  }
}

#[cfg(test)]
mod tests {
  use std::collections::{BTreeMap, BTreeSet};

  use specta::Types;
  use xrf_error::XrfResult;

  use super::TypeOwnership;
  use crate::enumerations::Enumerations;
  use crate::input::MirrorImports;

  const IMPORTS: MirrorImports = MirrorImports::new("#");

  mod first {
    #[derive(specta::Type)]
    #[expect(dead_code, reason = "only its type is collected")]
    pub(super) struct Shared {
      first: u32,
    }
  }

  mod second {
    #[derive(specta::Type)]
    #[expect(dead_code, reason = "only its type is collected")]
    pub(super) struct Shared {
      second: u32,
    }
  }

  fn resolve(types: &Types) -> XrfResult<TypeOwnership<'_>> {
    TypeOwnership::resolve(
      types,
      &Enumerations::resolve(&Types::default(), &Types::default())?,
      &IMPORTS,
    )
  }

  #[test]
  fn refuses_two_types_of_one_name_in_one_module() -> XrfResult {
    let mut types: Types = Types::default();

    <first::Shared as specta::Type>::definition(&mut types);
    assert_eq!(resolve(&types)?.find_owner("Shared"), Some("xrf-ipc-typescript"));
    <second::Shared as specta::Type>::definition(&mut types);

    let error: String = resolve(&types).err().map(|error| error.to_string()).unwrap_or_default();

    assert!(
      error.contains("`Shared` is declared twice in `xrf-ipc-typescript`"),
      "{error}"
    );

    Ok(())
  }

  #[test]
  fn imports_what_another_module_declares_and_refuses_a_foreign_type() -> XrfResult {
    let mut types: Types = Types::default();

    <first::Shared as specta::Type>::definition(&mut types);

    let mut ownership: TypeOwnership<'_> = resolve(&types)?;

    ownership.foreign.insert(String::from("Result"));

    let source: &str = "/** A Result. */\nexport type Own = { shared: Array<Shared>; result: \"Result\" };\n";
    let referenced: BTreeMap<&str, &str> = ownership.find_references("xrf-fixture", source)?;

    assert_eq!(referenced, BTreeMap::from([("Shared", "xrf-ipc-typescript")]));
    assert_eq!(
      ownership.render_imports(&referenced),
      "import { Shared } from \"#/types/xrf-ipc-typescript\";\n"
    );
    assert!(ownership.find_references("xrf-ipc-typescript", source)?.is_empty());

    let error: String = ownership
      .find_references("xrf-fixture", "export type Own = Result<string>;")
      .err()
      .map(|error| error.to_string())
      .unwrap_or_default();

    assert!(error.contains("xrf-fixture references {\"Result\"}"), "{error}");

    Ok(())
  }

  #[test]
  fn refuses_modules_importing_each_other() {
    let error: String = TypeOwnership::ensure_no_import_cycles(&BTreeMap::from([
      ("a", BTreeSet::from(["b", "c"])),
      ("b", BTreeSet::from(["c"])),
      ("c", BTreeSet::from(["b"])),
    ]))
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

    assert!(
      error.contains("Type modules import each other: a -> b -> c -> b"),
      "{error}"
    );
  }

  #[test]
  fn a_crate_owns_a_module_named_after_it() {
    assert_eq!(
      TypeOwnership::find_module("xrf_material::texture"),
      Some(String::from("xrf-material"))
    );
    assert_eq!(
      TypeOwnership::find_module("xrf_editor_levels::parts"),
      Some(String::from("xrf-editor-levels"))
    );
    assert_eq!(TypeOwnership::find_module("serde_json::value"), None);
  }
}
