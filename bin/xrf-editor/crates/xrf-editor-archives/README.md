# xrf-editor-archives

Archives in XRF Editor. The plugin browses, reads, describes and extracts volume sets and game directories, and packs,
patches and unpacks trees as jobs.

## Behaviour

- The explorer opens one volume set or one game directory at a time in each owner scope (`ArchiveSubjects`). A game
  directory is listed again on the pool after a commit changes what its listing read.
- A directory extract and an unpack refuse to overwrite a file unless forced.
- An entry the viewer cannot draw gets a text description from the describer of its format. A container of an unknown
  format is described by its chunk tree.
- A preview decodes one entry: a description of a sound or picture, the stored bytes of a picture, or a texture as a
  picture. A sound opens as an audio plugin preview (`open_audio_preview`), so its bytes never reach the page.
- Packing and patching read and write configuration files and never run at the same time.

## In the application

`ArchivesPlugin` manages `ArchiveSubjects`. The `archives` domain serves the bulk routes `read_entry` and `read_texture`
and runs the jobs `archives.compare`, `archives.extract`, `archives.pack`, `archives.patch` and `archives.unpack`.

## Checks

Run `cargo test -p xrf-editor-archives` from the repository root.
