//! Formatting of configs, and checks of whether they are formatted.

pub(crate) mod ltx_files_formatter;
pub(crate) mod ltx_format_failures;
pub(crate) mod ltx_format_options;
pub(crate) mod ltx_project_format;
pub(crate) mod ltx_project_format_result;

pub use crate::project::format::ltx_files_formatter::LtxFilesFormatter;
pub use crate::project::format::ltx_format_options::LtxFormatOptions;
pub use crate::project::format::ltx_project_format_result::LtxProjectFormatResult;
