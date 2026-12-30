# Level compilers

[`xray-level compile`](/cli/xray-level/compile) has compilers of its own in place of the SDK's xrLC, xrDO_Light and
xrAI. This page explains what they do, how to choose the quality of the light and how the result compares with the
SDK's. [Build and compile a level](/cli/guides/build-level) shows how to run them.

## Steps

| Step       | Reads                                          | Writes                                                              | In place of |
| ---------- | ---------------------------------------------- | ------------------------------------------------------------------- | ----------- |
| `geometry` | `build.prj`                                    | `level`, `level.geom`, `level.geomx`, `level.cform`, lightmap files | xrLC        |
| `light`    | `build.prj`                                    | The light of the geometry, trees, lightmaps and terrain             | xrLC        |
| `details`  | `build.details`, `build.cform`, `build.lights` | `level.details`, the grass and its light                            | xrDO_Light  |
| `ai`       | `build.aimap`, `build.cform`                   | `level.ai`, the AI map                                              | xrAI        |

`xray-level build` writes the first inputs. `geometry` also writes `build.cform` and `build.lights` for the later steps.
The game reads none of the `build.*` inputs.

Steps run in this order, whatever order you name them in.

## Quality of the light

[`--quality`](/cli/xray-level/compile#quality) takes one of two values:

| Quality | Lights                                                                                                                                    |
| ------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `scene` | With the sun, the lightmap density and the samples of the scene's build options. The default                                              |
| `draft` | With a simpler sun, lightmaps of 3 pixels a metre, and one sample for each pixel and for each vertex of a tree. The sky stays the scene's |

For the best result, raise the build options of the scene in the Level Editor and compile with `scene`.

The scene's build options have a quality of their own, draft or high. It decides other things, as in the SDK: whether
distant geometry gets simpler, and whether terrain gets its own light textures. `--quality` changes neither.

## Graphics card or processor

`light`, `details` and `ai` trace rays through the level. By default they use the graphics card if it supports ray
tracing, and the processor otherwise. The output names what each step used, and a warning says why the graphics card was
not used.

- [`--backend cpu`](/cli/xray-level/compile#backend) gives the reference result. Use it when two compiles must match
  exactly, or when results on different computers must be the same.
- `--backend gpu` stops with an error if the graphics card cannot trace rays.

The light of the two results differs at a few points in a thousand, by a few steps of brightness.

These times give an idea of how long a `draft` compile takes. They are for the steps `geometry`, `light` and `ai`, on a
computer with a 16-core processor and a GeForce RTX 5080:

| Level                                                | Graphics card | Processor |
| ---------------------------------------------------- | ------------- | --------- |
| `labx8`, underground, 7 thousand nodes in the AI map | 4 s           | 3 s       |
| `jupiter`, outdoors, 1.5 million nodes in the AI map | 54 s          | 63 s      |

With `scene`, the time depends on the scene's build options and can be longer.

## The AI map

The `ai` step also works out the cover at each node, that is, how open it is in four directions for someone who stands
or crouches. It traces that against the level's geometry, so it needs the result of `geometry`.

To compile the AI map before the geometry, add `--ai-covers none`. The step then needs only the files of
`xray-level build`, and sets the cover of every node to 0.

A `level.ai` replaced with `--force` keeps its identity if the nodes and links are the same. If they changed, it gets a
new one, and the game's spawn has to be [built again](/cli/guides/build-level#update-the-game-s-spawn).

## Differences from the SDK

The compilers were compared with those of SDK 0.7 on the same input:

| Part                        | Result                                                                                |
| --------------------------- | ------------------------------------------------------------------------------------- |
| Triangles, sectors, portals | The same                                                                              |
| Lightmaps                   | Differ as little as two runs of xrLC on one level                                     |
| Grass                       | All but a few places have exactly the same light, the others differ by one step of 16 |
| AI map                      | The same nodes and links. Few covers differ, by one step of 16                        |

Some differences are intended:

- The collision in `level.cform` is not simplified, as xrLC does above draft quality. The game collides with every
  triangle of the scene.
- Triangles are grouped into visuals a little differently, because the lightmaps are arranged differently.
- On the processor, a compile gives the same grass and AI map every time. The SDK's results depend on the order in which
  its threads finish.
