//! String table XML: decoding, reading and in-place editing of one file, without knowledge of project layouts.

pub(crate) mod decoded_translation;
pub(crate) mod translation_identity;
pub(crate) mod translation_line_limit;
pub(crate) mod translation_overlong_line;
pub(crate) mod translation_table_entry;
pub(crate) mod translation_xml_reader;
pub(crate) mod translation_xml_writer;
pub(crate) mod xml_layout;

#[cfg(test)]
mod tests;
