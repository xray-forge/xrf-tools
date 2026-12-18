# xrf-icon-renderer

Draws inventory icons from models: the model alone on a transparent background, turned and lit as asked. The editor
draws its icon preview with it, the command line whole folders of icons, and the game its inventory, so the same
settings give the same picture in each.

| Item                | What it is                                                                               |
| ------------------- | ---------------------------------------------------------------------------------------- |
| `SceneModel`        | A model read with its surfaces, motions and references, and what it measures             |
| `IconModel`         | What of a model its icon shows: an item's own, a weapon bare of addons                   |
| `ModelScene`        | That model at the origin under open sky, as a world the renderer draws                   |
| `IconView`          | How the model is turned and fills the picture, with the view each kind of item starts at |
| `IconPreset`        | A named look to start from: neutral, warm or dark metal                                  |
| `IconRenderConfig`  | How configs draw an item's icon: its view, its look, the model and what of it is hidden  |
| `ModelRest`         | Whether an item's model stands or lies on its back, told by its shape                    |
| `IconQuality`       | The pixels a cell takes and how the model's textures load and are sampled                |
| `IconSettings`      | A view, a look and a quality, as one capture to ask for                                  |
| `IconPicture`       | Waits for a capture's picture, and encodes it as a texture or a PNG                      |
| `IconFingerprint`   | What an icon kept on disk is named by: the hash of all it is drawn from                  |
| `IconRenderer`      | Draws one icon after another through a renderer its host gives it, in no window          |
| `OffscreenRenderer` | A renderer with no window, for a host that runs none                                     |
| `ModelFiles`        | The tree models are read from                                                            |
| `ItemTree`          | Such a tree with the items its configs declare                                           |
| `ItemRenders`       | Which of its items are drawn and how, as its configs or a caller say; draws one by one   |
| `ItemIconSettings`  | An item, how its configs draw it and how any of its kind is drawn                        |
| `ItemRenderEdit`    | Writes how items are drawn into their configs, through the `LtxTreeEditor` of a save     |
| `ItemRenderChange`  | What one of them is to be drawn as, and what its configs said when it was read           |

An icon is as large as the item's cells times `IconQuality::density`, so one model gives icons of any resolution. Its
quality is the best unless asked otherwise and never the renderer's own settings, so the same icon comes out of a game
or an editor drawing at any. A host that already shows the model in a viewport captures it there and reads the picture
with `IconPicture`. One that runs a renderer for something else, as the game does, gives it to `IconRenderer::attach`,
which draws in a viewport beside its own. One that runs none starts `OffscreenRenderer`, which needs a GPU and no
display; its first icon waits for the pipelines to compile: seconds on a machine that has drawn before, tens of seconds
on one that has not.

## How configs draw an item

An item starts from its category's view and look in code (`IconRenderConfig::of_item`). An outfit or helmet is seen
from its front, which faces up where its model lies on its back, and a long model in wide cells is laid along them:
`ModelShape` tells both by the model's bounds. Ammo is lit more dimly, and an artefact's glow is kept stronger, its fill
and rim in the colour of the light it gives off (`trail_light_color`).

The configs may change that for a whole category: `[inv_icon_render_defaults]` names a section per category, keyed in
snake case (`ItemCategory::get_key`, such as `outfits_light`), or `none` to keep its items' pictures. A key naming no
category is refused when the configs are read (`ItemList::of_configs`).

```ini
[inv_icon_render_defaults]
artefacts = icon_artefacts
ammo = none

[icon_artefacts]
glow = 2
```

A section the item names in `inv_icon_render` then changes any part of that, and several items may name one:

```ini
[wpn_ak74]
inv_icon_render = icon_rifle_dark

[icon_rifle_dark]
look = dark_metal
yaw = 112
rim_intensity = 5
```

| Key                                                | What it decides                                                              |
| -------------------------------------------------- | ---------------------------------------------------------------------------- |
| `visual`                                           | The model drawn, named as an item's `visual` is; the item's own unless given |
| `hide_bones`                                       | Bones left out with all that hangs from them, comma-separated                |
| `yaw`, `pitch`, `roll`, `field_of_view`, `margin`  | How the model is turned and fills the picture (`IconView`)                   |
| `look`                                             | The preset the look starts from: `neutral`, `warm` or `dark_metal`           |
| `key_*`, `fill_*`, `rim_*`                         | A light's `angle`, `elevation`, `intensity` and `color`                      |
| The rest of `RenderObjectLook`, such as `contrast` | One value of the look, over the preset wherever the two stand in the section |

`inv_icon_render = none` keeps an item from being drawn so, as its category's `none` does unless the item names a
section, and `IconRenderConfig::read_item` then answers none. It refuses a section the configs lack, an unknown key, and
a value of the wrong kind or past its bounds, naming the section and the item. A new setting of `IconView` or
`RenderObjectLook` is a key of the section with no more code: both describe themselves (`xrf-setting-schema`).
`write_section` writes the section back whole, only what its look's preset does not say already, and numbers as a person
writes them (`63`, `1.9`).

`ItemRenderEdit::apply` saves such settings. It changes the section the item names where no other item is drawn by it,
only the fields read otherwise and each in its own line (`IconRenderConfig::list_edits`), and otherwise adds
`icon_<section>` beside the item, holding what differs from how the item is drawn without it. It refuses a section that
inherits fields or is something else too, and a file that is not Windows-1251. An item inheriting from the changed one
follows it unless it names its own.

What is not drawn: an artefact's particles, and anything its item's model does not hold, such as a suit as it is worn.

## Checks

Run `cargo test --locked -p xrf-icon-renderer`. Drawing needs a GPU, so its tests cover everything around it.
