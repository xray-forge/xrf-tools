//! Files read by their path below a root, from directories or from wherever a reader's owner keeps them.

mod directory_source;
mod file_source;

#[cfg(test)]
mod tests;

pub use directory_source::DirectorySource;
pub use file_source::FileSource;
