#![doc = include_str!("../README.md")]

pub(crate) mod sound_header;
pub(crate) mod sound_source;
pub(crate) mod vorbis;
pub(crate) mod wave;

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

#[cfg(test)]
mod tests;

pub use crate::sound_header::SoundHeader;
pub use crate::sound_source::SoundSource;
pub use crate::vorbis::vorbis_decoder::VorbisDecoder;
pub use crate::vorbis::vorbis_file::VorbisFile;
pub use crate::wave::wave_decoder::WaveDecoder;
