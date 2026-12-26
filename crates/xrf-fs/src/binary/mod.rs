//! Reads a file at an offset, whatever its cursor says.

mod positional_read;

pub use positional_read::read_exact_at;
