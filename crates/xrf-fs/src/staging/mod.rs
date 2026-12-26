//! Publishes files so that a destination holds its previous content or the new one, never a mixture.

mod drive_flush;
mod staged_batch;
mod staged_directory;
mod staged_file;
mod staged_tree;
#[cfg(feature = "staging-faults")]
mod staging_faults;

#[cfg(test)]
mod tests;

pub(crate) use drive_flush::DriveFlush;
pub use staged_batch::StagedBatch;
pub(crate) use staged_directory::StagedDirectory;
pub use staged_file::StagedFile;
pub use staged_tree::StagedTree;
#[cfg(feature = "staging-faults")]
pub use staging_faults::StagingFaults;
