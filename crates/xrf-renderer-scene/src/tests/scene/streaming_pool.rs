use crate::scene::streaming_pool::StreamingPool;
use crate::scene::streaming_pool_candidate::StreamingPoolCandidate;

fn create_pool(size: u64, held: u64) -> StreamingPool {
  let mut pool: StreamingPool = StreamingPool::new("items");

  pool.resize(size);
  pool.hold(held);

  pool
}

fn candidate(key: char, last_used: u32, bytes: [u64; 2]) -> StreamingPoolCandidate<char, u32, 2> {
  StreamingPoolCandidate { key, last_used, bytes }
}

#[test]
fn evicts_the_least_recently_used_freeing_a_passed_pool_until_every_pool_fits() {
  // Last used at times 3, 1 and 2, holding bytes in two pools.
  let released: Vec<StreamingPoolCandidate<char, u32, 2>> = vec![
    candidate('c', 3, [10, 0]),
    candidate('a', 1, [10, 0]),
    candidate('b', 2, [0, 50]),
  ];

  let (mut geometry, mut textures) = (create_pool(100, 105), create_pool(100, 100));
  let evicted: Vec<char> = StreamingPool::evict(released.clone(), [&mut geometry, &mut textures], 0);

  assert_eq!(evicted, vec!['a'], "one pool passed");

  let (mut geometry, mut textures) = (create_pool(100, 100), create_pool(100, 140));
  let evicted: Vec<char> = StreamingPool::evict(released.clone(), [&mut geometry, &mut textures], 0);

  assert_eq!(evicted, vec!['b'], "the other passed: what holds none of it stays");

  let (mut geometry, mut textures) = (create_pool(100, 0), create_pool(100, 0));
  let evicted: Vec<char> = StreamingPool::evict(released.clone(), [&mut geometry, &mut textures], 3);

  assert_eq!(evicted, vec!['a', 'b', 'c'], "every one asked for");

  let (mut geometry, mut textures) = (create_pool(100, 100), create_pool(100, 140));
  let evicted: Vec<char> = StreamingPool::evict(released, [&mut geometry, &mut textures], 1);

  assert_eq!(
    evicted,
    vec!['a', 'b'],
    "the oldest asked for, though it frees nothing needed, then the one that does"
  );
}
