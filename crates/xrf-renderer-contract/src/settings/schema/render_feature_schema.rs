use std::collections::BTreeMap;

use crate::settings::render_settings::RenderSettings;
use crate::settings::schema::render_setting_node::RenderSettingNode;
use crate::settings::schema::render_setting_schema::RenderSettingSchema;
use crate::view::output::render_view_output::RenderViewOutput;
use crate::view::render_view_features::RenderViewFeatures;

/// Every setting a tool chooses its viewports' features by, what it takes and between which bounds: the view's
/// features the settings set, the output's upscaling, and the settings a preset chooses of those every viewport shares
/// (`RenderSettings::describe_preset`), never the device's.
#[xrf_ipc::constant]
pub(crate) fn render_feature_schema() -> RenderSettingNode {
  let mut group: BTreeMap<String, RenderSettingNode> = BTreeMap::new();

  for part in [RenderViewFeatures::describe(), RenderViewOutput::describe()] {
    let RenderSettingNode::Group(settings) = part else {
      unreachable!("a struct describes a group");
    };

    group.extend(settings);
  }

  group.extend(RenderSettings::describe_preset());

  RenderSettingNode::Group(group)
}

/// Each feature as a view draws it until the settings set it: the engine's own, with each technique's strengths
/// for when each is drawn.
#[xrf_ipc::constant]
pub(crate) fn render_default_view_features() -> RenderViewFeatures {
  RenderViewFeatures::default()
}

/// What a view's frame is resolved at and upscaled by until the settings set it.
#[xrf_ipc::constant]
pub(crate) fn render_default_view_output() -> RenderViewOutput {
  RenderViewOutput::default()
}

/// What every viewport draws with until the settings set it.
#[xrf_ipc::constant]
pub(crate) fn render_default_settings() -> RenderSettings {
  RenderSettings::default()
}
