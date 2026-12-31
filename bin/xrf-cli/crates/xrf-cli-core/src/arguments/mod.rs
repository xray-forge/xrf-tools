//! Argument groups commands share, each a type that declares its flags (`declare`) and reads them back (`of`), and
//! [`ArgumentChoice`], a named value of a flag.

mod argument_choice;
mod edit_force_argument;
mod engine_target_argument;
mod further_roots_argument;
mod input_argument;
mod jobs_argument;
mod link_policy_argument;
mod ltx_dialect_argument;
mod optional_argument;
mod reporting_arguments;
#[cfg(test)]
mod tests;
mod xray_roots_arguments;

pub use argument_choice::ArgumentChoice;
pub use edit_force_argument::EditForceArgument;
pub use engine_target_argument::EngineTargetArgument;
pub use further_roots_argument::FurtherRootsArgument;
pub use input_argument::InputArgument;
pub use jobs_argument::JobsArgument;
pub use link_policy_argument::LinkPolicyArgument;
pub use ltx_dialect_argument::LtxDialectArgument;
pub(crate) use optional_argument::OptionalArgument;
pub use reporting_arguments::ReportingArguments;
pub use xray_roots_arguments::XrayRootsArguments;
