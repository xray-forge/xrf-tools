//! Opening a file by its path, and reading one whole, with an error that names the file and keeps why it failed.

mod file_access;

#[cfg(test)]
mod tests;

pub use file_access::{open_file, read_file};
