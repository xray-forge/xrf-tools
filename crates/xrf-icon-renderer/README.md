# xrf-icon-renderer

Draws inventory icons from item models on a transparent background. The editor preview, the command line and the game
all draw through it, so the same settings give the same picture in each.

| Type                | Role                                                                                |
| ------------------- | ----------------------------------------------------------------------------------- |
| `SceneModel`        | A model read with its surfaces, motions and references, and its bounds              |
| `IconModel`         | The part of a model an icon shows: the item's model, or a weapon without its addons |
| `ModelScene`        | One model at the origin under open sky, as a world the renderer draws               |
| `IconView`          | Rotation, lens and margin, with the starting view for each item category            |
| `IconPreset`        | A starting look: `neutral`, `warm` or `dark_metal`                                  |
| `IconRenderConfig`  | How the configs draw an item: view, look, model and hidden bones                    |
| `ModelShape`        | Model extent along each axis, which picks the view                                  |
| `ModelRest`         | Whether a model stands upright or lies on its back, judged by its shape             |
| `IconQuality`       | Pixels per cell, texture LOD and texture filtering                                  |
| `IconSettings`      | A view, a look and a quality: one capture request                                   |
| `IconPicture`       | Receives a captured picture and encodes it as `.dds` or `.png`                      |
| `IconFingerprint`   | A hash of every input of an icon, which names a cached icon on disk                 |
| `IconRenderer`      | Draws icons one at a time in a hidden viewport of a running renderer                |
| `OffscreenRenderer` | A windowless renderer for a host that runs none                                     |
| `ModelFiles`        | The file tree models are read from                                                  |
| `ItemTree`          | A model tree with the items its configs declare                                     |
| `ItemRenders`       | Which items are drawn and how, from the configs or a caller; draws them one by one  |
| `ItemIconSettings`  | An item with its configured render and its category default                         |
| `ItemRenderEdit`    | Writes item render settings into the configs through a save's `LtxTreeEditor`       |
| `ItemRenderChange`  | One item's new render, with the render its configs held when read                   |

## Drawing an icon

An icon measures the item's cells times `IconQuality::density` pixels, so one model gives icons at any resolution. The
default quality is the best available: 200 pixels per cell (4 times the game's 50-pixel cell), full-size textures and
the default texture filtering. It ignores the renderer's own settings, so viewport quality never changes an icon.

Choose the entry point by the renderer the host already runs:

- A host showing the model in a viewport captures it there and reads the result with `IconPicture`.
- A host running a renderer for something else, as the game does, passes it to `IconRenderer::attach`. Icons draw in a
  viewport of their own while the other viewports keep drawing.
- A host with no renderer starts `OffscreenRenderer`. It needs a GPU but no display.

The first icon waits for the pipelines to compile: seconds on a machine with a warm driver cache, tens of seconds on one
without. A renderer captures one picture at a time, so hosts drawing icons from several places share one lock through
`IconRenderer::with_turn`.

## Which model an item is drawn from

An item names its model as X-Ray does, and `SceneModel::read` takes the one that the game draws for that name
(`SpawnVisualReader` of [xrf-level-source](../xrf-level-source/README.md)): our glTF model, with the materials that its
definition replaces and the pictures that it brings, or X-Ray's `.ogf`. Its clips are not read. A model that is refused
is an error here, where a level draws a box for it. `SceneModel::read_gltf` reads one glTF file, whatever a definition
tells of it.

## How configs draw an item

An item starts from its category's view and look in code (`IconRenderConfig::of_item`):

- An outfit or helmet is seen from its front. Where its model lies on its back, the front faces up.
- A long model in wide cells is laid along them, whatever its category.
- Ammo is lit at 0.8 of the default light.
- An artefact's glow is 3 times the default, and its fill and rim lights take the colour it emits
  (`trail_light_color`).

`ModelShape` decides the outfit and long-model cases from the model's bounds.

`[inv_icon_render_defaults]` changes this for a whole category. Each key is a category in snake case
(`ItemCategory::get_key`, such as `outfits_light`), and each value is a section name or `none`. `none` keeps the
category's sheet icons. `ItemList::of_configs` refuses a key that names no category.

```ini
[inv_icon_render_defaults]
artefacts = icon_artefacts
ammo = none

[icon_artefacts]
glow = 2
```

An item's `inv_icon_render` names a section that overrides any part of that. Several items may name one section:

```ini
[wpn_ak74]
inv_icon_render = icon_rifle_dark

[icon_rifle_dark]
look = dark_metal
yaw = 112
rim_intensity = 5
```

| Key                                                | Meaning                                                                    |
| -------------------------------------------------- | -------------------------------------------------------------------------- |
| `visual`                                           | The model drawn, named as an item's `visual` is; the item's own by default |
| `hide_bones`                                       | Comma-separated bones left out, with every bone under them                 |
| `yaw`, `pitch`, `roll`, `field_of_view`, `margin`  | Angles and lens in degrees (lens 0 is orthographic); margin as a share     |
| `look`                                             | The starting preset: `neutral`, `warm` or `dark_metal`                     |
| `key_*`, `fill_*`, `rim_*`                         | A light's `angle`, `elevation`, `intensity` and `color`                    |
| The rest of `RenderObjectLook`, such as `contrast` | One look value, applied over the preset wherever it stands in the section  |

Every key is optional. `inv_icon_render = none` keeps the item from being drawn from its model, as the category's `none`
does for items that name no section; `IconRenderConfig::read_item` then returns `None`. Reading fails on a missing
section, an unknown key, or a value of the wrong type or out of range, and the error names the section and the item.
`IconView` and `RenderObjectLook` describe their own settings (`xrf-setting-schema`), so a new field becomes a key with
no code change.

`IconRenderConfig::write_section` writes the whole view and only the look values the preset does not already hold.
Numbers are written in short form (`63`, `1.9`).

## Saving render settings

`ItemRenderEdit::apply` writes `ItemRenderChange` values in order:

- If the item names a section that draws no other item and inherits no fields, that section is edited in place. Only
  the changed fields are written, each on its existing line (`IconRenderConfig::list_edits`).
- Otherwise it writes `icon_<item>` beside the item, holding only what differs from the item's render without it, and
  points `inv_icon_render` at it.

Items inheriting from the changed item follow it unless they name their own section. `apply` fails when:

- the item does not exist, or appears twice in one call;
- its configs changed since they were read;
- the target section draws another item, inherits fields, or holds keys that are not render settings;
- a changed file does not round-trip as Windows-1251.

## Limits

An icon shows only the item's model: no particles of an artefact, and no outfit as worn.

## Checks

Run `cargo test --locked -p xrf-icon-renderer`. The test that draws icons runs only on macOS and is skipped without a
GPU.
