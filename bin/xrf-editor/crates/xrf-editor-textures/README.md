# xrf-editor-textures

Textures by engine name in XRF Editor: a root set's catalog, one texture's descriptor, the bytes a
webview needs to show it, and the editor's writes to all three. Each concern owns its commands, requests and state. The
texture and descriptor formats are `xrf-texture` and `xrf-thm`.

## Layout

- `describe`: one texture: its name, its two files (the `.dds` and its `.thm` descriptor), what the panels show, and
  the SDK names for the numbers its descriptor stores (`vocabulary`).
- `browse`: every texture a root set holds, listed by reference or by path, with each descriptor's badges (`summary`);
  `TextureBrowses` holds the open browses.
- `edit`: the editable descriptor fields, where an edit lands with the stamp of what is there, saving or refusing to
  save a texture's two files, and rebuilding a texture or its bump pair from images.
- `encoding`: candidate formats for a texture, weighed against it, and the document the editor opens the texture as
  (`TextureDocuments`): the pixels each reading weighed, kept up to 256 MiB so a save can write them back, and the
  last encodes, until the editor lets the texture go.
- `surface`: a texture on a plane, sphere or cube, drawn by the native renderer through `xrf-editor-render`.
- `lease`: the one encode run admitted at a time, since building, bump generation and comparison each saturate the
  shared pool.
- `plugin` and `ipc`: `TexturesPlugin` and its command domain.
- `tests/`: the crate's tests and fixtures.

## In the application

`TexturesPlugin` manages `TextureBrowses` and `TextureDocuments`, each closed with its owner scope. The `textures`
domain serves two bulk routes, `read_texels` (a texture's top level as plain texels) and `read_content` (what a
document's texture would hold, as a picture), and runs the jobs `textures.build`, `textures.make-bump`, `textures.compare-encodings` and
`textures.save`.

## Checks

Run `cargo test -p xrf-editor-textures` from the repository root.
