use crate::tests::layers::module_use::ModuleUse;
use crate::tests::layers::source_file::SourceFile;

/// The order of a crate's top modules.
pub(super) struct ModuleLayers {
  /// Lowest first.
  pub(super) order: &'static [&'static str],
}

impl ModuleLayers {
  /// Lists every use of a module above the user's own, and every module of the order that is gone.
  pub(super) fn list_problems(&self, files: &[SourceFile]) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();

    for file in files {
      let Some(layer) = self.find_layer(file.get_module()) else {
        problems.push(format!(
          "{}: {} has no place in the order: add it.",
          file.path,
          file.get_module()
        ));

        continue;
      };

      problems.extend(
        file
          .uses
          .iter()
          .filter_map(|it| self.find_problem(file, layer, it))
          .map(|problem| format!("{}:{problem}", file.path)),
      );
    }

    problems.extend(self.list_unknown_modules(files));

    problems
  }

  fn find_layer(&self, module: &str) -> Option<usize> {
    self.order.iter().position(|it| *it == module)
  }

  fn find_problem(&self, file: &SourceFile, layer: usize, module_use: &ModuleUse) -> Option<String> {
    let ModuleUse { module, line } = module_use;

    match self.find_layer(module) {
      None if module.is_empty() => Some(format!(
        "{line} hides the module it uses: write each path in full from `crate::`."
      )),
      None => Some(format!("{line} uses {module}, which has no place in the order.")),
      Some(used) if used > layer => Some(format!(
        "{line} uses {module}, a layer above {}: move the code to its layer, or pass in what it needs.",
        file.get_module()
      )),
      Some(_) => None,
    }
  }

  fn list_unknown_modules(&self, files: &[SourceFile]) -> Vec<String> {
    self
      .order
      .iter()
      .filter(|module| !files.iter().any(|it| it.get_module() == **module))
      .map(|module| format!("{module} is in the order, but the crate has no such module: remove it."))
      .collect()
  }
}
