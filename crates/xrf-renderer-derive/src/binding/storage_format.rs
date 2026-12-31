use proc_macro2::Ident;

/// Format of a storage texture: its `wgpu::TextureFormat` variant and its WGSL texel format.
pub(crate) struct StorageFormat {
  pub variant: Ident,
  pub wgsl: &'static str,
}

impl StorageFormat {
  /// Storage texture formats a parameter may use: the attribute's word, the wgpu variant and the WGSL texel format.
  pub(super) const ALL: &[(&str, &str, &str)] = &[
    ("rgba8unorm", "Rgba8Unorm", "rgba8unorm"),
    ("rgba16float", "Rgba16Float", "rgba16float"),
    ("rgba32float", "Rgba32Float", "rgba32float"),
    ("rg32float", "Rg32Float", "rg32float"),
    ("r32float", "R32Float", "r32float"),
    ("r32uint", "R32Uint", "r32uint"),
    ("r32sint", "R32Sint", "r32sint"),
    ("rgba32uint", "Rgba32Uint", "rgba32uint"),
  ];
}
