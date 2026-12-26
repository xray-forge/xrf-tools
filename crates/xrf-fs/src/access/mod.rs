//! Opens a file by its path, or reads one whole, with an error that names the file.

mod file_access;

#[cfg(test)]
mod tests;

pub use file_access::{open_file, read_file};
