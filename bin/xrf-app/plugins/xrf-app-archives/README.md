# xrf-app-archives

Archives in the XRF desktop application: volume sets and game folders browsed, read, described and extracted, and
trees packed, patched and unpacked as jobs. The surfaces share one plugin because they share a wire namespace and a
publication lease.

## Layout

- `browse`: what the explorer has open (`ArchiveSubject`, a volume set or a game folder and the entries it lists), and
  reading or extracting from it. A directory extract, like an unpack, refuses to overwrite a file unless forced.
- `describe`: a text description of an entry the viewer cannot draw, one describer per format: `anm`, `animation`
  (envelopes), `chunks` (a container nothing else reads), `detail`, `efd`, `gamemtl`, `level` (a module per compiled
  level file), `light_anim`, `omf`, `particles`, `ppe`, `shader_compiler`, `shaders`, `sound`, `spawn` and `thm`. A
  describer reads through `ArchiveDescribeSource`, not the explorer's subjects.
- `preview`: one entry decoded for display: a sound's or a picture's facts, a picture's stored bytes, a texture as a
  picture, and a sound opened as an audio plugin preview (`open_audio_preview`), so its bytes never reach the page.
- `pack`: writing a tree into archive volumes, and the configuration a run is authored in.
- `patch`: comparing two trees and publishing the difference as a patch volume.
- `unpack`: writing a whole volume set out to a directory.
- `lease`: the one publication lane packing and patching share.
- `plugin` and `ipc`: `ArchivesPlugin` and its command domain.

## In the application

`ArchivesPlugin` manages `ArchiveSubjects`, the subjects open in each owner scope; a subject is listed again on the
pool once a commit moves what it read. The `archives` domain serves the bulk routes `read_entry` and `read_texture` and
runs the jobs `archives.compare`, `archives.extract`, `archives.pack`, `archives.patch` and `archives.unpack`.

## Checks

Run `cargo test -p xrf-app-archives` from the repository root.
