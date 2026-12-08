//! What parsing a logic field's condition list costs, from a bare switch to a scheme's long branch list.

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use xrf_ltx::Condlist;

/// A condition list to parse, and how many branches it holds.
struct Case {
  name: &'static str,
  text: &'static str,
  branches: usize,
}

/// Condition lists as logic sections write them, from a bare switch to a long branch list.
const CASES: [Case; 3] = [
  Case {
    name: "switch",
    text: "{+esc_kill_bandits} walker@2, walker@1",
    branches: 2,
  },
  Case {
    name: "functions",
    text: "{+zat_b40_notebook_saw -zat_b40_pda_1_saw =actor_has_item(zat_b40_pda_1) !is_squad_enemy_to_actor(zat_b40_squad)} \
     %+zat_b40_pda_1_saw =give_info(zat_b40_notebook) =play_sound(zat_b40_found)% remark@saw, \
     {=surge_started} %=run_tutorial(surge)% remark@surge, remark@idle",
    branches: 3,
  },
  Case {
    name: "long",
    text: "{+a1 -b1 =f1(x)} s1, {+a2 -b2 =f2(x:y)} s2, {+a3 -b3 =f3(x:y:z)} s3, {+a4 -b4 !g4(x)} s4, \
     {+a5 -b5 =f5(x)} %+e5 -e6% s5, {+a6 =f6(x)} s6, {+a7} %=e7(x)% s7, {-a8} s8, {=f9(y)} s9, s10",
    branches: 10,
  },
];

fn bench_condlist(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("condlist/parse");

  for Case { name, text, branches } in CASES {
    assert_eq!(
      Condlist::parse(text).expect("the condlist to parse").branches.len(),
      branches,
      "{name}"
    );

    group.bench_with_input(BenchmarkId::from_parameter(name), &text, |bencher, text| {
      bencher.iter(|| black_box(Condlist::parse(black_box(text))));
    });
  }

  group.finish();
}

criterion_group!(benches, bench_condlist);
criterion_main!(benches);
