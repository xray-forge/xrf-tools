//! One extern as the editor shows it: its name and description, where it is declared, and its contract.

pub(crate) mod extern_contract_descriptor;
pub(crate) mod extern_descriptor;
pub(crate) mod extern_parameter_descriptor;
pub(crate) mod extern_return_descriptor;
pub(crate) mod extern_source_descriptor;

pub use crate::project::descriptor::extern_contract_descriptor::ExternContractDescriptor;
pub use crate::project::descriptor::extern_descriptor::ExternDescriptor;
pub use crate::project::descriptor::extern_parameter_descriptor::ExternParameterDescriptor;
pub use crate::project::descriptor::extern_return_descriptor::ExternReturnDescriptor;
pub use crate::project::descriptor::extern_source_descriptor::ExternSourceDescriptor;
