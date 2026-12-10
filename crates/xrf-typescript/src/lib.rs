#![doc = include_str!("../README.md")]

mod symbol_resolver;
#[cfg(feature = "codegen")]
mod typescript_node_renderer;
mod typescript_source;
mod typescript_type_renderer;

pub use swc_common;
pub use swc_ecma_ast;
#[cfg(feature = "codegen")]
pub use swc_ecma_visit;

pub use crate::symbol_resolver::{
  TypeScriptFunctionParameter, TypeScriptFunctionSignature, TypeScriptObjectProperty, TypeScriptSymbol,
  TypeScriptSymbolResolver,
};
#[cfg(feature = "codegen")]
pub use crate::typescript_node_renderer::TypeScriptNodeRenderer;
pub use crate::typescript_source::TypeScriptSource;
pub use crate::typescript_type_renderer::TypeScriptTypeRenderer;
