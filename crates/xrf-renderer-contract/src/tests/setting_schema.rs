use std::collections::BTreeMap;

use crate::feature::lighting::render_shadow_settings::{RENDER_MAX_SHADOW_CASCADES, RenderShadowSettings};
use crate::feature::weather::fog::render_fog_mode::RenderFogMode;
use crate::settings::render_frame_rate::RenderFrameRate;
use crate::settings::render_settings::RenderSettings;
use crate::settings::schema::render_setting_field::{RenderSettingField, RenderSettingNumber};
use crate::settings::schema::render_setting_node::RenderSettingNode;
use crate::settings::schema::render_setting_schema::RenderSettingSchema;
use crate::view::render_view_features::RenderViewFeatures;
use crate::view::render_view_options::RenderViewOptions;

fn as_group(node: RenderSettingNode) -> BTreeMap<String, RenderSettingNode> {
  match node {
    RenderSettingNode::Group(group) => group,
    RenderSettingNode::Field(field) => panic!("a group, not {field:?}"),
  }
}

#[test]
fn describes_each_field_under_its_serialized_name_by_its_bounds_or_its_type() {
  let shadows: BTreeMap<String, RenderSettingNode> = as_group(RenderShadowSettings::describe());

  assert_eq!(shadows["isEnabled"], RenderSettingNode::Field(RenderSettingField::Flag));
  assert_eq!(
    shadows["resolution"],
    RenderSettingNode::Field(RenderSettingField::Number(RenderSettingNumber {
      min: 256.0,
      max: 8192.0,
      is_integer: true,
      recommended: Some([1024.0, 4096.0]),
      wasted_above: None,
    }))
  );
  assert_eq!(
    shadows["cascades"],
    RenderSettingNode::Field(RenderSettingField::List {
      min: 1.0,
      max: 2000.0,
      most: RENDER_MAX_SHADOW_CASCADES as u32,
    })
  );
  assert!(matches!(shadows["contact"], RenderSettingNode::Group(_)));
}

#[test]
fn offers_a_choice_of_each_variant_as_it_serializes() {
  assert_eq!(
    RenderFogMode::describe(),
    RenderSettingNode::Field(RenderSettingField::Choice {
      values: vec![String::from("distance"), String::from("height")],
    })
  );
}

#[test]
fn finds_a_field_by_its_serialized_names_and_nothing_at_a_group_or_past_a_field() {
  let features: RenderSettingNode = RenderViewFeatures::describe();

  assert_eq!(
    features.find_field(["shadows", "isEnabled"]),
    Some(&RenderSettingField::Flag)
  );
  assert_eq!(features.find_field(["shadows"]), None, "a group");
  assert_eq!(
    features.find_field(["shadows", "isEnabled", "more"]),
    None,
    "past a field"
  );
  assert_eq!(
    features.find_field(["shadows", "is_enabled"]),
    None,
    "not its serialized name"
  );
}

#[test]
fn holds_each_setting_to_its_bounds_and_leaves_what_the_settings_do_not_set() {
  let mut held: RenderViewFeatures = RenderViewFeatures::default();
  let hemi_strength: f32 = 1e6;

  held.shadows.cascades = vec![0.0, f32::NAN, 5000.0, 30.0, 60.0];
  held.shadows.resolution = 1 << 20;
  held.shadows.filter = 9;
  held.shadows.bias = -1.0;
  held.shadows.sway_rates = vec![10.0, 90.0, 30.0, 24.0, 20.0];
  held.hemi_strength = hemi_strength;

  held.hold_to_bounds();

  assert_eq!(held.shadows.cascades, [1.0, 1.0, 2000.0, 30.0]);
  assert_eq!(held.shadows.resolution, 8192);
  assert_eq!(held.shadows.filter, 3);
  assert_eq!(held.shadows.bias, 0.0);
  assert_eq!(held.shadows.sway_rates, [15.0, 60.0, 30.0, 24.0]);
  assert_eq!(held.hemi_strength, hemi_strength, "the world sets it, not the settings");
}

#[test]
fn describes_an_optional_number_and_holds_it_when_set_leaving_none() {
  let limit: RenderSettingField = RenderSettingField::Number(RenderSettingNumber {
    min: 0.0,
    max: RenderFrameRate::MOST as f32,
    is_integer: true,
    recommended: None,
    wasted_above: None,
  });
  let settings: RenderSettingNode = RenderSettings::describe();

  assert_eq!(settings.find_field(["frameRate", "limit"]), Some(&limit));
  assert_eq!(settings.find_field(["frameRate", "backgroundLimit"]), Some(&limit));

  let held = |limit: Option<u32>| {
    let mut frame_rate: RenderFrameRate = RenderFrameRate {
      limit,
      background_limit: limit,
      ..RenderFrameRate::default()
    };

    frame_rate.hold_to_bounds();

    (frame_rate.limit, frame_rate.background_limit)
  };

  assert_eq!(held(Some(30)), (Some(30), Some(30)));
  assert_eq!(
    held(Some(1000)),
    (Some(RenderFrameRate::MOST), Some(RenderFrameRate::MOST))
  );
  assert_eq!(held(None), (None, None));
}

#[test]
fn describes_every_device_setting_a_kind_holds_and_offers_a_preset_only_its_own() {
  let RenderSettingNode::Group(settings) = RenderSettings::describe() else {
    panic!("a struct describes a group");
  };

  for described in ["frameRate", "lowLatency", "isGpuTimed", "threadAffinity", "graph"] {
    assert!(settings.contains_key(described), "{described} is a setting");
  }

  for undescribed in ["backend", "gpu", "timeSliceBudget"] {
    assert!(
      !settings.contains_key(undescribed),
      "{undescribed} has no kind of the schema's"
    );
  }

  let preset: Vec<String> = RenderSettings::describe_preset().into_keys().collect();

  assert_eq!(preset, RenderSettings::PRESET_SETTINGS);
}

#[test]
fn holds_every_default_where_it_stands() {
  let mut options: RenderViewOptions = RenderViewOptions::default();
  let mut settings: RenderSettings = RenderSettings::default();

  options.hold_to_bounds();
  settings.hold_to_bounds();

  assert_eq!(options, RenderViewOptions::default());
  assert_eq!(settings, RenderSettings::default());
}

#[test]
fn leaves_out_what_the_settings_do_not_set() {
  let features: BTreeMap<String, RenderSettingNode> = as_group(RenderViewFeatures::describe());

  for skipped in ["bloom", "sunShafts", "corrections", "lightScales", "hemiStrength"] {
    assert!(!features.contains_key(skipped), "{skipped} is not a setting");
  }

  assert!(features.contains_key("sunTint"));
}
