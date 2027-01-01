# xrf-cli-model

The `model` commands of `xrf-cli`, for glTF models.

| Command         | Purpose                                                                           |
| --------------- | --------------------------------------------------------------------------------- |
| `import-xray`   | Turns X-Ray models and motion banks into glTF files with definitions and textures |
| `info`          | Prints what is in a glTF model, as text that Git can compare                      |
| `verify`        | Checks glTF models for what an export breaks, and against their definitions       |
| `link-textures` | Replaces the copies of textures that an export put into a model by references     |

## Edit a model in Blender

Blender's defaults add a cube to the model, move the keys of clips off their frames and copy the textures, so:

1. Start from a new file for each model, and delete the cube, the camera and the light in it.
2. For clips, set the scene's frame rate to the `rate` of the clip set, which is 30 in an import. Set it before the
   import, as Blender turns the times of keys into frames while it reads them.
3. Import the file, and export it over itself in its own format. For a `.gltf` that is glTF Separate with Keep Original
   on.
4. After a `.glb`, run `link-textures` on it, as Blender puts a copy of the textures in. A picture that you painted
   stays in the file, and the game draws it.
5. Run `verify` on the file. It reports a cube, keys off their frames and copied textures.

`verify` does not see a frame rate that was set after the import. The clips then come out shorter, at 24/30 of their
length with Blender's default rate, and pass. Take the old file back and start again.

## See what changed in Git

A `.glb` is binary, so Git only says that it changed. `info` prints its parts, materials, bones, hit shapes and clips
as text, and Git can compare that instead. Name the files in `.gitattributes`:

```gitattributes
*.glb diff=glb
```

Then set the command once in each clone, since Git takes no commands from a repository:

```sh
git config diff.glb.textconv "xrf-cli model info"
```

`git diff`, `git show` and `git log -p` then show the lines that changed, here a clip whose hand moves further:

```diff
-  wpn_ak74_ak74_reload1: 4.367 s, 21 nodes, turning 714 degrees and moving 2.92 m
+  wpn_ak74_ak74_reload1: 4.367 s, 21 nodes, turning 714 degrees and moving 2.97 m
```

- Places and lengths are in the file's own space, in metres. A bone, or a node such as a muzzle, stands against the bone
  it is on, and a part or a hit shape in the scene. A clip's degrees and metres are the sum over its nodes, from key to
  key.
- Things are listed by name, as Blender reorders them. The first export from Blender still changes the program's name,
  the numbers of vertices, the length of a clip that is one pose, and here and there a last digit.
- Numbers are rounded, to the millimetre for a place, and only what is printed is compared. A smaller edit does not show,
  nor does one of normals, of the weights of a skin, of scale keys, or of a material beyond its name and the picture of
  its base colour. Git then names the file and shows no lines.
- Files in Git LFS take `diff=glb` in place of `diff=lfs`, and are compared by what is in them.
- A file that does not read, such as one exported with Draco compression, stops `git diff` with an error.
  `git diff --no-textconv` goes past it.
- A `.gltf` is text already. Git cannot run the command on it, as it hands over a copy without the `.bin`.
- The websites of Git hosts do not run the command.

`--json` prints the same unrounded, and the number of keys of each clip.

## Search further roots

The other commands look in the tree of their input first, then in each `--root` in the order given. A root may be an
installation with archives. One that is not there, or has an archive that does not open, is an error, and nothing is
written.

## Import from X-Ray

`import-xray` writes a tree of its own: a model at `models/<path>.glb`, what is said of it at
`definitions/models/<path>.ltx`, and its textures under `textures/`. It takes one OGF or OMF, or a directory of them,
all from one game data tree. A model that is beside a level stays there, as `levels/<level>/<path>.glb`. Textures, the
motion banks that a model plays and the skeletons that motions move are looked for in that tree, then in each `--root`.
A motion bank of over 100 motions becomes a directory of files.

`--format` chooses the form, and every other command takes both:

- `glb`, the default, is one file, so nothing can be lost when it is moved or sent.
- `gltf` is a text with its arrays in a `.bin` file beside it, so a version control system shows what changed in
  materials, bones and nodes. A model is always moved with its `.bin`.

This page writes `.glb` for either.

The `.ltx` names a model's file, rig and clip sets, or tells how each clip of a bank plays. A rig has a file of its own
beside it, `<name>.rig.ltx`. The models of one run that share a rig name that of the first by path, and a model imported
alone has its own. A model's user data goes to `<name>.user_data.ini` there, in UTF-8. The game finds a definition by
its header, so these files may be renamed, moved about under `definitions/models` and joined. A forced import writes
them at their first places again, so delete the moved ones before it.

Definitions are named by the path, in lowercase letters, digits, `_` and `-`. Of two files whose names come out equal,
such as `gun 1.ogf` and `gun_1.ogf`, the second is reported and left out. So is a `gun.rig.ogf` beside `gun.ogf`, whose
definitions would take the file of the other's rig.

Of models that differ in materials alone, only the first by path gets a glTF file. The others are variants: their `.ltx`
names that file and the materials to draw instead, and has a rig, clips and user data as any model's.

```ltx
[model.actors.medic]
source = models\actors\guard.glb
material_remaps.1 = { from = act\guard\models.model, to = act\medic\models.model }
```

The game draws a variant wherever a visual of its name stands. An edit of the shared file changes all of them. To give a
variant a shape of its own, export the edited model to a file of its own, and name that in the variant's `source`.

A model whose own glTF file is at the destination already gets it again in a forced run and is no variant, since models
outside the run may use that file. Import into an empty directory to have files shared anew. A forced import of some
models alone replaces their files, or removes them when it writes the other form. It warns of each model outside the run
that takes one. It also names every definition that was in an `.ltx` it replaced or removed and that it did not write
again, such as one that you joined into it.

Sources that sit in no tree go under `models/` as they lie below the input. One that cannot be imported is reported and
the others are still written.

A motion bank that would be written over a model or another bank, such as `door.omf` beside `door.ogf`, is reported and
left out.

Unforced, the run writes nothing when a model, a file of clips or a text of theirs is already there, or a texture that
differs from the one to copy. With `--force` it replaces those that differ from what it writes, and leaves the others
untouched. It also removes a model's files in the other form, the files, each with its `.ltx`, that an earlier import
wrote for a bank that is now split otherwise, and the rig or user data of a model that has none now. A bank's file that
an editor saved since is not removed, nor is its `.ltx`. A forced run does not look for other edits, of a model, an
`.ltx` or user data, so commit them first.

[xrf-model-xray-import](../../../../crates/xrf-model-xray-import/README.md) converts the models and motions and writes
them. This crate owns the arguments, the search for the files of the input and their tree, and how the report is shown.
`xrf-game import-xray-definitions` converts all models of a game's tree in the same way, but copies no textures.

## Check after an edit

`verify` takes one `.glb` or `.ltx`, or a directory of them, all from one game data tree. It reads every definition of
the tree and of each `--root`, so that names resolve, and reports what is wrong with the input alone: its files, and the
definitions of a `.glb` of it and of the rig of such a model, wherever they are in the tree. An `.ltx` of the tree that
does not parse is reported for any input, since it may hold one of those. A fault that is only in a `--root` is not
reported. A definition file is an `.ltx` under `definitions/models`, or one elsewhere with a header of
the kind `model`, `rig` or `clip_set`. As in the game, a file of the tree hides one of its path in a `--root`, and a mod
may patch a model of the game but not declare it anew. Each glTF file is checked with its own materials, also when
variants alone draw it.

A failure is what the game cannot use. It draws a box for a model that it refuses, and `model.refused` tells why in the
game's own words, since both read the file by
[xrf-model-gltf-import](../../../../crates/xrf-model-gltf-import/README.md), which lists the reasons. The other rules
hold a file against its definitions.

| Rule                     | What is wrong                                                         |
| ------------------------ | --------------------------------------------------------------------- |
| `model.unreadable`       | The file or an array in it does not read                              |
| `model.refused`          | The game refuses the model, one of its hit shapes or one of its clips |
| `model.missing-bone`     | A rig, a mask or a layer names a bone that is not there               |
| `model.joint-limit`      | A limit of a joint has its greatest value first                       |
| `model.missing-material` | A model replaces a material that its file does not have               |
| `model.unknown-material` | A model puts in a material that is not named `<texture>\<shader>`     |
| `model.foreign-clip`     | A clip's name does not start with the prefix of the file's clip set   |
| `model.clip-rate`        | Keys are between the frames of the set's `rate`                       |
| `model.missing-clip`     | The text describes a clip that is not there                           |
| `model.missing-source`   | A definition names a file that is not there or is no glTF file        |
| `model.missing-mask`     | A model that plays the clip set has no rig, or one without its mask   |
| `model.unreadable-image` | A picture that a material is drawn with is no PNG or JPEG, or too big |

A warning is a likely mistake:

| Rule                      | What is wrong                                                                                   |
| ------------------------- | ----------------------------------------------------------------------------------------------- |
| `model.undescribed`       | No definition names the file                                                                    |
| `model.unread-definition` | A definition file is not under `definitions/models`, where the game reads them                  |
| `model.unlisted-bone`     | A bone has a hit shape and the rig does not list it, so it has no mass, surface or joint        |
| `model.shared-bone`       | Two masks of a rig have one bone                                                                |
| `model.missing-texture`   | The texture of a material is not in the tree or a root, and the file has no picture for it      |
| `model.embedded-image`    | An export put copies of textures into the file or beside it, which `link-textures` replaces     |
| `model.unused-image`      | A picture is no base colour of a material, written as text or named by no path: it is not drawn |
| `model.texture-transform` | A texture is moved, turned or scaled on its UV map, which the game does not do                  |
| `model.late-clip`         | A clip has no key at its start                                                                  |
| `model.clip-target`       | A clip moves what is no bone                                                                    |
| `model.missing-clip-set`  | A model plays a clip set that nothing declares                                                  |
| `model.unchecked-names`   | A definition file of a `--root` does not parse, so names between definitions were not looked up |

`model.definition` carries the issues that the schemas of
[xrf-model-definition](../../../../crates/xrf-model-definition/README.md) find, each with its own severity.

A `.001` that Blender adds to the name of a material does no harm, so it is not reported.

## Bring pictures in the model

A material may be coloured by a PNG or a JPEG in the model's file, or in a file beside it, of up to 8,192 texels a side.
The game draws it in place of the texture that the material names. The shader and the bump map are still found by that
name, so a model made from nothing needs a material named `<texture>\<shader>` too, but no such texture.

- An image that names a file under `textures` is a reference, and the material's texture is drawn. A DDS has to be
  there, as one beside the model is not read.
- The picture lies on the UV map that its material picks.
- A variant that replaces the material draws the texture of the new one.
- A picture is mostly kept uncompressed in the memory of the graphics card, where it takes four to eight times as much
  as a DDS texture of its size. Use a texture for what several models share.

## Put texture references back

`link-textures` changes files in place, and `--dry-run` only reports. It replaces a picture by a reference to the
texture that its material names, when that is found and no colour differs by more than 2 of 255. Alpha is compared too,
unless the picture is fully opaque, as Blender drops the alpha that a material does not use. So a picture that was
painted on stays, with a warning, and the game draws it. One that is no base colour, such as a normal map, stays too. A
picture beside a reference stays without a warning, as the reference counts.

The texture may be a `.png` of the sources. The game draws a `.dds` alone, so it has to be compiled first.

Blender's defaults copy the textures beside a `.gltf`. Their references are replaced too, and the copies that the model
does not name any more are listed. They are not removed, as another model may name them.

Everything else in the file is kept. A file with data that might not survive, such as an extension the command does not
know, is reported and left as it was. So is a `.gltf` whose arrays would change while another file of the tree keeps its
own in the same `.bin`.

A reference is a path in the model's own tree. When the texture is only in a `--root`, the command says so: the game
finds it there, but Blender does not.

## Checks

Run `cargo test -p xrf-cli-model` from the repository root.
