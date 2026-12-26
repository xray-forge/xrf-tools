use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};

use crate::param::pass_parameters::PassParameters;

/// Binding declarations of one WGSL module, gathered from the parameters of every pass that uses it.
///
/// Each binding is declared once, in group and binding order. Passes sharing a module either number their bindings
/// apart or declare a shared one identically.
#[derive(Default)]
pub struct ShaderBindings {
  declarations: BTreeMap<(u32, u32), String>,
  enables: BTreeSet<&'static str>,
}

impl ShaderBindings {
  pub fn new() -> Self {
    Self::default()
  }

  /// Adds the bindings of `P`.
  ///
  /// # Errors
  ///
  /// Returns an error, adding nothing, when `P` declares a binding differently from earlier parameters, or its WGSL
  /// lines do not number one per binding.
  pub fn add<P: PassParameters>(&mut self) -> XrfResult<&mut Self> {
    let lines: Vec<String> = P::list_wgsl_bindings();
    let indices: Vec<u32> = P::list_binding_indices();

    if lines.len() != indices.len() {
      return Err(XrfError::invalid(format!(
        "'{}' declares {} WGSL bindings for {} bindings",
        P::LAYOUT_KEY,
        lines.len(),
        indices.len()
      )));
    }

    for (index, line) in indices.iter().zip(&lines) {
      if let Some(declared) = self.declarations.get(&(P::GROUP, *index))
        && declared != line
      {
        return Err(XrfError::invalid(format!(
          "'{}' declares '{line}' where another pass declares '{declared}'",
          P::LAYOUT_KEY
        )));
      }
    }

    self.enables.extend(P::list_enables());

    for (index, line) in indices.into_iter().zip(lines) {
      self.declarations.entry((P::GROUP, index)).or_insert(line);
    }

    Ok(self)
  }

  /// Returns the `enable` lines the bindings need, then the bindings.
  pub fn to_wgsl(&self) -> String {
    let enables = self.enables.iter().map(|name| format!("enable {name};\n"));
    let declarations = self.declarations.values().map(|line| format!("{line}\n"));

    enables.chain(declarations).collect()
  }
}
