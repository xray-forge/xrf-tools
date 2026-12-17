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
| `IconSettings`      | A view, a look and the pixels a cell takes, as one capture to ask for                    |
| `IconPicture`       | Waits for a capture's picture, and encodes it as a texture or a PNG                      |
| `IconFingerprint`   | What an icon kept on disk is named by: the hash of all it is drawn from                  |
| `IconRenderer`      | Draws one icon after another through a renderer its host gives it, in no window          |
| `OffscreenRenderer` | A renderer with no window, for a host that runs none                                     |
| `ModelFiles`        | The tree models are read from                                                            |

An icon is as large as the item's cells times `IconSettings::density`, so one model gives icons of any resolution. A
host that already shows the model in a viewport captures it there and reads the picture with `IconPicture`. One that runs
a renderer for something else, as the game does, gives it to `IconRenderer::attach`, which draws in a viewport beside
its own. One that runs none starts `OffscreenRenderer`, which needs a GPU and no display; its first icon waits for the
pipelines to compile: seconds on a machine that has drawn before, tens of seconds on one that has not.

What is not drawn: an artefact's particles, and anything its item's model does not hold, such as a suit as it is worn.

## Checks

Run `cargo test --locked -p xrf-icon-renderer`. Drawing needs a GPU, so its tests cover everything around it.
