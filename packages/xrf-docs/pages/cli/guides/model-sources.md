# Edit a model

A game's model, `.ogf`, is made for drawing, not for editing. The SDK's Actor Editor and the Blender add-on for X-Ray
edit its source, an `.object`. [`xray-object decompile`](/cli/xray-object/decompile) makes an `.object` from a model
whose source you do not have, and [`xray-object compile`](/cli/xray-object/compile) makes a model from it without the
SDK.

To convert all models of a game at once, see [Edit gamedata as sources](/cli/guides/gamedata-sources).

## Decompile

```powershell
xrf-cli xray-object decompile ./gamedata/meshes/dynamics/balon/bidon.ogf --dest ./bidon.object
```

```txt
Decompiled ./gamedata/meshes/dynamics/balon/bidon.ogf into ./bidon.object: 1 surfaces, 526 points, 1032 faces (0 two-sided), 2 bones; provenance in ./bidon.object.xrf.json
```

Characters, weapons, props and static models work. Trees, particles and the geometry of levels do not; for a level, see
[Decompile a level](/cli/guides/decompile-level).

The second file, `bidon.object.xrf.json`, records how the model was made. Keep it beside the `.object`: the compile
reads it. The SDK ignores it.

### What comes back

Shape, textures, normals, bones with their physics, weights, motions and references to motion files come back as they
are in the model. These things are not in a model, so they get default values:

- the names of surfaces, which are taken from their textures;
- the game material and the compiler shader of each surface, `default`;
- the name of the mesh and the length of bones;
- the curves of a motion. It has a key at every frame instead.

**Check the game materials** before you compile. They decide how the model sounds when something hits it.

The SDK's editors work out normals again from the smoothing of edges. A model that was made in Blender can therefore
look slightly different there. It does not change if you compile it with the CLI.

## Compare with the original

Before you change the object, check that it gives the same model again. [`xray-object verify`](/cli/xray-object/verify)
compiles it without writing anything, and compares the result with the original:

```powershell
xrf-cli xray-object verify ./bidon.object --ogf ./gamedata/meshes/dynamics/balon/bidon.ogf --verbose
```

```txt
Children 1 against 1; vertices matched 1922 of 1922 (0 more but for their normal); reference faces drawn 1032 of 1032 (0 with two corners at one position)
Verification of the object: passed
```

It exits with code 3 if the engine would read something different: shape, bones, physics, motions or references. The
order of parts and triangles does not count. With `--verbose`, each difference is listed:

```txt
failure [object.skeleton] -: bones: 2 compiled, 3 in the reference
```

Vertices that differ only "for their normal" have the right place and movement, but are shaded differently. This is
common for sources that were made with an older SDK.

## Compile

```powershell
xrf-cli xray-object compile ./bidon.object --dest ./gamedata/meshes/dynamics/balon/bidon.ogf --force
```

```txt
Compiled ./bidon.object into ./gamedata/meshes/dynamics/balon/bidon.ogf: 1 children, 1922 vertices, 1032 faces (0 dropped), 2 bones, Actor Editor tangents
```

`--force` replaces the existing model, so keep a copy of the original if you want to compare with it later. An object
with bones becomes a model that can move, and one without bones a static model.

- A model with several levels of detail gets only the finest one.
- The command refuses a motion that moves the whole object by its root bone, and a face that belongs to two breakable
  parts.

### If a normal map looks wrong

Normal maps are made for one way of computing tangents. [`--tangents`](/cli/xray-object/compile#tangents) chooses it:

| Value          | Use it for                                                                                      |
| -------------- | ----------------------------------------------------------------------------------------------- |
| `auto`         | Decompiled models, whose record says how they were made. Others get `actor-editor`. The default |
| `actor-editor` | Models made with the SDK                                                                        |
| `mikktspace`   | Models made in Blender, or with normal maps from Substance and similar programs                 |

## Detail models

Grass and small effects such as lightning use `.dm` files. The same two commands convert them:

```powershell
xrf-cli xray-object decompile ./gamedata/meshes/dm/dm_lightning-01.dm --dest ./lightning.object
xrf-cli xray-object compile ./lightning.object --dest ./dm_lightning-01.dm
```

The object must have exactly one surface. Whether wind moves the model and how much its size varies is kept in the
record beside the object. Without the record, it does not move, and its size varies from 0.5 to 2. `xray-object verify`
does not read `.dm` files.
