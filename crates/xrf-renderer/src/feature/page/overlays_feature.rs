use xrf_math::glam::Vec3;
use xrf_renderer_contract::{RenderOverlay, RenderOverlaySegment, RenderSelection, RenderSelectionTarget};

use crate::feature::view::view_feature::ViewFeature;
use crate::frame::frame_encoder::FrameEncoder;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::page::level_overlays::LevelOverlays;
use crate::scene::static_scene::draw::static_selection::StaticSelection;
use crate::scene::static_scene::item::object::static_object_box::StaticObjectBox;

/// Overlays a view draws over its frame, including the box of a selected spawned object, and its selection resolved
/// against the scene.
#[derive(Default)]
pub(crate) struct OverlaysFeature {
  overlays: Option<LevelOverlays>,
  /// Selection box the overlays were built with, compared to rebuild them when it moves or appears.
  overlays_box: Option<RenderOverlay>,
  /// Resolved selection, with the target and the scene contents it was resolved for.
  selection: Option<(RenderSelectionTarget, usize, Option<StaticSelection>)>,
  /// Outline colour of this frame's selection, `None` when nothing is selected or resolved.
  selection_color: Option<[f32; 3]>,
}

impl OverlaysFeature {
  /// Rebuilds the overlays when the page's overlays or the selection's box changed. The box is drawn after the page's.
  pub(crate) fn set(
    &mut self,
    scene: &LevelScene,
    device: &wgpu::Device,
    overlays: &[RenderOverlay],
    version: u64,
    selection: Option<&RenderSelection>,
  ) {
    let boxed: Option<RenderOverlay> = selection.and_then(|selection| match selection.target {
      RenderSelectionTarget::Spawn { object } => scene
        .statics
        .get_object_box(object)
        .map(|object_box| Self::outline_box(object_box, selection.color)),
      RenderSelectionTarget::Surface { .. } => None,
    });

    if self.overlays.as_ref().is_none_or(|it| it.version != version) || self.overlays_box != boxed {
      let all: Vec<RenderOverlay> = overlays.iter().cloned().chain(boxed.clone()).collect();

      self.overlays = Some(LevelOverlays::new(device, &all, version));
      self.overlays_box = boxed;
    }
  }

  /// Updates the skeleton overlays from the scene.
  pub(crate) fn follow_skeletons(&mut self, scene: &LevelScene, device: &wgpu::Device, encoder: &mut FrameEncoder) {
    if let Some(overlays) = self.overlays.as_mut().filter(|it| it.skeleton.is_some()) {
      overlays.set_skeleton(device, encoder, &scene.skeleton_segments);
    }
  }

  /// Resolves the selection against the scene, again only when the target or the scene changed.
  ///
  /// Returns `None` when nothing is selected or the selected object is not in the scene yet.
  pub(crate) fn resolve_selection(
    &mut self,
    scene: &LevelScene,
    selection: Option<&RenderSelection>,
  ) -> Option<&StaticSelection> {
    self.selection_color = None;

    let selection: &RenderSelection = selection?;
    let contents: usize = scene.statics.get_contents();

    if self
      .selection
      .as_ref()
      .is_none_or(|(target, at, _)| *target != selection.target || *at != contents)
    {
      self.selection = Some((
        selection.target,
        contents,
        scene.statics.resolve_selection(&selection.target),
      ));
    }

    let resolved: &StaticSelection = self.selection.as_ref()?.2.as_ref()?;

    self.selection_color = Some(selection.color);

    Some(resolved)
  }

  /// Returns the outline colour of this frame's selection, or `None` when nothing is selected or resolved.
  pub(crate) fn get_selection_color(&self) -> Option<[f32; 3]> {
    self.selection_color
  }

  /// Returns the overlays, or `None` before they are built.
  pub(crate) fn get_overlays(&self) -> Option<&LevelOverlays> {
    self.overlays.as_ref()
  }

  /// Line width of a selected object's box, in CSS pixels.
  const BOX_WIDTH: f32 = 1.0;

  /// Returns the twelve edges of a box as lines in one colour, visible through what is in front.
  fn outline_box(object_box: StaticObjectBox, color: [f32; 3]) -> RenderOverlay {
    let segments: Vec<RenderOverlaySegment> = object_box
      .to_edges()
      .map(|[from, to]: [Vec3; 2]| RenderOverlaySegment {
        ends: [from.to_array(), to.to_array()],
        colors: [color; 2],
      })
      .collect();

    RenderOverlay::Lines {
      segments,
      width: Self::BOX_WIDTH,
      is_depth_tested: false,
    }
  }
}

impl ViewFeature for OverlaysFeature {}
