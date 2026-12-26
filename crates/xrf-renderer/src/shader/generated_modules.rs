use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, ShaderBindings, ShaderDeclarations, ShaderType};

/// Modules under `shaders/generated/` as the passes declare them: the structs shaders share with Rust, in declaration
/// order, and each module's bindings, gathered from the parameters of every pass that uses it.
#[derive(Default)]
pub(crate) struct GeneratedModules {
  structs: ShaderDeclarations,
  bindings: Vec<(&'static str, ShaderBindings)>,
}

impl GeneratedModules {
  /// Module that holds the shared structs.
  const STRUCTS: &'static str = "generated/structs";

  /// Import that opens each module of bindings, for the structs of its uniforms.
  const STRUCTS_IMPORT: &'static str = "#import \"generated/structs\"\n\n";

  pub(crate) fn new() -> Self {
    Self::default()
  }

  /// Adds a struct shared with the shaders, and every struct it holds.
  pub(crate) fn declare<T: ShaderType>(&mut self) -> &mut Self {
    self.structs.declare::<T>();
    self
  }

  /// Adds the structs held by the uniforms and storage arrays of `P`.
  pub(crate) fn declare_held<P: PassParameters>(&mut self) -> &mut Self {
    P::declare(&mut self.structs);
    self
  }

  /// Adds the bindings of `P` to `module`, creating the module on first use.
  ///
  /// # Errors
  ///
  /// Returns an error when `P` declares a binding differently from parameters already in `module`.
  pub(crate) fn add<P: PassParameters>(&mut self, module: &'static str) -> XrfResult<&mut Self> {
    let index: usize = match self.bindings.iter().position(|(name, _)| *name == module) {
      Some(index) => index,
      None => {
        self.bindings.push((module, ShaderBindings::new()));
        self.bindings.len() - 1
      }
    };

    self.bindings[index].1.add::<P>()?;

    Ok(self)
  }

  /// Returns the name and WGSL of every module, the structs first.
  pub(crate) fn to_modules(&self) -> Vec<(&'static str, String)> {
    let bindings = self
      .bindings
      .iter()
      .map(|(name, bindings)| (*name, format!("{}{}", Self::STRUCTS_IMPORT, bindings.to_wgsl())));

    std::iter::once((Self::STRUCTS, self.structs.to_wgsl()))
      .chain(bindings)
      .collect()
  }
}
