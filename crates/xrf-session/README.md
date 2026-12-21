# xrf-session

Immutable snapshots of values opened from game data, each under the identity of the opening that produced it, with
lazily derived parts kept beside the value. It has no application shell: the host decides how values open, when a
snapshot is replaced, and who is notified.

## Snapshots

`SessionSnapshot<T>` is one opening's value at one revision of the mounted files ([xrf-vfs](../xrf-vfs/README.md)'s
`XrayRevision`):

- `session_id`: the opening's `SessionId`, kept by every later snapshot.
- `value`: the value, shared with later snapshots while its inputs stay current.
- `inputs`: what the open read to derive the value, an `XrayInputRecord`.
- `parts`: data readers derive from the value, a `SessionParts`.

`SessionSnapshot::new(session_id, value)` creates a snapshot with no inputs or parts. `answer` and `map` wrap a value
with the snapshot's identity and revision, so a receiver can detect stale answers. `with_derived` creates the snapshot
a host publishes after deriving the value again from a `SessionDerived`.

## Parts

A part is a type implementing `SessionPart`: its `Value`, the `NAME` change events use, `IS_POOLED`, which builds it on
a pool of its own, as wide as the caller's, so pool workers can wait on it, and `DEPENDENCIES`, the parts its build
reads. `SessionPartId::of::<K>()` names a part as a value; `SessionPartId::list_transitive` lists parts with everything
they depend on, which a host uses to build a load's parts ahead of it or to find what a stale part affects. A cycle among
dependencies fails to compile.

`SessionParts` builds each part on first request and keeps it with the snapshot:

- `get_or_init` builds a part that reads nothing; `get_or_record` builds one through a search that records its reads.
- `record` and `record_read` record later reads into a part's inputs.
- `get` returns a part only if its value is held, and `is_held` says whether it is, without cloning it.
- `read_declared` runs a read that is not a part's build, such as a host's load, as one naming the parts it reads.
- `release` drops a built part's value and keeps its inputs. The part still counts as built, is carried and goes stale
  as before, and is built again when next requested.
- `with` keeps a part the opening already read.
- `to_current(vfs)` returns a `SessionCarriedParts`: the next snapshot's store with every built part whose inputs are
  current in `vfs`, and the sorted names of the parts left behind (`stale`). A released part is carried released.
- `list_built` names the built parts, released ones among them, which go stale when the value is derived again.

A transient part (`IS_TRANSIENT`) is a large value other parts are derived from, kept only while a reader naming it
runs: another part's build or `record`, or a declared read. The last to end releases it as `release` does, so the next
reader builds it again, and readers running at once share one build. A value built while no reader runs, as a host's
load builds a part ahead of its readers, stays until one ends. This is a transient resource's lifetime, from its first
use to its last reader.

Tests check every build and declared read: one that reads a part it does not name panics, naming both. This crate's
tests check always; a host's tests check through the `fixtures` feature, which they enable as a dev-dependency, and
`take_requested` lists the parts each declared read asked for, so a test can show a read reaches all it names. The check
knows the reader by the input record its search adds to, so it follows the search wherever the build hands it, across
threads included. Other builds check nothing.

A carried part shares its value with the old snapshot. One filled after its build, a key at a time, must override
`SessionPart::to_detached` with a copy: a reader left on the old snapshot would otherwise file old answers in the new one.

## Features

- `typescript-bindings` derives Specta types of `SessionId` and `SessionSnapshot` for generated mirrors.
- `fixtures` adds test access to parts' recorded inputs (`get_inputs`, `list_inputs`) and `take_requested`.
  `SessionId::generate` is always available for native hosts.

## Checks

Run `cargo test --locked -p xrf-session` from the repository root. The types are also exercised by `xrf-editor-core`
tests.
