//! Text as the workspace reads and writes it: encodings, line endings, natural order and small value lists.

mod line_endings;
mod natural_order;
mod strings;
mod url_base64;
mod xray_encoding;

pub use line_endings::LineEndings;
pub use natural_order::natural_cmp;
pub use strings::{
  format_camel_case, read_engine_integer, vector_from_string, vector_from_string_sized, vector_to_string,
};
pub use url_base64::UrlBase64;
pub use xray_encoding::XrayEncoding;
