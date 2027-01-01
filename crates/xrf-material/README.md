# xrf-material

Says how a surface is drawn, free of any file format.

The renderer draws these materials; an application builds them in code, or reads them from a game's files with an
importer, as [xrf-material-xray-import](../xrf-material-xray-import/README.md) does for X-Ray's. The crate depends on
nothing and reads nothing.

| Type               | Is the material of                                   |
| ------------------ | ---------------------------------------------------- |
| `Material`         | A surface of a level or a model                      |
| `ParticleMaterial` | A particle effect's sprite                           |
| `MaterialBlend`    | Anything laid over the scene: how, and by what alpha |

## Materials

`Material` is one of:

| Variant     | Draws                                                                                       |
| ----------- | ------------------------------------------------------------------------------------------- |
| `Standard`  | Any plain surface: its blend, textures, normal map, parallax, reflection, emission and fade |
| `Terrain`   | A ground of four layers that a mask mixes                                                   |
| `Water`     | Water, shaded by the `Fresnel` term or by the layers it names (`WaterShading`)              |
| `Invisible` | Nothing; it keeps its place in a list                                                       |

Build one in code from its default:

```rust
use xrf_material::{Material, MaterialBlend, StandardMaterial};

fn main() {
  let fence = Material::from(StandardMaterial {
    blend: MaterialBlend::Masked { cutoff: 0.5 },
    base_color_texture: Some("metal\\fence".to_owned()),
    ..StandardMaterial::default()
  });

  assert_eq!(fence.get_base_color_texture(), Some("metal\\fence"));
}
```

Textures are names, which the application resolves when the renderer asks for them.

## Checks

Run `cargo test --locked -p xrf-material` from the repository root.
