//! Text descriptions of entries the viewer cannot draw, with one describer per format.
//!
//! A describer reads through [`ArchiveDescribeSource`], so it does not depend on the kind of the open subject.

mod animation;
mod anm;
mod chunks;
pub(crate) mod commands;
mod description;
mod detail;
mod efd;
mod gamemtl;
mod level;
mod light_anim;
mod omf;
mod particles;
mod ppe;
mod shader_compiler;
mod shaders;
mod sound;
mod source;
mod spawn;
#[cfg(test)]
mod tests;
mod thm;

pub(crate) use description::ArchiveFileDescription;
pub(crate) use source::ArchiveDescribeSource;
