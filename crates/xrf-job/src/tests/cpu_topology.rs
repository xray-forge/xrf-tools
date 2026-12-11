use crate::{CpuSets, CpuTopology, LogicalProcessor};

const MIB: u64 = 1024 * 1024;
/// The least a domain short of half the machine must hold, as the renderer asks for its frame threads.
const ENOUGH: usize = 16;

/// `count` processors from `first_set` on, of one class under one cache.
fn get_domain(first_set: u32, count: u32, efficiency_class: u8, cache: u32, size: u64) -> Vec<LogicalProcessor> {
  (first_set..first_set + count)
    .map(|cpu_set| LogicalProcessor {
      cpu_set,
      efficiency_class,
      last_level_cache: cache,
      last_level_cache_size: size,
    })
    .collect()
}

fn get_fastest_cache_domain(domains: Vec<Vec<LogicalProcessor>>) -> Option<Vec<u32>> {
  CpuTopology::new(domains.into_iter().flatten().collect())
    .get_fastest_cache_domain(ENOUGH)
    .map(|cpu_sets: CpuSets| cpu_sets.get_ids().to_vec())
}

#[test]
fn keeps_two_alike_caches_apart_on_the_larger() {
  assert_eq!(
    get_fastest_cache_domain(vec![
      get_domain(0, 16, 0, 0, 32 * MIB),
      get_domain(16, 16, 0, 16, 96 * MIB)
    ]),
    Some((16..32).collect())
  );
  assert_eq!(
    get_fastest_cache_domain(vec![
      get_domain(0, 16, 0, 0, 96 * MIB),
      get_domain(16, 16, 0, 16, 32 * MIB)
    ]),
    Some((0..16).collect())
  );
}

#[test]
fn takes_the_first_of_two_caches_alike_in_every_way() {
  assert_eq!(
    get_fastest_cache_domain(vec![get_domain(0, 8, 0, 0, 32 * MIB), get_domain(8, 8, 0, 8, 32 * MIB)]),
    Some((0..8).collect())
  );
}

#[test]
fn keeps_a_hybrid_cpus_threads_on_its_performance_cores() {
  assert_eq!(
    get_fastest_cache_domain(vec![
      get_domain(0, 16, 1, 0, 36 * MIB),
      get_domain(16, 16, 0, 0, 36 * MIB)
    ]),
    Some((0..16).collect())
  );
}

#[test]
fn places_nothing_where_every_processor_shares_one_cache_and_class() {
  assert_eq!(get_fastest_cache_domain(vec![get_domain(0, 16, 0, 0, 32 * MIB)]), None);
  assert_eq!(get_fastest_cache_domain(Vec::new()), None);
}

#[test]
fn keeps_a_many_ccd_cpus_threads_on_one_ccd_holding_enough() {
  let ccds: Vec<Vec<LogicalProcessor>> = (0..8)
    .map(|ccd: u32| get_domain(ccd * 16, 16, 0, ccd * 16, 32 * MIB))
    .collect();

  assert_eq!(get_fastest_cache_domain(ccds), Some((0..16).collect()));
}

#[test]
fn places_nothing_where_the_fastest_cores_are_fewer_than_half_and_than_enough() {
  assert_eq!(
    get_fastest_cache_domain(vec![get_domain(0, 4, 1, 0, 12 * MIB), get_domain(4, 8, 0, 0, 12 * MIB)]),
    None
  );
}
