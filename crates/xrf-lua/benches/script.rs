//! What parsing a Lua script costs, over scripts made here.
//!
//! - **Gameplay.** 300 blocks of a scheme's usual shape, about 9,000 lines: a table of data, functions calling methods
//!   on objects, giving and checking info portions, and building names by concatenation, as a large `.script` does.
//! - **Shader.** A renderer `.s` script of four passes, as `shaders\r3` ships them.

use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_lua::XrayLuaScript;

/// Blocks of the gameplay script.
const BLOCKS: usize = 300;

/// One block of the gameplay script, its names numbered by `index`.
fn gameplay_block(index: usize) -> String {
  format!(
    r#"
local items_{index} = {{
  ordered = "zat_b51_item_{index}",
  reward = {{ money = {index}, item = "wpn_ak74" }},
  "medkit", "bandage", "antirad",
}}

function on_info_{index}(actor, npc, p)
  local name = "zat_b51_ordered_item_" .. tostring(p[1])
  if not has_alife_info("zat_b51_done_{index}") then
    actor:give_info_portion("zat_b51_started_{index}")
    npc:set_character_community("stalker", 0, 0)
  end
  for i = 1, #items_{index} do
    local section = items_{index}[i]
    if npc:object(section) ~= nil then
      actor:transfer_item(npc:object(section), npc)
    end
  end
  return xr_conditions.is_day() and name
end

function scheme_{index}.update(self, delta)
  local st = db.storage[self.object:id()]
  if st.active_scheme ~= "walker" then
    self.object:set_movement_type(move.walk)
    self.object:set_mental_state(anim.free)
  end
  xr_logic.try_switch_to_another_section(self.object, st[st.active_scheme], db.actor)
end
"#
  )
}

fn gameplay() -> String {
  (0..BLOCKS).map(gameplay_block).collect()
}

/// A renderer script of four passes.
const SHADER: &str = r#"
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
  let source: String = gameplay();
  let lines: u64 = source.lines().count() as u64;
  let script: XrayLuaScript = XrayLuaScript::parse("scripts/bench.script", &source).expect("a parsing script");

  assert_eq!(
    script.get_global_functions().len(),
    BLOCKS,
    "every plain function found"
  );
  assert_eq!(
    script.method_calls("actor", "give_info_portion").len(),
    BLOCKS,
    "every call found"
  );

  let mut group = criterion.benchmark_group("script");

  group.throughput(Throughput::Elements(lines));
  group.bench_function("gameplay/parse", |bencher| {
    bencher.iter(|| black_box(XrayLuaScript::parse("scripts/bench.script", black_box(&source)).expect("parses")));
  });
  group.bench_function("gameplay/verify", |bencher| {
    bencher.iter(|| XrayLuaScript::verify("scripts/bench.script", black_box(&source)).expect("parses"));
  });
  group.bench_function("gameplay/method_calls", |bencher| {
    bencher.iter(|| black_box(script.method_calls(black_box("npc"), black_box("object")).len()));
  });
  group.throughput(Throughput::Elements(SHADER.lines().count() as u64));
  group.bench_function("shader/parse", |bencher| {
    bencher.iter(|| black_box(XrayLuaScript::parse("shaders/r3/water.s", black_box(SHADER)).expect("parses")));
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
