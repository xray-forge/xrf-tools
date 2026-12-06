//! A sequence's sound: frames teed off the live scene, played on the sequence's clock and written beside its frames.

mod sequence_sound;
mod sequence_sound_chunk;
mod sequence_sound_outcome;

pub(crate) use sequence_sound::SequenceSound;
pub(crate) use sequence_sound_chunk::SequenceSoundChunk;
pub(crate) use sequence_sound_outcome::SequenceSoundOutcome;
