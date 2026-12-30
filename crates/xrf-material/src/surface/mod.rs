//! Drawing of a surface: its draw mode, what it binds, and the shader that declares them.

mod binding;
mod xray_surface_declaration;
mod xray_surface_descriptor;
mod xray_surface_draw;
mod xray_surface_emission;
mod xray_surface_fade;

pub use binding::{XraySurfaceDetail, XraySurfaceSampler, XraySurfaceTerrain, XraySurfaceTerrainLayer};
pub use xray_surface_declaration::XraySurfaceDeclaration;
pub use xray_surface_descriptor::XraySurfaceDescriptor;
pub use xray_surface_draw::XraySurfaceDraw;
pub use xray_surface_emission::XraySurfaceEmission;
pub use xray_surface_fade::XraySurfaceFade;
