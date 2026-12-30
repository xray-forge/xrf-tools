//! Material of a texture: its bump pair, detail texture and lighting model, and what declares them.

mod bump;
mod xray_detail_usage;
mod xray_material_declaration;
mod xray_material_descriptor;
mod xray_material_detail;

pub use bump::{
  XrayBumpFallback, XrayBumpMode, XrayBumpNaming, XrayBumpOutcome, XrayMaterialBump, XrayMaterialBumpInput,
};
pub use xray_detail_usage::XrayDetailUsage;
pub use xray_material_declaration::XrayMaterialDeclaration;
pub use xray_material_descriptor::XrayMaterialDescriptor;
pub use xray_material_detail::XrayMaterialDetail;
