# xrf-icon-renderer

Draws inventory icons from models: the model alone on a transparent background, turned and lit as asked. The editor
draws its icon preview with it and the command line whole folders of icons, so the same settings give the same picture
in both.

| Item           | What it is                                                                               |
| -------------- | ---------------------------------------------------------------------------------------- |
| `SceneModel`   | A model read with its surfaces, motions and references, and what it measures             |
| `IconModel`    | What of a model its icon shows: an item's own, a weapon bare of addons                   |
| `ModelScene`   | That model at the origin under open sky, as a world the renderer draws                   |
| `IconView`     | How the model is turned and fills the picture, with the view each kind of item starts at |
| `IconPreset`   | A named look to start from: neutral, warm or dark metal                                  |
| `IconSettings` | A view, a look and the pixels a cell takes, as one capture to ask for                    |
| `IconPicture`  | Waits for a capture's picture, and encodes it as a texture or a PNG                      |
| `IconRenderer` | A renderer of its own with no window, drawing one icon after another                     |

An icon is as large as the item's cells times `IconSettings::density`, so one model gives icons of any resolution. A
host that already shows the model in a viewport captures it there and reads the picture with `IconPicture`; one that
shows none uses `IconRenderer`, which needs a GPU and no display. Its first icon waits for the pipelines to compile:
seconds on a machine that has drawn before, tens of seconds on one that has not.

What is not drawn: an artefact's particles, and anything its item's model does not hold, such as a suit as it is worn.

## Checks

Run `cargo test --locked -p xrf-icon-renderer`. Drawing needs a GPU, so its tests cover everything around it.
