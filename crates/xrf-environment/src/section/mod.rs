//! One config section as authored: its key table, its values with their origins, and the problems found in it.

pub(crate) mod environment_origin;
pub(crate) mod environment_section;
pub(crate) mod environment_section_reader;
pub(crate) mod finding;
pub(crate) mod key;

pub use crate::section::environment_origin::EnvironmentOrigin;
pub use crate::section::environment_section::EnvironmentSection;
pub(crate) use crate::section::environment_section_reader::EnvironmentSectionReader;
