/// Seals `CommandAvailabilityMarker`: public in a module no other crate reaches, so only this crate's markers implement
/// it.
pub trait CommandAvailabilitySeal {}
