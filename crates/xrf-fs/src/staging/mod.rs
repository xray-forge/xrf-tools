//! Publishing a file so its destination holds the previous content or the new one, never a mixture.

mod drive_flush;
mod staged_batch;
mod staged_file;
#[cfg(feature = "staging-faults")]
mod staging_faults;
mod temporary_directory;

#[cfg(test)]
mod tests;

pub(crate) use drive_flush::DriveFlush;
pub use staged_batch::StagedBatch;
pub use staged_file::StagedFile;
#[cfg(feature = "staging-faults")]
pub use staging_faults::StagingFaults;
pub use temporary_directory::TemporaryDirectory;
