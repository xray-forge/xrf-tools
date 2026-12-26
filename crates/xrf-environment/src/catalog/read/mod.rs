//! The read that fills a catalog: it resolves each config, reads each section by its key table, then checks the names
//! the sections write.

pub(crate) mod environment_config;
pub(crate) mod environment_definitions;
pub(crate) mod environment_named;
pub(crate) mod environment_read_pass;
pub(crate) mod environment_read_pass_definitions;
pub(crate) mod environment_read_pass_references;
