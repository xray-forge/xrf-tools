//! Reading a manifest from a declarations tree: choosing the sources, parsing their top-level `extern(...)` calls, and
//! checking the names for conflicts.

pub(crate) mod declaration;
pub(crate) mod declaration_file;
pub(crate) mod declaration_tree;
pub(crate) mod extern_manifest_parser;
pub(crate) mod extern_source_location;
pub(crate) mod parsed_extern;
pub(crate) mod parsed_extern_manifest;

#[cfg(test)]
mod tests;

pub use crate::parse::extern_manifest_parser::ExternManifestParser;
pub use crate::parse::extern_source_location::ExternSourceLocation;
pub use crate::parse::parsed_extern::ParsedExtern;
pub use crate::parse::parsed_extern_manifest::ParsedExternManifest;
