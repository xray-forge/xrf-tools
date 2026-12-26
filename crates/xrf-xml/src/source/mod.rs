//! Element tree with the source text its ranges address, and the tolerant parse behind it.

pub(crate) mod xml_element_span;
pub(crate) mod xml_repair;
pub(crate) mod xml_source_document;
pub(crate) mod xml_unescape;

pub use crate::source::xml_element_span::XmlElementSpan;
pub use crate::source::xml_source_document::XmlSourceDocument;
