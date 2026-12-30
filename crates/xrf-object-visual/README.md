# xrf-object-visual

Turns an SDK `.object` into the model a renderer draws, for the editor's model viewer and scene editor.
[xray-object-rawdata](../xray-object-rawdata/README.md) compiles the object as the Actor Editor's `Export OGF` does, and
[xrf-visual](../xrf-visual/README.md) packs the model; [xrf-material-xray-import](../xrf-material-xray-import/README.md)
describes its surfaces.

The crate is separate so that renderer builds taking `xrf-visual` do not pull in the compile's tangent work.

## Draw an object

```rust,no_run
use xray_editable_object::EditableObjectFile;
use xrf_material::XrayTextureScope;
use xrf_material_xray_import::XraySurfaceResolver;
use xrf_object_visual::ObjectVisual;
use xray_object_rawdata::{ObjectCompileOptions, ObjectCompileSource};
use xrf_vfs::{XrayMountMode, XraySearchPlan};

fn main() -> xrf_error::XrfResult {
  let object = EditableObjectFile::read_from_path(&"rawdata/objects/example.object")?;
  let source = ObjectCompileSource {
    source_file: String::from("example.object"),
    convertor: String::from("example"),
    built_at: 0,
  };
  let visual = ObjectVisual::compile(&object, &source, &ObjectCompileOptions::default())?;
  let search = XraySearchPlan::new()
    .with_root_mode("gamedata", "gamedata", XrayMountMode::Directory)?
    .open()?;
  let resolver = XraySurfaceResolver::open(&search, XrayTextureScope::shared());

  for submesh in &visual.package.description.submeshes {
    let surface = resolver.describe_submesh(submesh.shader_name.as_deref(), submesh.texture_name.as_deref());

    println!("Submesh {}: {:?}", submesh.index, surface.draw);
  }

  Ok(())
}
```

- `ObjectVisual::compile` writes the OGF and reads it back before packing, so the renderer gets exactly what the game
  would load. It fails where `ObjectCompiler` refuses the object or the compiled file does not read back.
- `package` is in renderer space. A rigid object stays in its own space, and whoever places it applies its transform,
  converted as `xrf-visual` converts the model. A skeleton packs in its bind pose with its skin.
- `VisualPacker::pack` packs skinned vertices only, so a rigid object's parts pack as `VisualMesh` values, their
  tangents derived from their uvs, under the description the file declares.
- `motions` holds the data for posing a skeleton, and is `None` for an object with no bind pose.
- Share one `XraySurfaceResolver` across a tree's models, since one `shaders.xr` describes every surface in it.

## Checks

Run `cargo test --locked -p xrf-object-visual` from the repository root.
