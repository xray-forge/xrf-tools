//! Files a run writes into a directory, and the rule for replacing them.

mod written_files;

#[cfg(test)]
mod tests;

pub use written_files::WrittenFiles;
