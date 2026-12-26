/// Import specifiers of the generated modules and of the runtime they call.
#[derive(Clone, Debug)]
pub struct MirrorImports {
  root: &'static str,
}

impl MirrorImports {
  /// Creates specifiers under `root`, the mirror's output directory as its modules import it.
  pub const fn new(root: &'static str) -> Self {
    Self { root }
  }

  /// Returns the module of the counted `invoke` that generated commands call.
  pub(crate) fn invoke(&self) -> String {
    format!("{}/invoke", self.root)
  }

  /// Returns the module of `invokeRaw`, which raw command wrappers call.
  pub(crate) fn raw(&self) -> String {
    format!("{}/raw", self.root)
  }

  /// Returns the module of `IBulkCall`, which bulk route wrappers return.
  ///
  /// It names a file, because a package's `#/*` mapping does not resolve a directory's index.
  pub(crate) fn bulk(&self) -> String {
    format!("{}/bulk/bulk-call", self.root)
  }

  /// Returns the module of the helper types for command signatures.
  pub(crate) fn signature(&self) -> String {
    format!("{}/signature", self.root)
  }

  /// Returns the specifier of a types module.
  pub(crate) fn type_module(&self, module: &str) -> String {
    format!("{}/types/{module}", self.root)
  }

  /// Returns the specifier of a command module, such as `levels` or `archives-bulk`.
  pub(crate) fn command_module(&self, module: &str) -> String {
    format!("{}/commands/{module}", self.root)
  }
}

#[cfg(test)]
mod tests {
  use super::MirrorImports;

  #[test]
  fn every_specifier_starts_at_the_root() {
    let imports: MirrorImports = MirrorImports::new("#");

    assert_eq!(imports.invoke(), "#/invoke");
    assert_eq!(imports.raw(), "#/raw");
    assert_eq!(imports.bulk(), "#/bulk/bulk-call");
    assert_eq!(imports.signature(), "#/signature");
    assert_eq!(imports.type_module("xrf-editor-core"), "#/types/xrf-editor-core");
    assert_eq!(imports.command_module("levels-bulk"), "#/commands/levels-bulk");
  }
}
