# xrf-collections

The maps, sets and queues every XRF crate uses, and the one hasher they all build with, `xrf-hash`'s Fx. It is the only
crate that depends on `indexmap`, `hashbrown` and `rtrb`, and the only one naming `std::collections`; every other crate
takes them from here.

**Start here.** Before reaching for a map, a set or a queue, pick it from this table rather than from `std` or a new
dependency: a keyed collection is the workspace's, not the standard library's. Clippy refuses
`std::collections::HashMap` and `HashSet` outside this crate. The standard library's other collections are re-exported
as they are, and taken from here too; only `Vec` stays the prelude's. A `BTreeMap` is for keys that must come out
sorted, not for a map that happens to be iterated.

| Type               | Is                                                                                  |
| ------------------ | ----------------------------------------------------------------------------------- |
| `HashMap<K, V>`    | A map in no particular order: `std`'s with `MapHasher`, wrapped                     |
| `HashSet<T>`       | A set in no particular order                                                        |
| `OrderedMap<K, V>` | A map keeping insertion order (`indexmap`), as a file lists its sections and fields |
| `OrderedSet<T>`    | A set keeping insertion order                                                       |
| `MapHasher`        | The hasher all four build with: `xrf-hash`'s Fx                                     |
| `BTreeMap<K, V>`   | `std`'s map read out in key order                                                   |
| `BTreeSet<T>`      | `std`'s set read out in order                                                       |
| `VecDeque<T>`      | `std`'s double-ended queue                                                          |
| `BinaryHeap<T>`    | `std`'s priority queue                                                              |

```rust
use xrf_collections::OrderedMap;

let mut fields: OrderedMap<&str, &str> = OrderedMap::default();

fields.insert("visual", "dynamics\\weapons\\wpn_ak74");
fields.insert("class", "WP_AK74");

assert_eq!(fields.keys().copied().collect::<Vec<_>>(), ["visual", "class"]);
```

- **Which one.** `HashMap` and `HashSet` unless the order is part of the result: a file written back, a list shown or
  reported in the order it was read. Then `OrderedMap` or `OrderedSet`, whose lookups cost about the same.
- **One hasher.** Fx looks a key up 2.5 to 5.6 times faster than SipHash on names, indices and float-bit positions
  (`benches/maps.rs`). It gives up resistance to keys chosen to collide, which nothing here needs: every key comes from
  a file the user opened or a name the tools made. Iteration order is fixed from run to run, where `std`'s is random;
  code must still not depend on it.
- **Building one.** As the standard ones: `new()`, `with_capacity(n)`, `from([..])`, `default()` or `collect()`.
  `HashMap` and `HashSet` wrap the standard map and set with `MapHasher` (`StdHashMap`, `StdHashSet`), so every other
  method is the standard one through `Deref`, the entry and iterator types are the standard map's
  (`xrf_collections::hash_map::Entry`), and `into_inner` hands over the standard value for an interface that names it.
  The wrapper has the inner layout and forwards whole calls, so it costs nothing (`benches/maps.rs`, against the bare
  alias). `OrderedMap` and `OrderedSet` are `indexmap`'s, built with `default()` or
  `with_capacity_and_hasher(n, MapHasher)`.
- **Across to TypeScript.** With `typescript-bindings`, the map is a Specta record and the set an array, as the standard
  ones are; a crate describing either forwards the feature (`xrf-collections/typescript-bindings`). Serde reads and
  writes them as the standard ones.
- **The crates themselves** are re-exported for what the aliases do not name: `xrf_collections::indexmap::map::Entry`
  and the iterators, `xrf_collections::hashbrown::HashTable` for an index keyed by hashes it computes, and
  `xrf_collections::rtrb` for handing values to the audio thread without a lock. The sorted map's own types are
  `xrf_collections::btree_map`'s.
- **Not checked by Clippy.** A re-export is the standard type itself, so `disallowed-types` cannot tell
  `xrf_collections::BTreeMap` from `std::collections::BTreeMap`; review holds the rule for the re-exported ones.

## Checks

Run `cargo test --locked -p xrf-collections` from the repository root.
