#![doc = include_str!("../README.md")]

mod clock;
mod duration;
mod size;

#[cfg(test)]
mod tests;

pub use crate::clock::wall_clock_millis;
pub use crate::duration::{duration_ms, duration_ms_vec, duration_to_millis, format_duration, optional_duration_ms};
pub use crate::size::{
  BYTES_PER_GIGABYTE, BYTES_PER_KILOBYTE, BYTES_PER_MEGABYTE, format_bytes, format_bytes_pair, megabytes_to_bytes,
};
