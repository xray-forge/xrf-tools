#![doc = include_str!("../README.md")]

pub(crate) mod declaration;
pub(crate) mod findings;
pub(crate) mod inventory;
pub(crate) mod ltx_root_reader;
pub(crate) mod resolved;
pub(crate) mod schema;
pub(crate) mod structure;
pub(crate) mod text;

#[cfg(test)]
mod tests;

pub use crate::declaration::{
  LtxDeclaration, LtxDeclarationQuery, LtxDeclarationReader, LtxDeclarationSearch, LtxDeclarationStatement,
  LtxSourceLocation, LtxUnreadableConfig,
};
pub use crate::findings::LtxAnchoredFinding;
pub use crate::inventory::{LtxInventory, LtxInventoryFile, LtxInventoryReader, LtxInventoryRole};
pub use crate::ltx_root_reader::LtxRootReader;
pub use crate::resolved::{
  LtxResolvedDiagnostic, LtxResolvedField, LtxResolvedFieldOrigin, LtxResolvedIndex, LtxResolvedIndexEntry,
  LtxResolvedSection,
};
pub use crate::schema::{
  LtxSchemaBinding, LtxSchemaBindingState, LtxSchemaEnumDescription, LtxSchemaFieldDeclaration, LtxSchemaFieldReport,
  LtxSectionSchemaReport,
};
pub use crate::structure::{
  LtxFileStructure, LtxStructureEntry, LtxStructureInclude, LtxStructureParent, LtxStructureParseError,
  LtxStructureSection,
};
pub use crate::text::{LtxFileText, LtxTextReader};
