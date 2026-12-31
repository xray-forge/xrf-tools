//! Definitions of sounds as files hold them.

pub(crate) mod sound_definition_fields;
pub(crate) mod sound_definition_tree;
pub(crate) mod sound_definition_writer;
pub(crate) mod sound_definitions;

pub use sound_definition_tree::SoundDefinitionTree;
pub use sound_definition_writer::SoundDefinitionWriter;
pub use sound_definitions::SoundDefinitions;
