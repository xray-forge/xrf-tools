# xrf-model-definition

The text that goes with a glTF file: what a model is, what its bones are to physics, and how its clips play. This crate
holds the three kinds of definition as types, writes them as LTX and describes them as schemas.

A glTF file holds shapes and keys, which people edit in Blender. Whatever has no shape is a definition, in the syntax of
[xrf-definition](../xrf-definition/README.md). What a game needs of them is read back through an `XraySearch` of
[xrf-vfs](../xrf-vfs/README.md).

```rust
use xrf_model_definition::{ClipDefinition, ClipSetDefinition, DefinitionText};

let walk = ClipDefinition {
  name: String::from("walk"),
  is_looped: true,
  speed: 1.0,
  blend_in: 0.25,
  blend_out: 0.25,
  is_idle: false,
  is_synchronized: false,
  has_root_motion: false,
  mask: None,
  layer: None,
  marks: Vec::new(),
};
let mut text = DefinitionText::default();

ClipSetDefinition {
  source: String::from("animations\\human\\walk.glb"),
  prefix: String::from("human_"),
  rate: 30.0,
  clips: vec![walk],
}
.write("human.walk", &mut text);

assert!(text.into_string().starts_with("[clip_set.human.walk]\n"));
```

## Kinds

`ModelSchemas::create` says what each field means, its unit and its default. Each type describes the fields it writes.

- **`model`**: the glTF file, the rig, the clip sets it plays, and the model drawn in its place from afar.

  ```ltx
  [model.human.guard]
  source = models\human\guard.glb
  rig = human
  clip_sets = [human.walk, human.rifle]

  [model.human.captain]
  source = models\human\guard.glb
  material_remaps.1 = { from = act\guard\models.model, to = act\captain\models.model }
  rig = human
  clip_sets = [human.walk, human.rifle]
  ```

  Several models may name one file. Each says with `material_remaps` which materials it draws in place of the file's.

- **`rig`**: the mass, the surface and the joint of each bone, and the masks that split the body for clips. One rig
  serves every model with the same bones.

  ```ltx
  [rig.human.masks]
  legs = [hip, thigh_left, thigh_right]

  [rig.human.bones]
  head = { surface = creatures\human_head, mass = 4 }
  head.joint = { kind = ball, angular_limit_x = [-30, 40], angular_limit_y = [-20, 20], friction = 5 }
  ```

  A bone without a joint does not move against the one above, and falls with it. A limit has its least value first. A
  rig can name only a bone of letters, digits, `_` and `-`, in lower case, so call one `hand_l` in Blender and not
  `hand.L`.

- **`clip_set`**: the clips of one glTF file. The set's fields hold for every clip, and a clip is written only where
  it differs.

  ```ltx
  [clip_set.human.walk]
  source = animations\human\walk.glb
  prefix = human_
  loop = true
  blend_in = 0.3333
  blend_out = 0.3333

  [clip_set.human.walk.clips]
  limp.speed = 0.8
  limp.marks.1 = { name = Left foot, from = 0, to = 0.55 }
  ```

`clip_sets` takes a group by the start of its name: `human` stands for `human.walk` and `human.rifle`, so a mod adds a
file of clips to a group without a change to any model.

## What a game reads

`ModelDefinitions::read_layer` reads the definition files under `definitions/models`, at any depth, and
`ModelDefinitions::read` the models in them. `models` holds only what Blender edits. A definition is known by its
header, so its file may have any name and hold several.

A game and its mods are one layer. A mod's file hides the game's of the same path, with everything declared there. A mod
changes a model by a patch, `![model.actors.guard]`, in a file of another path, and cannot delete or declare it anew.

`ModelDefinitions::get` tells what a model is drawn from: its `source` and the materials it replaces, as a
`ModelSource`. `ModelName::of_place` gives a model's name for the place of its file: `models\actors\guard` is
`actors.guard`. A name has only the characters that a header allows, so two places may come out as one name.

A `ModelSource` also names the rig and the clip sets of the model. `ModelDefinitions::list_clip_sets` returns those sets
as `ClipSetSource`, each once: in the order the model names them, and within a group by name.
`ClipSetSource::find_clip` tells how one clip of the file plays, by its name there. A clip that the text does not
describe plays as its set says, and one without the set's `prefix` is not of the set. Of several
sets of one file, the one with the longest prefix that fits has the clip.

`ModelDefinitions::get_rig` returns a rig as a `RigDefinition`, which is also what writes one. A value that the schemas
refuse is as if it were left out.

A model that the schemas refuse is reported, and still there when its `source` reads.

## Checks between files

The schemas check one definition at a time, and that a rig or a model it names is there. They do not check a name in
`clip_sets`, `mask` or `layer_bone`, nor whether the glTF file has the bones, the clips and the materials that the text
names, or whether two masks of a rig share a bone. `xrf-cli model verify` does.

`HitShapeKind` holds the names of the hit shapes in a glTF file, which the importer writes and the check reads.

`xrf-definition` checks a tree of these files with the schemas. `LtxSchemaWriter` writes them as a file for
`xrf-cli ltx verify --schemas`.

## Checks

Run `cargo test --locked -p xrf-model-definition` from the repository root.
