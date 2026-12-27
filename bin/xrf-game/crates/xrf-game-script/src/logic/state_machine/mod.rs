//! State machines: named states with transitions between them, which wait for something and are never polled.

pub(crate) mod declared;
pub(crate) mod run;
pub(crate) mod written;
