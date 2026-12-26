//! File list of an `.xrfdb` volume: the size of every block, then one row per entry.

mod xrfdb_table_builder;
mod xrfdb_table_cursor;

pub(super) use xrfdb_table_builder::XrfdbTableBuilder;
pub(super) use xrfdb_table_cursor::XrfdbTableCursor;
