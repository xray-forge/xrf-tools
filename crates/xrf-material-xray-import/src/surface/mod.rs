//! Drawing of a surface from its shader name: by its renderer script, or else by its blender in `shaders.xr` and the
//! rules of the blender's class.

mod descriptor;
mod rule;
mod xray_surface_resolver;
mod xray_surface_script;
mod xray_surface_script_file;
mod xray_surface_scripts;

pub use descriptor::{
  XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDetail, XraySurfaceDraw, XraySurfaceEmission,
  XraySurfaceFade, XraySurfaceSampler, XraySurfaceTerrain, XraySurfaceTerrainLayer,
};
pub use xray_surface_resolver::XraySurfaceResolver;
pub(crate) use xray_surface_script::XraySurfaceScript;
pub(crate) use xray_surface_script_file::XraySurfaceScriptFile;
pub(crate) use xray_surface_scripts::XraySurfaceScripts;
