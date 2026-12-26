//! In-memory directory of the files a packed file unpacks into.

#[cfg(test)]
mod tests;
mod unpacked_directory;

pub use crate::unpacked::unpacked_directory::UnpackedDirectory;
