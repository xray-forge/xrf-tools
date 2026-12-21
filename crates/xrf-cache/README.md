# xrf-cache

Keeps on-disk caches of data that can be rebuilt. Each client gets its own directory, and all directories are pruned
together by age and size. The editor and the game each build their caches with it over their own root, and read and
write derived data through one trait.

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

An `AppCacheStore` is a directory of entries. Each entry is written atomically; a missing or unreadable entry reads as
`None`. An entry's modification time is its last use: set on write and refreshed on read once it is an hour old, so
prunes need no shared index.

## Derived data

Systems that derive data from game files read and write it through the `DerivedDataCache` trait (`get` and `put`). A
host gives each such system `AppCache::open_derived_data(client)`, which is the client's `AppCacheStore` behind the
trait. A host that gives no cache makes every run derive the data again.

A `DerivedDataKey` is a bucket name, such as `tracer`, plus a 128-bit digest of every input, including the revision of
the deriving code. Any changed input gives a new key, so stale data is never read.

- `DerivedDataKey::of(bucket, inputs)` hashes the inputs; `new(bucket, digest)` takes an existing digest.
- The entry file is `<bucket>-<digest>.bin`.
- A failed write is logged and only costs a later run deriving the data again.
- A key does not prove what it names: the client validates cached bytes as any other read.

## Checks

Run `cargo test --locked -p xrf-cache` from the repository root.
