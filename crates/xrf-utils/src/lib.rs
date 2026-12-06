#![doc = include_str!("../README.md")]

mod binary;
mod host_path;
mod staging;
mod text;
mod units;
mod written;

pub use crate::binary::{
  ContentGuid, FormatWidth, assert, assert_count_fits, assert_equal, assert_length, assert_not_equal,
  narrow_format_size, new_bounded_vec, new_declared_vec, read_exact_at,
};
pub use crate::host_path::{
  HostDestination, HostFileName, HostLinkPolicy, HostRelativePath, format_path, format_path_or, format_portable_path,
  resolve_absolute_path,
};
pub use crate::staging::StagedFile;
#[cfg(feature = "staging-faults")]
pub use crate::staging::StagingFaults;
pub use crate::text::{
  LineEndings, UrlBase64, XrayEncoding, format_camel_case, natural_cmp, read_engine_integer, vector_from_string,
  vector_from_string_sized, vector_to_string,
};
pub use crate::units::{
  BYTES_PER_GIGABYTE, BYTES_PER_KILOBYTE, BYTES_PER_MEGABYTE, duration_ms, duration_ms_vec, duration_to_millis,
  format_bytes, format_bytes_pair, format_duration, megabytes_to_bytes, optional_duration_ms, wall_clock_millis,
};
pub use crate::written::WrittenFiles;
