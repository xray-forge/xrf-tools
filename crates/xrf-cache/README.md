# xrf-cache

On-disk application caches for data that can be rebuilt, such as the renderer's compiled pipelines. Each client gets
its own folder, and all folders are pruned together by age and size. The editor uses it, and any native host can
build the same caches over its own folder.

## Caches

`AppCache::new(root)` manages a folder that holds caches only: a prune deletes files in its client folders, so `root`
must never hold saved files, logs or exports. `get_store(name)` returns the `AppCacheStore` for `root/<name>`.

`prune(policy, is_forced)` removes entries unused for longer than the policy allows, then the least recently used ones
until the rest fit the size limit. It returns an `AppCacheEviction` with what was removed and kept.

- A prune runs at most once a day unless forced. The modification time of `.tidied` records the last run.
- A prune takes a non-blocking lock (`.lock`) and skips when another instance holds it. Entries that cannot be removed
  are kept.
- A prune also removes what a process left of a write it never finished, once that is an hour old.
- `AppCache::is_own_file(name)` tells these bookkeeping files apart from client data.

`AppCachePolicy` sets the age and size limits. `DEFAULT_APP_CACHE_POLICY` is a week unused and five gibibytes, and is
exported to the editor's page as a generated constant.

## Client cache

An `AppCacheStore` is a folder of entries, each written atomically by `write`. `read` returns an entry's bytes, or
`None` when it is missing or unreadable. An entry's modification time is its last use: set on write and refreshed on
read once it is an hour old, so prunes need no shared index.

## Checks

Run `cargo test --locked -p xrf-cache` from the repository root.
