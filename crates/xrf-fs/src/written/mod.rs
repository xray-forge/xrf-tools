//! Files a run writes into a directory, and the rule for replacing them.

mod generated_file;
mod generated_file_drift;
mod generated_files;
mod generated_files_write;
mod written_files;

#[cfg(test)]
mod tests;

pub use generated_file::GeneratedFile;
pub use generated_file_drift::GeneratedFileDrift;
pub use generated_files::GeneratedFiles;
pub use generated_files_write::GeneratedFilesWrite;
pub use written_files::WrittenFiles;
