//! What reading the environment catalog and mixing weather cost, over a tree made here.
//!
//! The tree holds 20 weather cycles of 24 hourly keyframes each, and the suns, thunderbolts, ambients, sound channels
//! and effects they name, about a modded game's `configs\environment`. It is served through a search that keeps parsed
//! configs, as the game's does. Mixing runs a frame at a time: a cycle's keyframes mixed at the time of day, as the
//! renderer asks every frame.

use std::fmt::Write;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use xrf_engine_target::XrayEngine;
use xrf_environment::{
  EnvironmentCatalog, EnvironmentReader, WeatherDescriptor, WeatherMixPoint, WeatherMixer, WeatherSunSource,
};
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayCachePolicy, XrayLookupScope, XrayMountId, XraySearch, XrayVfs};

/// Weather cycles the tree holds.
const CYCLES: usize = 20;

/// Seconds a frame advances the time of day, a minute of game time at the game's default time factor of 10 a second.
const FRAME_SECONDS: f32 = 1.0;

fn write(root: &Path, relative: &str, contents: &str) {
  let path: PathBuf = root.join(relative.replace('\\', "/"));

  fs::create_dir_all(path.parent().expect("a file sits in a directory")).expect("a creatable directory");
  fs::write(path, contents).expect("a writable config");
}

/// A vanilla keyframe at `hour`, writing every key OpenXRay requires, its values moving with the hour.
fn keyframe(hour: usize, cycle: usize) -> String {
  let light: f32 = (hour as f32 / 24.0 * std::f32::consts::TAU).sin() * 0.5 + 0.5;
  let mut text: String = String::new();

  writeln!(text, "[{hour:02}:00:00]").expect("a written section");
  writeln!(
    text,
    "ambient = day\nambient_color = {light:.3}, {light:.3}, {light:.3}"
  )
  .expect("a written field");
  writeln!(
    text,
    "clouds_color = 0.2, 0.4, 0.6, 0.8, 1.0\nclouds_texture = sky\\clouds_{cycle}"
  )
  .expect("a written field");
  writeln!(text, "far_plane = {}\nfog_color = 0.5, 0.5, 0.5", 400 + hour * 20).expect("a written field");
  writeln!(
    text,
    "fog_density = {:.3}\nfog_distance = {}",
    1.0 - light,
    300 + hour * 20
  )
  .expect("a written field");
  writeln!(text, "hemisphere_color = {light:.3}, {light:.3}, {light:.3}, 1").expect("a written field");
  writeln!(
    text,
    "rain_color = 0.7, 0.7, 0.7\nrain_density = 0\nsky_color = 1, 1, 1"
  )
  .expect("a written field");
  writeln!(text, "sky_rotation = {}\nsky_texture = sky\\sky_{hour}", hour * 15).expect("a written field");
  writeln!(
    text,
    "sun = sun\nsun_altitude = {}\nsun_color = {light:.3}, {light:.3}, {light:.3}",
    i32::try_from(hour).expect("an hour of the day") * 7 - 80
  )
  .expect("a written field");
  writeln!(
    text,
    "sun_longitude = -30\nthunderbolt_collection = bolts\nthunderbolt_duration = 0.5"
  )
  .expect("a written field");
  writeln!(
    text,
    "thunderbolt_period = 10\nwind_direction = {}\nwind_velocity = 5\n",
    hour * 10
  )
  .expect("a written field");

  text
}

const DEFINITIONS: [(&str, &str); 7] = [
  ("environment\\suns.ltx", SUN),
  ("environment\\thunderbolt_collections.ltx", "[bolts]\nbolt =\n"),
  ("environment\\thunderbolts.ltx", THUNDERBOLT),
  ("environment\\environment.ltx", THUNDERBOLT_SETTINGS),
  (
    "environment\\ambients.ltx",
    "[day]\nsound_channels = wind\neffects = gust\nmin_effect_period = 30\nmax_effect_period = 60\n",
  ),
  ("environment\\sound_channels.ltx", SOUND_CHANNEL),
  ("environment\\effects.ltx", EFFECT),
];

const SUN: &str = "[sun]
blend_down_time = 60
blend_rise_time = 60
flare_opacity = 0.3, 0.2
flare_position = 1.3, 1.0
flare_radius = 0.08, 0.12
flare_shader = effects\\flare
flare_textures = fx\\fx_flare1.tga, fx\\fx_flare2.tga
flares = on
gradient = on
gradient_opacity = 0.7
gradient_radius = 0.9
gradient_shader = effects\\flare
gradient_texture = fx\\fx_gradient.tga
sun = on
sun_ignore_color = false
sun_radius = 0.15
sun_shader = effects\\sun
sun_texture = fx\\fx_sun.tga
";

const THUNDERBOLT: &str = "[bolt]
color_anim = weathers\\thunderbolt_00
gradient_center_opacity = 0.6
gradient_center_radius = 2, 1
gradient_center_shader = effects\\sun
gradient_center_texture = fx\\fx_thunderbolts_gradient
gradient_top_opacity = 0.6
gradient_top_radius = 0.5, 0.25
gradient_top_shader = effects\\sun
gradient_top_texture = fx\\fx_thunderbolts_gradient
lightning_model = dm\\dm_lightning-01.dm
sound = nature\\thunder-0
";

const THUNDERBOLT_SETTINGS: &str = "[environment]
altitude = 20
delta_longitude = 30
fog_color = 0.1
min_dist_factor = 0.94
second_propability = 0.5
sky_color = 0.1
sun_color = 0.9
tilt = 17
";

const SOUND_CHANNEL: &str = "[wind]
max_distance = 40
min_distance = 20
period0 = 25000
period1 = 30000
period2 = 5000
period3 = 20000
sounds = ambient\\wind_1, ambient\\wind_2
";

const EFFECT: &str = "[gust]
life_time = 10
offset = 0, 0, 0
particles = nature\\fog_stormy
sound = ambient\\rnd_wind_3
wind_gust_factor = 0.015
";

fn tree() -> PathBuf {
  let root: PathBuf = GeneratedResources::create_dir("xrf_environment/bench_environment").expect("a tree root");

  for (relative, contents) in DEFINITIONS {
    write(&root, relative, contents);
  }

  for cycle in 0..CYCLES {
    let text: String = (0..24).map(|hour| keyframe(hour, cycle)).collect();

    write(&root, &format!("environment\\weathers\\cycle_{cycle:02}.ltx"), &text);
  }

  root
}

fn bench_environment(criterion: &mut Criterion) {
  let root: PathBuf = tree();
  let mut vfs: XrayVfs = XrayVfs::new().with_cache_policy(XrayCachePolicy::configs());
  let id: XrayMountId = vfs.mount_directory("", &root).expect("the tree mounts");
  let search: XraySearch = XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]));
  let project: LtxProject =
    LtxProject::open_at_search_opt(&root, &search, None, LtxProjectOptions::new()).expect("a project");
  let catalog: EnvironmentCatalog = EnvironmentReader::read(&project, XrayEngine::Vanilla).expect("a catalog");
  let keyframes: Vec<WeatherDescriptor> = catalog
    .find_cycle("cycle_00")
    .expect("the first cycle")
    .list_descriptors(XrayEngine::Vanilla);
  let mixer: WeatherMixer<'_> = WeatherMixer {
    engine: XrayEngine::Vanilla,
    sun: WeatherSunSource::Authored,
    modifiers: &[],
  };

  assert!(catalog.findings.is_empty(), "a clean tree: {:?}", catalog.findings);
  assert_eq!(catalog.cycles.len(), CYCLES, "every cycle read");
  assert_eq!(keyframes.len(), 24, "every keyframe read");

  let mut group = criterion.benchmark_group("environment");
  let mut time: f32 = 0.0;

  group.bench_function("read", |bencher| {
    bencher.iter(|| black_box(EnvironmentReader::read(black_box(&project), XrayEngine::Vanilla).expect("a catalog")));
  });
  group.bench_function("mix", |bencher| {
    bencher.iter(|| {
      time = (time + FRAME_SECONDS) % 86_400.0;
      black_box(mixer.mix(black_box(&keyframes), WeatherMixPoint { time, view: [0.0; 3] }))
    });
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_environment
}
criterion_main!(benches);
