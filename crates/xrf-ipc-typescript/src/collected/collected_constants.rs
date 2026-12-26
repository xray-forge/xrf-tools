use specta::Types;
use specta::datatype::DataType;
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_ipc::IpcConstant;

use crate::render::TypeOwnership;

/// Constants marked `#[xrf_ipc::constant]`, grouped by bindings module, each with its type.
pub(crate) struct CollectedConstants {
  /// Constants by module, sorted by name.
  modules: BTreeMap<String, Vec<(&'static IpcConstant, DataType)>>,
}

impl CollectedConstants {
  /// Collects every constant linked into the binary and registers their types, with the types those reference, into
  /// `types`.
  ///
  /// # Errors
  ///
  /// Returns an error for a constant declared outside the workspace, or for two constants of one name in a module.
  pub(crate) fn collect(types: &mut Types) -> XrfResult<Self> {
    Self::of(IpcConstant::list(), types)
  }

  /// Collects the given constants instead of every registered one.
  fn of(constants: impl IntoIterator<Item = &'static IpcConstant>, types: &mut Types) -> XrfResult<Self> {
    let mut modules: BTreeMap<String, Vec<(&IpcConstant, DataType)>> = BTreeMap::new();

    for constant in constants {
      let module: String = TypeOwnership::find_module(constant.module_path).ok_or_else(|| {
        XrfError::invalid(format!(
          "Constant `{}` is declared in `{}`, outside the workspace, and has no module to live in",
          constant.name, constant.module_path
        ))
      })?;

      modules
        .entry(module)
        .or_default()
        .push((constant, (constant.data_type)(types)));
    }

    for (module, constants) in &mut modules {
      constants.sort_by_key(|(constant, _)| constant.name);

      for pair in constants.windows(2) {
        if let [(first, _), (second, _)] = pair
          && first.name == second.name
        {
          return Err(XrfError::invalid(format!(
            "Constant `{}` is exported twice into {module}, from `{}` and `{}`",
            first.name, first.module_path, second.module_path
          )));
        }
      }
    }

    Ok(Self { modules })
  }

  /// Returns every module that holds a constant.
  pub(crate) fn modules(&self) -> impl Iterator<Item = &String> {
    self.modules.keys()
  }

  /// Returns the constants of `module` with their types, sorted by name.
  pub(crate) fn of_module(&self, module: &str) -> impl Iterator<Item = (&'static IpcConstant, &DataType)> {
    self
      .modules
      .get(module)
      .into_iter()
      .flatten()
      .map(|(constant, data_type)| (*constant, data_type))
  }
}

#[cfg(test)]
mod tests {
  use specta::Types;
  use xrf_ipc::IpcConstant;

  use super::CollectedConstants;

  static FIRST: IpcConstant = IpcConstant {
    module_path: "xrf_fixture::limits",
    name: "LIMIT",
    doc: "",
    value: || IpcConstant::serialize_value(&1_u32),
    data_type: |types| IpcConstant::define_type(&1_u32, types),
  };

  static SECOND: IpcConstant = IpcConstant {
    module_path: "xrf_fixture::other",
    name: "LIMIT",
    doc: "",
    value: || IpcConstant::serialize_value(&2_u32),
    data_type: |types| IpcConstant::define_type(&2_u32, types),
  };

  #[test]
  fn refuses_two_constants_of_one_name_in_one_module() {
    let error: String = CollectedConstants::of([&FIRST, &SECOND], &mut Types::default())
      .err()
      .map(|error| error.to_string())
      .unwrap_or_default();

    assert!(
      error.contains("Constant `LIMIT` is exported twice into xrf-fixture"),
      "{error}"
    );
  }
}
