//! Description of a motion bank: its totals, its parts and up to eleven hundred motions.

mod archive_omf_bank;
mod archive_omf_blend;
mod archive_omf_description;
mod archive_omf_mark;
mod archive_omf_mark_interval;
mod archive_omf_motion;
mod archive_omf_part;
mod archive_omf_quantized;
mod archive_omf_target;

pub(crate) use archive_omf_description::ArchiveOmfDescription;
