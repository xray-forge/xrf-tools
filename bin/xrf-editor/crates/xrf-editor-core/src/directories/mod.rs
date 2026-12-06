//! Where the application writes: its own data, its preferences and caches, and the output tools write by default.

mod editor_directories;

#[cfg(test)]
mod tests;

pub use editor_directories::EditorDirectories;
