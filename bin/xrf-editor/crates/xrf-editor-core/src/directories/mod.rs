//! Directories the application writes to, and the compiler libraries of its install.

mod compiler_libraries;
mod editor_directories;

#[cfg(test)]
mod tests;

pub use compiler_libraries::CompilerLibraries;
pub use editor_directories::EditorDirectories;
