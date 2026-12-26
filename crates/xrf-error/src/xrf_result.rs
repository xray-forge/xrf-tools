use crate::xrf_error::XrfError;

/// Result of every XRF reader, writer and command; `XrfResult` alone is `Result<(), XrfError>`.
pub type XrfResult<T = ()> = Result<T, XrfError>;
