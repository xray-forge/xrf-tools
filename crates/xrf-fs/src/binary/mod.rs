//! Reading a file at an offset without moving its cursor.

mod positional_read;

pub use positional_read::read_exact_at;
