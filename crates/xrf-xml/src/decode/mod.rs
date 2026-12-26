//! Steps taken on XML bytes before they are text: finding the declared encoding and splicing `#include` lines.

pub(crate) mod xml_encoding;
pub(crate) mod xml_includes;

pub use crate::decode::xml_encoding::XmlEncoding;
pub use crate::decode::xml_includes::XmlIncludes;
