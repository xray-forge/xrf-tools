//! What reading a renderer shader script's passes costs, over a script made here: four passes, as `shaders\r3`
//! ships its water and terrain scripts.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use xrf_shaders::XrayShaderScript;

/// A renderer script of four passes.
const SCRIPT: &str = r#"
local tex_base = "water\\water_water"
local tex_nmap = "water\\water_normal"

function normal(shader, t_base, t_second, t_detail)
  shader:begin("water", "water")
    : sorting(2, false)
    : blend(true, blend.srcalpha, blend.invsrcalpha)
    : zb(true, false)
    : distort(true)
    : fog(true)
  shader:dx10texture("s_base", tex_base)
  shader:dx10texture("s_nmap", tex_nmap)
  shader:dx10sampler("smp_base")
end

function l_special(shader, t_base, t_second, t_detail)
  shader:begin("waterd", "waterd")
    : sorting(2, true)
    : blend(true, blend.srcalpha, blend.invsrcalpha)
    : zb(true, false)
  shader:dx10texture("s_base", tex_base)
  shader:dx10sampler("smp_base")
end

function normal_hq(shader, t_base, t_second, t_detail)
  shader:begin("deffer_base_flat_d", "deffer_base_flat_d")
  shader:dx10texture("s_base", t_base)
  shader:dx10texture("s_detail", "detail\\detail_grnd_earth")
end

function lod(shader, t_base)
  shader:begin("lod", "lod")
    : aref(true, 200)
  shader:dx10texture("s_base", t_base)
end
"#;

fn bench_script(criterion: &mut Criterion) {
  let script: XrayShaderScript = XrayShaderScript::parse("shaders/r3/water.s", SCRIPT).expect("a parsing script");

  assert_eq!(script.passes().len(), 4, "every pass read");

  let mut group = criterion.benchmark_group("script");

  group.bench_function("parse", |bencher| {
    bencher.iter(|| black_box(XrayShaderScript::parse("shaders/r3/water.s", black_box(SCRIPT)).expect("parses")));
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
  targets = bench_script
}
criterion_main!(benches);
