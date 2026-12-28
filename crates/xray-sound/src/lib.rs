#![doc = include_str!("../README.md")]

pub(crate) mod environment;
pub(crate) mod parameters;
pub(crate) mod sound_file;
pub(crate) mod sound_metadata;

#[cfg(test)]
mod tests;

pub use crate::environment::eax_environment::EaxEnvironment;
pub use crate::environment::sound_environment::SoundEnvironment;
pub use crate::environment::sound_environment_file::SoundEnvironmentFile;
pub use crate::parameters::xray_sound_comment_version::XraySoundCommentVersion;
pub use crate::parameters::xray_sound_game_type::XraySoundGameType;
pub use crate::parameters::xray_sound_parameters::XraySoundParameters;
pub use crate::sound_file::SoundFile;
pub use crate::sound_metadata::SoundMetadata;
