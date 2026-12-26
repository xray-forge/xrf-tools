//! Search for where a section or field is written, across every config of a project.

pub(crate) mod ltx_declaration;
pub(crate) mod ltx_declaration_query;
pub(crate) mod ltx_declaration_reader;
pub(crate) mod ltx_declaration_search;
pub(crate) mod ltx_declaration_statement;
pub(crate) mod ltx_source_location;
pub(crate) mod ltx_source_locator;
pub(crate) mod ltx_unreadable_config;

pub use crate::declaration::ltx_declaration::LtxDeclaration;
pub use crate::declaration::ltx_declaration_query::LtxDeclarationQuery;
pub use crate::declaration::ltx_declaration_reader::LtxDeclarationReader;
pub use crate::declaration::ltx_declaration_search::LtxDeclarationSearch;
pub use crate::declaration::ltx_declaration_statement::LtxDeclarationStatement;
pub use crate::declaration::ltx_source_location::LtxSourceLocation;
pub(crate) use crate::declaration::ltx_source_locator::LtxSourceLocator;
pub use crate::declaration::ltx_unreadable_config::LtxUnreadableConfig;
