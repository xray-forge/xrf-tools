use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::iter;

use specta::datatype::{DataType, NamedDataType};
use specta::{Format, Types};
use specta_typescript::{Exporter, Typescript, primitives};
use xrf_error::{XrfError, XrfResult};
use xrf_ipc::IpcConstant;

use crate::collected::CollectedConstants;
use crate::enumerations::Enumerations;
use crate::render::{GeneratedMirror, TypeOwnership};
use crate::typescript::{TypeScriptFormat, TypeScriptSyntax};

/// Renders `types/`, one module per crate that declares an exported type or constant.
pub(crate) struct TypeModuleRenderer<'a> {
  exporter: Exporter,
  /// The collected types as [`TypeScriptFormat`] maps them.
  types: &'a Types,
  ownership: &'a TypeOwnership<'a>,
  enumerations: &'a Enumerations,
}

impl<'a> TypeModuleRenderer<'a> {
  /// The largest integer a JavaScript number holds exactly, `Number.MAX_SAFE_INTEGER`.
  const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

  /// A renderer of the mapped `types`, each into the module `ownership` gives it, with the enum `enumerations`
  /// declares.
  pub(crate) fn new(types: &'a Types, ownership: &'a TypeOwnership<'a>, enumerations: &'a Enumerations) -> Self {
    Self {
      exporter: Typescript::default().into(),
      types,
      ownership,
      enumerations,
    }
  }

  /// Renders every module declaring a type or one of `constants` into `mirror`.
  ///
  /// # Errors
  ///
  /// When a type or constant cannot be rendered, a module refers to a type declared outside the workspace, or the
  /// modules would import each other.
  pub(crate) fn render_all(&self, constants: &CollectedConstants, mirror: &mut GeneratedMirror) -> XrfResult {
    let modules: BTreeSet<&String> = self.ownership.list_modules().chain(constants.modules()).collect();
    let mut graph: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();

    for module in modules {
      let mut declarations: Vec<String> = constants
        .of_module(module)
        .map(|(constant, data_type)| self.render_constant(constant, data_type, module))
        .collect::<XrfResult<Vec<String>>>()?;

      for declared in self.ownership.list_declared(module) {
        declarations.push(self.render_declaration(declared, module)?);
      }

      let source: String = declarations.join("\n");
      let referenced: BTreeMap<&str, &str> = self.ownership.find_references(module, &source)?;
      let mut imports: String = self.ownership.render_imports(&referenced);

      if !imports.is_empty() {
        imports.push('\n');
      }

      mirror.insert(GeneratedMirror::TYPES_DIRECTORY, module, &format!("{imports}{source}"));
      graph.insert(module, referenced.into_values().collect());
    }

    TypeOwnership::ensure_no_import_cycles(&graph)
  }

  /// One type as the frontend declares it, which is Specta's rendering, its doc indentation normalized, plus whatever
  /// enum the type declares.
  fn render_declaration(&self, declared: &NamedDataType, module: &str) -> XrfResult<String> {
    let union: String = primitives::export(&self.exporter, self.types, iter::once(declared), "")
      .map_err(|error| XrfError::serialization(format!("Failed to export {module} type {}: {error}", declared.name)))?;

    Ok(TypeScriptSyntax::normalize_doc_indentation(
      &self.enumerations.render(declared, &union),
    ))
  }

  /// One constant as the frontend declares it: its doc comment, then `export const NAME: type = value;`.
  fn render_constant(&self, constant: &IpcConstant, data_type: &DataType, module: &str) -> XrfResult<String> {
    // Another module's type of the name would be imported into this one, where it collides with the constant.
    if let Some(owner) = self.ownership.find_owner(constant.name) {
      return Err(XrfError::invalid(format!(
        "Constant `{}` of {module} takes the name of a type {owner} declares",
        constant.name
      )));
    }

    let value: serde_json::Value = (constant.value)().map_err(|error| {
      XrfError::serialization(format!(
        "Constant `{}` of `{}` does not serialize: {error}",
        constant.name, constant.module_path
      ))
    })?;

    Self::ensure_exact_numbers(constant, &value)?;

    let doc: String = TypeScriptSyntax::render_docs(constant.doc, None, "");
    let literal: String = TypeScriptSyntax::render_value(&value);
    let kind: String = match &value {
      // Its own literal, by assertion rather than annotation, as the frontend's lint asks of a literal type.
      serde_json::Value::String(_) => {
        return Ok(format!("{doc}export const {} = {literal} as const;\n", constant.name));
      }
      serde_json::Value::Number(_) => String::from("number"),
      serde_json::Value::Bool(_) => String::from("boolean"),
      serde_json::Value::Object(_) | serde_json::Value::Array(_) => self.render_type(constant, data_type)?,
      serde_json::Value::Null => {
        return Err(XrfError::invalid(format!(
          "Constant `{}` of {module} serializes to null, which the bindings cannot type",
          constant.name
        )));
      }
    };

    Ok(format!("{doc}export const {}: {kind} = {literal};\n", constant.name))
  }

  /// Fails on an integer, at any depth of `value`, that a JavaScript number does not hold exactly.
  fn ensure_exact_numbers(constant: &IpcConstant, value: &serde_json::Value) -> XrfResult {
    match value {
      serde_json::Value::Object(fields) => fields
        .values()
        .try_for_each(|field| Self::ensure_exact_numbers(constant, field)),
      serde_json::Value::Array(elements) => elements
        .iter()
        .try_for_each(|element| Self::ensure_exact_numbers(constant, element)),
      serde_json::Value::Number(number)
        if number
          .as_i64()
          .map(i64::unsigned_abs)
          .or(number.as_u64())
          .is_some_and(|magnitude| magnitude > Self::MAX_SAFE_INTEGER) =>
      {
        Err(XrfError::invalid(format!(
          "Constant `{}` of `{}` holds {number}, an integer a JavaScript number does not hold exactly",
          constant.name, constant.module_path
        )))
      }
      _ => Ok(()),
    }
  }

  /// The TypeScript type of an object or array constant: a reference to a named type, or the inline shape of any other.
  fn render_type(&self, constant: &IpcConstant, data_type: &DataType) -> XrfResult<String> {
    // `primitives` renders a type as given, so the rules the collected types went through are applied to this one here.
    let format: TypeScriptFormat = TypeScriptFormat::default();
    let data_type: Cow<'_, DataType> = format.map_type(self.types, data_type).map_err(|error| {
      XrfError::serialization(format!(
        "Failed to apply the TypeScript format to the type of constant `{}`: {error}",
        constant.name
      ))
    })?;

    match data_type.as_ref() {
      DataType::Reference(_) => primitives::reference(&self.exporter, self.types, &data_type),
      other => primitives::inline(&self.exporter, self.types, other),
    }
    .map_err(|error| {
      XrfError::serialization(format!(
        "Constant `{}` of `{}` has a type the bindings cannot name: {error}",
        constant.name, constant.module_path
      ))
    })
  }
}

#[cfg(test)]
mod tests {
  use serde::Serialize;
  use specta::Types;
  use specta::datatype::DataType;
  use xrf_error::XrfResult;
  use xrf_ipc::IpcConstant;

  use crate::collected::CollectedConstants;
  use crate::enumerations::Enumerations;
  use crate::input::MirrorImports;
  use crate::render::{GeneratedMirror, TypeModuleRenderer, TypeOwnership};
  use crate::typescript::TypeScriptFormat;

  const IMPORTS: MirrorImports = MirrorImports::new("@/fixture");

  /// One constant rendered alone, into a module declaring nothing but the types its own type references.
  fn render(constant: &IpcConstant) -> XrfResult<String> {
    let mut collected: Types = Types::default();
    let data_type: DataType = (constant.data_type)(&mut collected);
    let types: Types = TypeScriptFormat::map(&collected)?;
    let enumerations: Enumerations = Enumerations::resolve(&collected, &types)?;
    let ownership: TypeOwnership<'_> = TypeOwnership::resolve(&types, &enumerations, &IMPORTS)?;

    TypeModuleRenderer::new(&types, &ownership, &enumerations).render_constant(constant, &data_type, "xrf-fixture")
  }

  fn refusal(constant: &IpcConstant) -> String {
    render(constant)
      .err()
      .map(|error| error.to_string())
      .unwrap_or_default()
  }

  /// Limits a test exports as one value.
  #[derive(Serialize, specta::Type)]
  #[serde(rename_all = "camelCase")]
  struct ExportedLimits {
    /// Spellings the test admits.
    names: &'static [&'static str],
    most_steps: u32,
  }

  /// The limits the test exports, whose type no command carries.
  #[xrf_ipc::constant]
  const EXPORTED_LIMITS: ExportedLimits = ExportedLimits {
    names: &["steps", "two words"],
    most_steps: 7,
  };

  /// Steps a test exports to its crate's module.
  ///
  /// The second line closes no comment: */
  #[xrf_ipc::constant]
  const EXPORTED_STEPS: u32 = 7;

  /// A name the test exports beside the steps.
  #[xrf_ipc::constant]
  const EXPORTED_NAME: &str = "steps";

  /// A pattern the test exports as written:
  ///   its indent and its ` *  ` kept.
  #[xrf_ipc::constant]
  const EXPORTED_PATTERN: &str = "a *  b";

  #[test]
  fn renders_a_marked_constant_into_its_crate_s_module_with_its_doc() -> XrfResult {
    let mut collected: Types = Types::default();
    let constants: CollectedConstants = CollectedConstants::collect(&mut collected)?;
    let types: Types = TypeScriptFormat::map(&collected)?;
    let enumerations: Enumerations = Enumerations::resolve(&collected, &types)?;
    let ownership: TypeOwnership<'_> = TypeOwnership::resolve(&types, &enumerations, &IMPORTS)?;
    let mut mirror: GeneratedMirror = GeneratedMirror::default();

    TypeModuleRenderer::new(&types, &ownership, &enumerations).render_all(&constants, &mut mirror)?;

    assert_eq!(EXPORTED_STEPS, 7);
    assert_eq!(EXPORTED_NAME, "steps");
    assert_eq!(EXPORTED_PATTERN, "a *  b");
    assert_eq!(
      (EXPORTED_LIMITS.names, EXPORTED_LIMITS.most_steps),
      (&["steps", "two words"][..], 7)
    );
    assert_eq!(
      mirror.modules["types/xrf-ipc-typescript.ts"],
      "// Auto-generated rust bindings. Do not edit it manually.\n\n\
       /** The limits the test exports, whose type no command carries. */\n\
       export const EXPORTED_LIMITS: ExportedLimits = { mostSteps: 7, names: [\"steps\", \"two words\"] };\n\n\
       /** A name the test exports beside the steps. */\n\
       export const EXPORTED_NAME = \"steps\" as const;\n\n\
       /**\n \
       * A pattern the test exports as written:\n \
       *   its indent and its ` *  ` kept.\n \
       */\n\
       export const EXPORTED_PATTERN = \"a *  b\" as const;\n\n\
       /**\n \
       * Steps a test exports to its crate's module.\n \
       *\n \
       * The second line closes no comment: *\\/\n \
       */\n\
       export const EXPORTED_STEPS: number = 7;\n\n\
       /** Limits a test exports as one value. */\n\
       export type ExportedLimits = {\n\
       \t/** Spellings the test admits. */\n\
       \tnames: string[],\n\
       \tmostSteps: number,\n\
       };\n"
    );

    Ok(())
  }

  #[test]
  fn renders_an_f32_in_its_shortest_form() -> XrfResult {
    let rendered: String = render(&IpcConstant {
      module_path: "xrf_fixture::limits",
      name: "SHARE",
      doc: "",
      value: || IpcConstant::serialize_value(&0.1_f32),
      data_type: |types| IpcConstant::define_type(&0.1_f32, types),
    })?;

    assert_eq!(rendered, "export const SHARE: number = 0.1;\n");

    Ok(())
  }

  #[test]
  fn renders_the_largest_integer_a_javascript_number_holds() -> XrfResult {
    let rendered: String = render(&IpcConstant {
      module_path: "xrf_fixture::limits",
      name: "LARGEST",
      doc: "",
      value: || IpcConstant::serialize_value(&-9_007_199_254_740_991_i64),
      data_type: |types| IpcConstant::define_type(&0_i64, types),
    })?;

    assert_eq!(rendered, "export const LARGEST: number = -9007199254740991;\n");

    Ok(())
  }

  #[test]
  fn refuses_an_integer_a_javascript_number_does_not_hold() {
    let error: String = refusal(&IpcConstant {
      module_path: "xrf_fixture::limits",
      name: "HUGE",
      doc: "",
      value: || IpcConstant::serialize_value(&9_007_199_254_740_992_u64),
      data_type: |types| IpcConstant::define_type(&0_u64, types),
    });

    assert!(
      error.contains("Constant `HUGE` of `xrf_fixture::limits` holds 9007199254740992, an integer a JavaScript"),
      "{error}"
    );
  }

  #[test]
  fn refuses_an_integer_a_javascript_number_does_not_hold_inside_an_array() {
    let error: String = refusal(&IpcConstant {
      module_path: "xrf_fixture::limits",
      name: "NESTED",
      doc: "",
      value: || IpcConstant::serialize_value(&[1_u64, 9_007_199_254_740_992_u64]),
      data_type: |types| IpcConstant::define_type(&[0_u64; 2], types),
    });

    assert!(
      error.contains("Constant `NESTED` of `xrf_fixture::limits` holds 9007199254740992, an integer a JavaScript"),
      "{error}"
    );
  }

  #[test]
  fn renders_an_array_typed_as_its_elements() -> XrfResult {
    let rendered: String = render(&IpcConstant {
      module_path: "xrf_fixture::limits",
      name: "STEPS",
      doc: "",
      value: || IpcConstant::serialize_value(&[1_u32, 2, 3]),
      data_type: |types| IpcConstant::define_type::<[u32]>(&[1, 2, 3], types),
    })?;

    assert_eq!(rendered, "export const STEPS: number[] = [1, 2, 3];\n");

    Ok(())
  }

  #[test]
  fn renders_an_array_of_wide_integers_as_numbers() -> XrfResult {
    let rendered: String = render(&IpcConstant {
      module_path: "xrf_fixture::limits",
      name: "SIZES",
      doc: "",
      value: || IpcConstant::serialize_value(&[1_usize, 2]),
      data_type: |types| IpcConstant::define_type::<[usize]>(&[1, 2], types),
    })?;

    assert_eq!(rendered, "export const SIZES: number[] = [1, 2];\n");

    Ok(())
  }

  #[test]
  fn refuses_a_constant_named_as_a_type_of_another_module() {
    let error: String = refusal(&IpcConstant {
      module_path: "xrf_fixture::limits",
      name: "ExportedLimits",
      doc: "",
      value: || IpcConstant::serialize_value(&EXPORTED_LIMITS),
      data_type: |types| IpcConstant::define_type(&EXPORTED_LIMITS, types),
    });

    assert!(
      error.contains("Constant `ExportedLimits` of xrf-fixture takes the name of a type xrf-ipc-typescript declares"),
      "{error}"
    );
  }

  #[test]
  fn names_a_constant_that_does_not_serialize() {
    let error: String = refusal(&IpcConstant {
      module_path: "xrf_fixture::limits",
      name: "BROKEN",
      doc: "",
      value: || serde_json::from_str("not a value"),
      data_type: |types| IpcConstant::define_type(&0_u32, types),
    });

    assert!(
      error.contains("Constant `BROKEN` of `xrf_fixture::limits` does not serialize"),
      "{error}"
    );
  }
}
