//! An entry's payload on its way into an `.xrfdb` volume: encoded apart from where it lands, then located there.

mod xrfdb_encoder;
mod xrfdb_payload;
mod xrfdb_payload_location;

pub use xrfdb_encoder::XrfdbEncoder;
pub use xrfdb_payload::XrfdbPayload;
pub use xrfdb_payload_location::XrfdbPayloadLocation;
