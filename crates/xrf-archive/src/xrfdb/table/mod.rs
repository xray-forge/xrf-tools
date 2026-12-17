//! The file list of an `.xrfdb` volume: the sizes of every block, then a row for each entry.

mod xrfdb_table_builder;
mod xrfdb_table_cursor;

pub(super) use xrfdb_table_builder::XrfdbTableBuilder;
pub(super) use xrfdb_table_cursor::XrfdbTableCursor;
