//! The command model the console, the bridge and scripts all call: a command's declaration and signature, derived
//! from its arguments' type, its values read from words or JSON, its help, usage and schema written from it, and the
//! typed answer a command may give beside its lines.

pub(crate) mod answer;
pub(crate) mod command_argument;
pub(crate) mod command_arguments;
pub(crate) mod command_availability;
pub(crate) mod command_declaration;
pub(crate) mod command_kind;
pub(crate) mod command_no_arguments;
pub(crate) mod command_presence;
pub(crate) mod command_real_bounds;
pub(crate) mod command_real_end;
pub(crate) mod command_signature;
pub(crate) mod serde_variants;
pub(crate) mod values;
