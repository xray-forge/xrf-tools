use crate::scene::streaming_pool::StreamingPool;

fn create_pool(size: u64, held: u64) -> StreamingPool {
  let mut pool: StreamingPool = StreamingPool::new("items");

  pool.resize(size);
  pool.hold(held);

  pool
}

#[test]
fn evicts_the_oldest_released_until_every_pool_fits() {
  // Released at times 3, 1 and 2, holding bytes in two pools.
  let released: Vec<(char, u32, [u64; 2])> = vec![('c', 3, [10, 0]), ('a', 1, [10, 0]), ('b', 2, [0, 50])];

  let (mut geometry, mut textures) = (create_pool(100, 105), create_pool(100, 100));
  let evicted: Vec<char> = StreamingPool::evict(released.clone(), [&mut geometry, &mut textures], false);

  assert_eq!(evicted, vec!['a'], "one pool passed");

  let (mut geometry, mut textures) = (create_pool(100, 100), create_pool(100, 140));
  let evicted: Vec<char> = StreamingPool::evict(released.clone(), [&mut geometry, &mut textures], false);

  assert_eq!(evicted, vec!['a', 'b'], "the other passed, oldest first");

  let (mut geometry, mut textures) = (create_pool(100, 0), create_pool(100, 0));
  let evicted: Vec<char> = StreamingPool::evict(released, [&mut geometry, &mut textures], true);

  assert_eq!(evicted, vec!['a', 'b', 'c'], "the GPU short");
}
