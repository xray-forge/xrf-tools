#![doc = include_str!("../README.md")]

mod compiler_table;
mod library;
mod script;
mod source;

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

#[cfg(test)]
mod tests;

pub use crate::compiler_table::{ShaderCompilerFile, ShaderCompilerShader};
pub use crate::library::{
  ShaderBlender, ShaderBlenderClass, ShaderBlenderProperty, ShaderBlenderPropertyKind, ShaderBlenderPropertyValue,
  ShaderBlenderToken, ShaderLibraryFile,
};
pub use crate::script::{
  XrayShaderBlendFactor, XrayShaderPass, XrayShaderPassState, XrayShaderSampler, XrayShaderSamplerTexture,
  XrayShaderScript,
};
pub use crate::source::{
  ShaderRenderer, XrayShader, XrayShaderCompiler, XrayShaderImport, XrayShaderLoadError, XrayShaderPlaceholderCompiler,
  XrayShaderSourceLoader,
};
