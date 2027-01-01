//! Material of every surface but terrain and water, and its parts.

mod material_detail;
mod material_fade;
mod material_normal_map;
mod material_parallax;
mod material_reflection;
mod standard_material;

pub use material_detail::MaterialDetail;
pub use material_fade::MaterialFade;
pub use material_normal_map::MaterialNormalMap;
pub use material_parallax::MaterialParallax;
pub use material_reflection::MaterialReflection;
pub use standard_material::StandardMaterial;
