# xrf-cache

On-disk application caches for data that can be rebuilt, read and written through one contract for derived data. Each
client gets its own directory, and all directories are pruned together by age and size. The editor uses it, and any native host can
build the same caches over its own directory.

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
that derives data `AppCache::open_derived_data(client)`. A `DerivedDataKey` is a bucket, such as `tracer`, and one
digest of every input the data was derived from, the deriving code's revision among them
(`DerivedDataKey::of(bucket, inputs)`); its entry is `<bucket>-<digest>.bin`. A host that hands no cache has every run
derive its data again.

Derived data is read through layers, the first that keeps a key answering:

1. The client's `AppCacheStore`, which keeps everything the client derives.
2. Derived data packaged with the application (`AppCache::with_packaged(directory)`), one directory per client named
   as its cache is, read and never written or pruned, so a first run reads what a build derived ahead of play.

A layer that misses is not filled from a later one, since both are on the local disk. An entry's name covers every input,
so a packaged entry derived from other files is never asked for, and each client checks what it reads as any read.

## Checks

Run `cargo test --locked -p xrf-cache` from the repository root.
