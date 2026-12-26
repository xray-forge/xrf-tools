/// Address space a shared struct is bound in, which decides its layout rules.
///
/// Uniform buffers require a sixteen-byte array stride and struct alignment that storage buffers do not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderAddressSpace {
  Uniform,
  Storage,
}

impl ShaderAddressSpace {
  pub fn get_wgsl(self) -> &'static str {
    match self {
      Self::Uniform => "uniform",
      Self::Storage => "storage, read",
    }
  }
}
