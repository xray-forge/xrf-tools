use std::path::Path;

/// Optional native libraries: the DXC library for D3D12 shaders (FXC is used without it), and the directory of the DLSS
/// runtime library.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct GpuLibraries<'a> {
  pub dxc: Option<&'a Path>,
  pub dlss: Option<&'a Path>,
}
