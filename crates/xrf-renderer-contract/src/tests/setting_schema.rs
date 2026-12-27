use xrf_collections::BTreeMap;
use xrf_renderer_core::RenderGpu;
use xrf_setting_schema::{SettingField, SettingKind, SettingNode, SettingNumber, SettingSchema};

use crate::capture::object::render_object_look::RenderObjectLook;
use crate::feature::image::display::render_image_corrections::RenderImageCorrections;
use crate::feature::lighting::render_shadow_settings::{RENDER_MAX_SHADOW_CASCADES, RenderShadowSettings};
use crate::feature::weather::fog::render_fog_mode::RenderFogMode;
use crate::feature::weather::render_sun_shafts::RenderSunShafts;
use crate::settings::render_frame_rate::RenderFrameRate;
use crate::settings::render_settings::{RENDER_TIME_SLICE_MOST, RenderSettings};
use crate::view::render_view_features::RenderViewFeatures;
use crate::view::render_view_options::RenderViewOptions;

fn as_group(node: SettingNode) -> BTreeMap<String, SettingNode> {
  match node {
    SettingNode::Group(group) => group,
    SettingNode::Field(field) => panic!("a group, not {field:?}"),
  }
}

fn find_kind(node: &SettingNode) -> &SettingKind {
  match node {
    SettingNode::Field(field) => &field.kind,
    SettingNode::Group(group) => panic!("a field, not {group:?}"),
  }
}

#[test]
fn describes_each_field_under_its_serialized_name_by_its_bounds_or_its_type() {
  let shadows: BTreeMap<String, SettingNode> = as_group(RenderShadowSettings::describe());

  assert_eq!(find_kind(&shadows["isEnabled"]), &SettingKind::Flag);
  assert_eq!(
    find_kind(&shadows["resolution"]),
    &SettingKind::Number(SettingNumber {
      min: 256.0,
      max: 8192.0,
      is_integer: true,
      recommended: Some([1024.0, 4096.0]),
      wasted_above: None,
    })
  );
  assert_eq!(
    find_kind(&shadows["cascades"]),
    &SettingKind::List {
      min: 1.0,
      max: 2000.0,
      least: 1,
      most: RENDER_MAX_SHADOW_CASCADES as u32,
    }
  );
  assert!(matches!(shadows["contact"], SettingNode::Group(_)));
}

#[test]
fn offers_a_choice_of_each_variant_as_it_serializes() {
  let SettingNode::Field(SettingField {
    kind: SettingKind::Choice { values },
    ..
  }) = RenderFogMode::describe()
  else {
    panic!("the fog's mode is a choice");
  };

  assert_eq!(
    values.iter().map(|choice| choice.value.as_str()).collect::<Vec<&str>>(),
    ["distance", "height"]
  );
}

#[test]
fn finds_a_field_by_its_serialized_names_and_nothing_at_a_group_or_past_a_field() {
  let features: SettingNode = RenderViewFeatures::describe();

  assert_eq!(
    features.find_field(["shadows", "isEnabled"]).map(|field| &field.kind),
    Some(&SettingKind::Flag)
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
fn holds_each_setting_to_its_bounds_the_tunables_too() {
  let mut held: RenderViewFeatures = RenderViewFeatures::default();

  held.shadows.cascades = vec![0.0, f32::NAN, 5000.0, 30.0, 60.0];
  held.shadows.resolution = 1 << 20;
  held.shadows.filter = 9;
  held.shadows.bias = -1.0;
  held.shadows.sway_rates = vec![10.0, 90.0, 30.0, 24.0, 20.0];
  held.hemi_strength = 1e6;
  held.corrections = RenderImageCorrections {
    exposure: 9.0,
    gamma: 0.0,
    saturation: -1.0,
    grading: [2.0, -1.0, 0.5],
  };
  held.light_scales.sun = -5.0;
  held.bloom.strength = 0.0;
  held.sun_shafts = RenderSunShafts {
    steps: 1000,
    minimum: 0.9,
  };

  held.hold_to_bounds();

  assert_eq!(held.shadows.cascades, [1.0, 1.0, 2000.0, 30.0]);
  assert_eq!(held.shadows.resolution, 8192);
  assert_eq!(held.shadows.filter, 3);
  assert_eq!(held.shadows.bias, 0.0);
  assert_eq!(held.shadows.sway_rates, [15.0, 60.0, 30.0, 24.0]);
  assert_eq!(held.hemi_strength, 1.0);
  assert_eq!(
    held.corrections,
    RenderImageCorrections {
      exposure: 4.0,
      gamma: 0.5,
      saturation: 0.0,
      grading: [1.0, 0.0, 0.5],
    },
    "held to the engine's ranges, so the present never divides by a zero gamma"
  );
  assert_eq!(held.light_scales.sun, -1.0);
  assert_eq!(held.bloom.strength, 0.05);
  assert_eq!(
    held.sun_shafts,
    RenderSunShafts {
      steps: 64,
      minimum: 0.5
    }
  );
}

#[test]
fn describes_an_optional_number_naming_its_none_and_holds_it_when_set_leaving_none() {
  let kind: SettingKind = SettingKind::Number(SettingNumber {
    min: 0.0,
    max: RenderFrameRate::MOST as f32,
    is_integer: true,
    recommended: None,
    wasted_above: None,
  });
  let settings: SettingNode = RenderSettings::describe();

  for (key, none) in [("limit", "no limit"), ("backgroundLimit", "the foreground limit")] {
    let field: &SettingField = settings.find_field(["frameRate", key]).expect("a setting");

    assert_eq!((&field.kind, field.none.as_deref()), (&kind, Some(none)), "{key}");
  }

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
  let SettingNode::Group(settings) = RenderSettings::describe() else {
    panic!("a struct describes a group");
  };

  for described in [
    "frameRate",
    "lowLatency",
    "isGpuTimed",
    "threadAffinity",
    "graph",
    "timeSliceBudget",
  ] {
    assert!(settings.contains_key(described), "{described} is a setting");
  }

  assert!(
    matches!(
      &settings["gpu"],
      SettingNode::Field(SettingField { kind: SettingKind::Supplied { list }, none: Some(none), .. })
        if list == RenderGpu::LIST && none == "the one the backend picks"
    ),
    "an adapter of the list the machine supplies: {:?}",
    settings["gpu"]
  );

  let SettingNode::Field(SettingField {
    kind: SettingKind::Choice { values },
    none,
    ..
  }) = &settings["backend"]
  else {
    panic!("the backend is a choice: {:?}", settings["backend"]);
  };

  assert_eq!(
    values.iter().map(|choice| choice.value.as_str()).collect::<Vec<&str>>(),
    ["d3d12", "vulkan", "metal"],
    "every backend, built here or not"
  );
  assert_eq!(none.as_deref(), Some("the first that starts"));
  assert!(matches!(
    &settings["timeSliceBudget"],
    SettingNode::Field(SettingField { kind: SettingKind::Number(number), .. }) if number.max == RENDER_TIME_SLICE_MOST
  ));

  let preset: Vec<String> = RenderSettings::describe_preset().into_keys().collect();

  assert_eq!(preset, RenderSettings::PRESET_SETTINGS);
}

#[test]
fn holds_every_default_where_it_stands() {
  let mut options: RenderViewOptions = RenderViewOptions::default();
  let mut settings: RenderSettings = RenderSettings::default();

  let mut look: RenderObjectLook = RenderObjectLook::default();

  options.hold_to_bounds();
  settings.hold_to_bounds();
  look.hold_to_bounds();

  assert_eq!(options, RenderViewOptions::default());
  assert_eq!(look, RenderObjectLook::default());
  assert_eq!(settings, RenderSettings::default());
}

fn is_tuning(node: &SettingNode) -> bool {
  match node {
    SettingNode::Field(field) => field.is_tuning,
    SettingNode::Group(group) => group.values().all(is_tuning),
  }
}

fn find_number(features: &SettingNode, path: [&str; 2]) -> SettingNumber {
  match features.find_field(path) {
    Some(SettingField {
      kind: SettingKind::Number(number),
      ..
    }) => number.clone(),
    other => panic!("{path:?} is a number: {other:?}"),
  }
}

#[test]
fn describes_the_look_s_and_the_weather_s_tunables_by_the_engine_s_ranges() {
  let features: SettingNode = RenderViewFeatures::describe();
  let group: BTreeMap<String, SettingNode> = as_group(features.clone());
  let bounds = |path: [&str; 2]| {
    let number: SettingNumber = find_number(&features, path);

    (number.min, number.max)
  };

  for tunable in ["bloom", "sunShafts", "corrections", "lightScales", "hemiStrength"] {
    assert!(is_tuning(&group[tunable]), "{tunable} is a tunable");
  }

  assert!(!is_tuning(&group["sunTint"]), "a setting of the player's");
  assert_eq!(bounds(["bloom", "threshold"]), (0.0, 1.0));
  assert_eq!(bounds(["bloom", "radius"]), (1.0, 7.0));
  assert_eq!(bounds(["bloom", "strength"]), (0.05, 2.0));
  assert_eq!(bounds(["corrections", "exposure"]), (0.5, 4.0));
  assert_eq!(bounds(["corrections", "gamma"]), (0.5, 2.2));
  assert_eq!(bounds(["corrections", "saturation"]), (0.0, 2.0));
  assert_eq!(bounds(["lightScales", "sun"]), (-1.0, 3.0));
  assert_eq!(bounds(["lightScales", "hemi"]), (0.0, 3.0));
  assert_eq!(bounds(["lightScales", "ambient"]), (0.0, 3.0));
  assert_eq!(bounds(["sunShafts", "minimum"]), (0.0, 0.5));
  assert!(find_number(&features, ["sunShafts", "steps"]).is_integer);
  assert_eq!(bounds(["sunShafts", "steps"]), (8.0, 64.0));
  assert!(matches!(
    features.find_field(["corrections", "grading"]),
    Some(SettingField {
      kind: SettingKind::List {
        min: 0.0,
        max: 1.0,
        least: 3,
        most: 3
      },
      ..
    })
  ));
  assert!(matches!(
    features.find_field(["hemiStrength"]),
    Some(SettingField { kind: SettingKind::Number(number), .. }) if (number.min, number.max) == (0.0, 1.0)
  ));
}
