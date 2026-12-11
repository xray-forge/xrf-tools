//! Where the application writes: its own data, its preferences and caches, and the output tools write by default; and
//! the libraries of its install its compilers are handed.

mod compiler_libraries;
mod editor_directories;

#[cfg(test)]
mod tests;

pub use compiler_libraries::CompilerLibraries;
pub use editor_directories::EditorDirectories;
