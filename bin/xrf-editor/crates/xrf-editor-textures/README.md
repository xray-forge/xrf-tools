# xrf-editor-textures

Textures in XRF Editor, by engine name. The plugin lists the textures of a set of roots, describes one texture and its
descriptor, shows it, and saves, builds and re-encodes it.

[`xrf-texture`](../../../../crates/xrf-texture/README.md) reads and writes the `.dds` files, and
[`xray-thm`](../../../../crates/xray-thm/README.md) the `.thm` descriptors beside them.
[`xray-texture-build`](../../../../crates/xray-texture-build/README.md) builds a `.dds` from a picture as its `.thm`
says.

## Behaviour

- An open texture document keeps the stored bytes of each reading that was compared, so a save can write them back, and
  the encodes of the last comparison. They stay in the application's content store until the texture closes. The store
  has one budget of 1024 MiB for the whole application and drops the least recently used content first.
- One encode run is admitted at a time, since a build, a bump generation and a comparison each use the whole worker
  pool.
- The native renderer draws a texture on a plane, sphere or cube through `xrf-editor-render`.

## In the application

`TexturesPlugin` serves the `textures` domain. It manages `TextureBrowses` and `TextureDocuments`, whose entries close
with their owner scope.

- Bulk routes: `read_texels` returns a texture's top level as plain texels, and `read_content` returns an
  encode or a kept reading that a document could save, as a PNG.
- Jobs: `textures.build`, `textures.make-bump`, `textures.compare-encodings`, `textures.save` and `textures.save-as`.

## Checks

Run `cargo test -p xrf-editor-textures` from the repository root.
