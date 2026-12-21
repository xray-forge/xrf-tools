# xrf-cache

On-disk application caches for data that can be rebuilt, read and written through one contract for derived data. Each
client gets its own directory, and all directories are pruned together by age and size. The editor and the game build
their caches with it, each over its own directory.

## Caches

`AppCache::new(root)` manages a directory that holds caches only: a prune deletes files in its client directories, so
`root` must never hold saved files, logs or exports. `get_store(name)` returns the `AppCacheStore` for `root/<name>`.

`prune(policy)` removes entries unused for longer than the policy allows, then the least recently used ones
until the rest fit the size limit. It returns an `AppCacheEviction` with what was removed and kept.

- `prune_if_due(policy)` prunes at most once a day. The modification time of `.tidied` records the last run.
- A prune takes a non-blocking lock (`.lock`) and skips when another instance holds it. Entries that cannot be removed
  are kept.
- A prune also removes what a process left of a write it never finished, once that is an hour old.
- `AppCache::is_own_file(name)` tells these bookkeeping files apart from client data.

`AppCachePolicy` sets the age and size limits. `DEFAULT_APP_CACHE_POLICY` is a week unused and five gibibytes, and is
exported to the editor's page as a generated constant.

## Client cache

An `AppCacheStore` is a directory of entries, each written atomically, with a missing or unreadable one read as
none. An entry's modification time is its last use: set on write and refreshed on
read once it is an hour old, so prunes need no shared index.

## Derived data

`DerivedDataCache` is the contract every client reads and writes through, by `get` and `put`. A host hands each system
that derives data `AppCache::open_derived_data(client)`, the client's `AppCacheStore` behind the trait. A
`DerivedDataKey` is a bucket, such as `tracer`, and one 128-bit digest of every input the data was derived from, the
deriving code's revision among them: `DerivedDataKey::of(bucket, inputs)` hashes the inputs, and `new(bucket, digest)`
takes a digest already made. Its entry is `<bucket>-<digest>.bin`. A write that fails is logged and costs only a later
run deriving the data again. A host that hands no cache has every run derive its data again. The client's
`AppCacheStore` keeps everything the client derives, and the client checks what it reads as any read.

## Checks

Run `cargo test --locked -p xrf-cache` from the repository root.
