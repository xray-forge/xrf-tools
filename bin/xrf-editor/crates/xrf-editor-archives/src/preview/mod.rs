//! Preview of one entry of the open subject: a description of a sound or picture, its stored bytes, and a texture
//! decoded into a picture. Entries are read by session and name from the open subject, so nothing is mounted again.

pub(crate) mod commands;
mod descriptor;
pub(crate) mod routes;

pub(crate) use descriptor::{AudioDescriptor, ImageDescriptor};
