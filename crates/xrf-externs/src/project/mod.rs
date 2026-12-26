//! Declarations tree as the editor shows it: a serializable descriptor per extern, the manifest, and each declaration's
//! source text.

pub(crate) mod descriptor;
pub(crate) mod extern_source_content;
pub(crate) mod externs_project;

#[cfg(test)]
mod tests;

pub use crate::project::descriptor::{
  ExternContractDescriptor, ExternDescriptor, ExternParameterDescriptor, ExternReturnDescriptor, ExternSourceDescriptor,
};
pub use crate::project::extern_source_content::ExternSourceContent;
pub use crate::project::externs_project::ExternsProject;
