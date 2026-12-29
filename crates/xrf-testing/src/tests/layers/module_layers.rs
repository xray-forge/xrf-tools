use crate::tests::layers::layer_exception::LayerException;
use crate::tests::layers::module_use::ModuleUse;
use crate::tests::layers::source_file::SourceFile;

/// The order of a crate's top modules, and the files that still break it.
pub(super) struct ModuleLayers {
  /// Lowest first.
  pub(super) order: &'static [&'static str],
  pub(super) exceptions: &'static [LayerException],
}

impl ModuleLayers {
  /// Lists every use of a module above the user's own, and every entry of the lists that nothing needs any more.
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
    problems.extend(self.list_idle_exceptions(files));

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
      Some(used) if used > layer && !self.is_excepted(file, module) => Some(format!(
        "{line} uses {module}, a layer above {}: move the code to its layer, or pass in what it needs.",
        file.get_module()
      )),
      Some(_) => None,
    }
  }

  fn is_excepted(&self, file: &SourceFile, module: &str) -> bool {
    self
      .exceptions
      .iter()
      .any(|it| it.file == file.path && it.uses.contains(&module))
  }

  fn list_unknown_modules(&self, files: &[SourceFile]) -> Vec<String> {
    self
      .order
      .iter()
      .filter(|module| !files.iter().any(|it| it.get_module() == **module))
      .map(|module| format!("{module} is in the order, but the crate has no such module: remove it."))
      .collect()
  }

  fn list_idle_exceptions(&self, files: &[SourceFile]) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();

    for exception in self.exceptions {
      let file: Option<&SourceFile> = files.iter().find(|it| it.path == exception.file);

      for used in exception.uses {
        if !file.is_some_and(|it| self.is_breaking(it, used)) {
          problems.push(format!(
            "{} no longer needs its exception for {used}: remove it.",
            exception.file
          ));
        }
      }
    }

    problems
  }

  /// Returns whether `file` uses `module` from below it.
  fn is_breaking(&self, file: &SourceFile, module: &str) -> bool {
    self.find_layer(module) > self.find_layer(file.get_module()) && file.uses.iter().any(|it| it.module == module)
  }
}
