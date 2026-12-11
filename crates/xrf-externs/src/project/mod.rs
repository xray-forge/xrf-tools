//! The editor's view of a declarations tree: every extern projected into a serializable descriptor, with the
//! manifest it came from and a way to read a declaration's source back.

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
