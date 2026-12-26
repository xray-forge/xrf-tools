use xrf_collections::BTreeMap;
use xrf_setting_schema::{SettingNode, SettingSchema};

use crate::settings::render_settings::RenderSettings;
use crate::view::output::render_view_output::RenderViewOutput;
use crate::view::render_view_features::RenderViewFeatures;

/// Returns the schema of the settings that quality presets and feature tools choose, with the bounds of each.
///
/// It joins the view's features, the output's upscaling, and the shared settings a preset sets
/// (`RenderSettings::describe_preset`). Device settings are left out.
#[xrf_ipc::constant]
pub(crate) fn render_feature_schema() -> SettingNode {
  let mut group: BTreeMap<String, SettingNode> = BTreeMap::new();

  for part in [RenderViewFeatures::describe(), RenderViewOutput::describe()] {
    let SettingNode::Group(settings) = part else {
      unreachable!("a struct describes a group");
    };

    group.extend(settings);
  }

  group.extend(RenderSettings::describe_preset());

  SettingNode::Group(group)
}

/// Returns the default features of a view, which match the engine's look.
#[xrf_ipc::constant]
pub(crate) fn render_default_view_features() -> RenderViewFeatures {
  RenderViewFeatures::default()
}

/// Returns the default output of a view: its drawing size and upscaling.
#[xrf_ipc::constant]
pub(crate) fn render_default_view_output() -> RenderViewOutput {
  RenderViewOutput::default()
}

/// Returns the default settings shared by every viewport.
#[xrf_ipc::constant]
pub(crate) fn render_default_settings() -> RenderSettings {
  RenderSettings::default()
}
