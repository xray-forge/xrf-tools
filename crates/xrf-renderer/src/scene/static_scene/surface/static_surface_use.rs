use xrf_material::XraySurfaceDescriptor;
use xrf_renderer_contract::VertexLayout;
use xrf_visual::SectorSurface;

use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;
use crate::scene::static_scene::surface::build::static_surface_builder::StaticSurfaceBuilder;
use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::static_scene::surface::static_surface_pass::StaticSurfacePass;

/// Use of a surface in drawing: its row, class, material type and surface passes, one bit each.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticSurfaceUse {
  /// Row in the scene's surfaces, or its number in a sector still being built (`StaticSectorRecords`).
  pub surface: u32,
  pub class: StaticClass,
  pub material_type: StaticMaterialType,
  /// Whether it ignores the wind (`StaticSurface::IS_STILL`).
  pub is_still: bool,
  pub passes: u32,
}

impl StaticSurfaceUse {
  /// Returns the use of a surface with the row `flags`.
  pub(crate) fn new(surface: u32, class: StaticClass, material_type: StaticMaterialType, flags: u32) -> Self {
    Self {
      surface,
      class,
      material_type,
      is_still: flags & StaticSurface::IS_STILL != 0,
      passes: StaticSurfacePass::mask_of(flags),
    }
  }

  /// Returns the use of a shader table entry's surface as `StaticSurfaces::resolve` would, without requesting its
  /// textures; `None` for a surface that is never drawn.
  pub(crate) fn plan(surface: u32, asked: &SectorSurface, descriptor: Option<&XraySurfaceDescriptor>) -> Option<Self> {
    if descriptor.is_some_and(StaticSurfaceBuilder::is_water) {
      return Some(Self::new(surface, StaticClass::Water, StaticMaterialType::Standard, 0));
    }

    StaticSurfaceBuilder::plan(asked, descriptor)
      .map(|plan| Self::new(surface, plan.class, plan.material_type, plan.flags))
  }

  /// Returns whether the wind sways it on a mesh of `layout`.
  ///
  /// A tree that stands still is another model stored as a tree, such as a vehicle or a wreck.
  pub(crate) fn is_swaying(&self, layout: VertexLayout) -> bool {
    layout == VertexLayout::Tree && !self.is_still
  }

  /// Returns the batch it is drawn in on a mesh of `layout`.
  ///
  /// A cut-out surface on a swaying tree is always foliage, since a leaf is never marched by height.
  pub(crate) fn get_batch(&self, layout: VertexLayout) -> StaticBatch {
    let is_swaying: bool = self.is_swaying(layout);
    let material_type: StaticMaterialType = if is_swaying && self.class == StaticClass::CutOut {
      StaticMaterialType::Foliage
    } else {
      self.material_type
    };

    StaticBatch::new(layout, self.class, material_type).with_sway(is_swaying)
  }
}
