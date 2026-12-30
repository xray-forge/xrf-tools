//! Measures describing a surface over a generated gamedata tree, as packing a visual or opening a level does once per
//! surface.
//!
//! The tree holds a library of 800 blenders, 200 base textures with descriptors and 40 renderer scripts. Of the 1,000
//! surfaces described, four in five name a blender and one in five a script. The search caches texture descriptors as
//! the editor's does, and they are read before the first measurement, so the figures leave out the disk.

use std::hint::black_box;

use xray_shaders::fixtures::ShaderBlenderFixture;
use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_material::{XraySurfaceDeclaration, XrayTextureScope};
use xrf_material_xray_import::XraySurfaceResolver;
use xrf_material_xray_import::fixtures::{FixtureTree, ThmFixture};
use xrf_vfs::{XrayAssetType, XrayCachePolicy, XrayLookupScope, XrayMountId, XraySearch, XrayVfs};

/// Number of blenders in the library.
const BLENDERS: usize = 800;

/// Number of base textures, each with a descriptor.
const TEXTURES: usize = 200;

/// Number of shaders with a renderer script.
const SCRIPTS: usize = 40;

/// Number of surfaces described in one measurement.
const SURFACES: usize = 1_000;

/// Renderer script with a base pass and its detailed variant, as in `def_shaders\def_vertex.s`.
const SCRIPT: &str = r#"
function normal (shader, t_base, t_second, t_detail)
  shader:begin ("deffer_base_flat","deffer_base_flat")
  shader:dx10texture ("s_base", t_base)
end

function normal_hq (shader, t_base, t_second, t_detail)
  shader:begin ("deffer_base_flat_d","deffer_base_flat_d")
  shader:dx10texture ("s_base", t_base)
  shader:dx10texture ("s_detail", "detail\\detail_grnd_earth")
end
"#;

fn blender(index: usize) -> ShaderBlenderFixture {
  let name: String = format!("bench\\blender_{index:03}");

  match index % 4 {
    0 => ShaderBlenderFixture::model(&name),
    1 => ShaderBlenderFixture::level_aref(&name),
    2 => ShaderBlenderFixture::tree(&name),
    _ => ShaderBlenderFixture::level_detailed(&name, "detail\\detail_grnd_grass"),
  }
}

fn texture(index: usize) -> String {
  format!("bench\\texture_{index:03}")
}

fn tree() -> FixtureTree {
  let blenders: Vec<ShaderBlenderFixture> = (0..BLENDERS).map(blender).collect();

  (0..SCRIPTS).fold(
    (0..TEXTURES).fold(
      FixtureTree::new("bench_surface")
        .with_shader_library(&blenders)
        .with_engine_dummies(),
      |tree, index| {
        tree
          .with_texture(&texture(index))
          .with_descriptor(&texture(index), &ThmFixture::image())
      },
    ),
    |tree, index| tree.with_shader_script(&format!("bench_scripted\\shader_{index:02}"), SCRIPT),
  )
}

/// Returns the shader and textures of surface `index`: every fifth names a scripted shader, the others a blender.
fn surface(index: usize) -> (String, Vec<String>) {
  let shader: String = if index.is_multiple_of(5) {
    format!("bench_scripted\\shader_{:02}", index / 5 % SCRIPTS)
  } else {
    format!("bench\\blender_{:03}", index * 7 % BLENDERS)
  };

  (shader, vec![texture(index % TEXTURES)])
}

fn bench_surface(criterion: &mut Criterion) {
  let tree: FixtureTree = tree();
  let mut vfs: XrayVfs = XrayVfs::new().with_cache_policy(XrayCachePolicy::configs().with(XrayAssetType::Thm));
  let id: XrayMountId = vfs.mount_directory("", tree.root()).expect("the tree mounts");
  let search: XraySearch = XraySearch::new(vfs).with_search_path("tree", XrayLookupScope::only([id]));
  let resolver: XraySurfaceResolver = XraySurfaceResolver::open(&search, XrayTextureScope::shared());
  let surfaces: Vec<(String, Vec<String>)> = (0..SURFACES).map(surface).collect();
  let scripted: usize = surfaces
    .iter()
    .filter(|(shader, textures)| {
      matches!(
        resolver.describe(shader, textures).declaration,
        XraySurfaceDeclaration::Scripted { .. }
      )
    })
    .count();

  assert_eq!(
    scripted,
    SURFACES / 5,
    "every scripted shader described from its script"
  );

  let mut group = criterion.benchmark_group("surface");

  group.throughput(Throughput::Elements(SURFACES as u64));
  group.bench_function("describe", |bencher| {
    bencher.iter(|| {
      for (shader, textures) in &surfaces {
        black_box(resolver.describe(black_box(shader), black_box(textures)));
      }
    });
  });
  group.finish();
}

bench_main!(bench_surface);
