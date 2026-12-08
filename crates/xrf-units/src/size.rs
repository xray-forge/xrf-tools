/// Bytes in one binary kilobyte.
pub const BYTES_PER_KILOBYTE: u64 = 1024;

/// Bytes in one binary megabyte.
pub const BYTES_PER_MEGABYTE: u64 = 1024 * BYTES_PER_KILOBYTE;

/// Bytes in one binary gigabyte.
pub const BYTES_PER_GIGABYTE: u64 = 1024 * BYTES_PER_MEGABYTE;

/// Unit labels by binary magnitude, matching `BYTE_UNITS` in `@xrf/format` (`packages/xrf-format/src/bytes.ts`).
const BYTE_UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// Convert a megabyte count to bytes, for the sizes that are typed in megabytes but stored in bytes.
#[inline]
pub fn megabytes_to_bytes(megabytes: u64) -> u64 {
  megabytes.saturating_mul(BYTES_PER_MEGABYTE)
}

/// Format a byte count with the largest binary unit it fills: `512 B`, `1.5 KB`, `1.17 GB`.
pub fn format_bytes(bytes: u64) -> String {
  format_bytes_as(bytes, byte_unit_index(bytes))
}

/// Format two byte counts that are meant to be compared, both in the larger value's unit.
pub fn format_bytes_pair(first: u64, second: u64) -> (String, String) {
  let unit_index: usize = byte_unit_index(first.max(second));

  (format_bytes_as(first, unit_index), format_bytes_as(second, unit_index))
}

/// Index into [`BYTE_UNITS`] of the largest binary unit a byte count fills.
fn byte_unit_index(bytes: u64) -> usize {
  let mut index: usize = 0;
  let mut remaining: u64 = bytes;

  while remaining >= BYTES_PER_KILOBYTE && index < BYTE_UNITS.len() - 1 {
    remaining /= BYTES_PER_KILOBYTE;
    index += 1;
  }

  index
}

/// `bytes` in the unit at `unit_index`, rounded as `@xrf/format`'s `Number(value.toFixed(precision))` rounds it: an
/// exact half up, where `{:.N}` would round it to even, and no trailing zeros.
fn format_bytes_as(bytes: u64, unit_index: usize) -> String {
  let unit: &str = BYTE_UNITS[unit_index];

  if unit_index == 0 {
    return format!("{bytes} {unit}");
  }

  // Dividing by a power of two is exact, so a half stays a half for the rounding below.
  let value: f64 = bytes as f64 / (1u64 << (10 * unit_index)) as f64;
  // The precision the UI uses: whole numbers past 100, one decimal past 10, two below that.
  let mut decimals: u32 = if value >= 100.0 {
    0
  } else if value >= 10.0 {
    1
  } else {
    2
  };
  let scale: u64 = 10u64.pow(decimals);
  let scaled: u64 = (value * scale as f64 + 0.5).floor() as u64;
  let whole: u64 = scaled / scale;
  let mut fraction: u64 = scaled % scale;

  while decimals > 0 && fraction.is_multiple_of(10) {
    fraction /= 10;
    decimals -= 1;
  }

  if decimals == 0 {
    format!("{whole} {unit}")
  } else {
    format!("{whole}.{fraction:0width$} {unit}", width = decimals as usize)
  }
}

#[cfg(test)]
mod tests {
  use crate::size::{
    BYTES_PER_GIGABYTE, BYTES_PER_KILOBYTE, BYTES_PER_MEGABYTE, format_bytes, format_bytes_pair, megabytes_to_bytes,
  };

  #[test]
  fn test_constants_are_binary() {
    assert_eq!(BYTES_PER_KILOBYTE, 1024);
    assert_eq!(BYTES_PER_MEGABYTE, 1024 * 1024);
    assert_eq!(BYTES_PER_GIGABYTE, 1024 * 1024 * 1024);
  }

  #[test]
  fn test_megabytes_to_bytes() {
    assert_eq!(megabytes_to_bytes(0), 0);
    assert_eq!(megabytes_to_bytes(1), BYTES_PER_MEGABYTE);
    assert_eq!(megabytes_to_bytes(1900), 1900 * BYTES_PER_MEGABYTE);
    assert_eq!(megabytes_to_bytes(u64::MAX), u64::MAX);
  }

  #[test]
  fn test_format_bytes_matches_the_ui_formatter() {
    // The expectations `@xrf/format`'s own `formatBytes` test pins.
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(1536), "1.5 KB");
    assert_eq!(format_bytes(10 * BYTES_PER_MEGABYTE), "10 MB");
    assert_eq!(format_bytes(1536 * BYTES_PER_MEGABYTE), "1.5 GB");
  }

  #[test]
  fn test_format_bytes_scales_precision_and_drops_trailing_zeros() {
    assert_eq!(format_bytes(512), "512 B");
    assert_eq!(format_bytes(BYTES_PER_KILOBYTE), "1 KB");
    assert_eq!(
      format_bytes(800 * BYTES_PER_MEGABYTE + 100 * BYTES_PER_KILOBYTE),
      "800 MB"
    );
    assert_eq!(format_bytes(BYTES_PER_GIGABYTE + 174 * BYTES_PER_MEGABYTE), "1.17 GB");
    assert_eq!(format_bytes(1536 * BYTES_PER_GIGABYTE), "1.5 TB");
  }

  /// `toFixed` rounds an exact half up where `{:.2}` would round it to even; a binary unit makes halves common.
  #[test]
  fn test_format_bytes_rounds_an_exact_half_up_as_the_ui_does() {
    assert_eq!(format_bytes(1152), "1.13 KB");
    assert_eq!(format_bytes(10_496), "10.3 KB");
    assert_eq!(
      format_bytes(BYTES_PER_MEGABYTE + 5 * BYTES_PER_KILOBYTE + 512),
      "1.01 MB"
    );
  }

  #[test]
  fn test_format_bytes_keeps_a_zero_inside_the_fraction() {
    assert_eq!(format_bytes(1076), "1.05 KB");
    assert_eq!(format_bytes(1034), "1.01 KB");
  }

  #[test]
  fn test_format_bytes_stays_in_terabytes_past_them() {
    assert_eq!(format_bytes(1024 * 1024 * BYTES_PER_GIGABYTE), "1024 TB");
    assert_eq!(format_bytes(u64::MAX), "16777216 TB");
  }

  #[test]
  fn test_format_bytes_pair_shares_the_larger_unit() {
    let (source, written) = format_bytes_pair(BYTES_PER_GIGABYTE + 174 * BYTES_PER_MEGABYTE, 800 * BYTES_PER_MEGABYTE);

    assert_eq!(source, "1.17 GB");
    assert_eq!(written, "0.78 GB");

    let (first, second) = format_bytes_pair(512, 512);

    assert_eq!(first, "512 B");
    assert_eq!(second, "512 B");
  }
}
