//! Payloads of an `.xrfdb` volume: encoded first, then placed in the volume.

mod xrfdb_encoder;
mod xrfdb_payload;
mod xrfdb_payload_location;

pub use xrfdb_encoder::XrfdbEncoder;
pub use xrfdb_payload::XrfdbPayload;
pub use xrfdb_payload_location::XrfdbPayloadLocation;
