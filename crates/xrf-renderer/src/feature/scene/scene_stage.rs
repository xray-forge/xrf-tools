use xrf_renderer_contract::{CameraView, RenderViewOptions};
use xrf_renderer_core::{GraphDeclaration, GraphTexture};

use crate::feature::scene::ai_map::ai_map_level::AiMapLevel;
use crate::feature::scene::ai_map::ai_map_view::AiMapView;
use crate::feature::scene::calibration::calibration_feature::CalibrationFeature;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_units::view_units;

/// Units of a scene that one view alone draws: the calibration props and the AI map's debug views.
#[derive(Default)]
pub(crate) struct SceneStage {
  calibration: CalibrationFeature,
  ai_map: AiMapView,
}

impl SceneStage {
  /// Prepares this frame's units from `options` and `camera`.
  pub(crate) fn prepare(&mut self, options: &RenderViewOptions, camera: &CameraView) {
    self.calibration.prepare(options, camera);
    self.ai_map.prepare(options);
  }

  /// Draws the calibration props into the G-buffer over the static scene, while they are shown.
  pub(crate) fn add_passes<'a>(
    &self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
  ) {
    self.calibration.add_passes(
      GraphDeclaration::new(graph, bindings, runtime),
      record.passes,
      record.view,
      record.handles,
    );
  }

  /// Writes the AI map's debug view of `level` over `light`, while the view shows one.
  pub(crate) fn add_ai_map<'a>(
    &self,
    declaration: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    level: Option<&'a AiMapLevel>,
    light: GraphTexture,
  ) {
    self.ai_map.add_node_field(declaration, record, level, light);
  }
}

view_units!(SceneStage { calibration, ai_map });
