# xray-object-rawdata

Converts single objects between the game's compiled assets and the SDK's rawdata, the tree the editors author in.
[xray-level-rawdata](../xray-level-rawdata/README.md) builds on this crate to convert whole levels.

| Direction                            | Entry point                                  |
| ------------------------------------ | -------------------------------------------- |
| OGF → editable `.object`             | `ObjectDecompiler::decompile`                |
| `.dm` detail model → `.object`       | `ObjectDecompiler::decompile_detail`         |
| Level visuals → one static `.object` | `ObjectDecompiler::decompile_level_geometry` |
| `.object` → OGF                      | `ObjectCompiler::compile`                    |
| `.object` → `.dm`                    | `ObjectCompiler::compile_detail`             |
| Compare a compiled OGF with another  | `ObjectVerifier::verify`                     |

Each conversion reads one format and writes another, so the format crates `xray-ogf` and `xray-editable-object` stay
independent of each other. The crate also exports the provenance sidecar convention (`ProvenanceSidecar`).

## Decompile an OGF

`ObjectDecompiler::decompile` turns an OGF into an `xray-editable-object` `EditableObjectFile` the Actor Editor opens.
It accepts skeletons and static visuals (`MT_NORMAL`, `MT_PROGRESSIVE`, or an `MT_HIERRARHY` holding them), and refuses
every other model type (trees, LODs, particles).

- **Surfaces.** Every OGF child becomes a surface (texture and engine shader) from its full-detail sliding window.
- **Repeated faces.** A face written twice on the same points with the same winding is dropped.
- **Two-sided faces.** A face and its mirrored copy become one face of a two-sided surface where the normals are
  inverted and the texture agrees up to whole tiles. A back mapped otherwise stays a face of its own.
- **Points.** Corners split at seams and hard edges are welded: same bits of position, same bones, weights equal within
  rounding. Two points the export's `VPack` moved onto one position stay two.
- **Weights.** Vertex links become normalised bone weights, stored in one weight map per bone.
- **Normals.** Smoothing flags (`face_smoth_flags.h`) are recovered from where welded corners' normals agree. The corner
  normals themselves go into `blender-xray`'s chunk, which the SDK does not read.
- **Skeleton.** Bones come from the bones and IK data chunks, joint limits converted back from the physics engine's
  sense.
- **Motions.** Each bone is keyed at every frame in the angles the editor keys, with the playback parameters and bone
  parts. Parts naming one bone twice are refused, as the second key run would leave another bone unanimated.

A static OGF becomes an object with flags `0` (progressive when the OGF has sliding windows), no bones, and one mesh
with UV maps named `Texture` and no weight map.

### Inferred values and provenance

Values the OGF does not store are inferred and listed in `ObjectDecompile::inferred`:

- surface names, compiler shaders and game materials (the Actor Editor's `default`);
- the mesh name (`skin`, or `mesh` for a static object);
- a skeleton's bone lengths (the SDK's 0.5);
- smoothing and the two-sided flag;
- motion curves between frames, and the length of a motion that holds one more key per bone than it declares, as
  `blender-xray` writes an action starting between frames.

`ObjectProvenance` is the sidecar beside each decompiled file, `<name>.object.xrf.json`. It records every inference, the
tangent method of the source (MikkTSpace when its description names Blender as the converter) and exact packing.
`ObjectCompileOptions::following` compiles the object back with both, and `ObjectProvenance::is_decompiled` tells a
decompiled file from an authored one.

The sidecar holds no path, time or tool version, so one source always gives the same object and sidecar.
`ObjectCompiler::compile_to_path` describes its OGF by file name, `xrf-tools` and no time
(`ObjectCompileSource::of_file`), so an object and its sidecar always compile to the same bytes.

## Detail models

`ObjectDecompiler::decompile_detail` turns a `.dm` (`xray-level`'s `DetailModel`) into a static object of one mesh and
one surface, welded by position. A `.dm` stores no normals and no mirrored copy, so every edge comes back smooth, no
surface is two-sided and no corner normals are written. Its flags and scale range, which the Level Editor keeps on the
`EDetail` entry, go into `ObjectDecompile::detail` and the sidecar.

`ObjectCompiler::compile_detail` writes a `.dm` as `EDetail::Update` and `Export` do:

- one surface, from the faces of the first mesh in order;
- the texture coordinate of each corner from its reference's first entry;
- a vertex reused where position and coordinate are within `EPS_L`;
- a face dropped when two of its corners share a vertex, or it repeats a kept face in any order, mirrors included;
- flags and scale range from `DetailParameters` (editor defaults `0` and `0.5..2`).

`ObjectCompiler::build_detail_model` gives the same model as a `DetailModel`, for `level.details`.

Verified: the SDK's 12 lightning sources compile byte for byte to vanilla's `.dm`, and each of vanilla's 12 lightning
`.dm` files decompiles and compiles back byte for byte.

## Decompile a level's visuals

`ObjectDecompiler::decompile_level_geometry` turns visuals of a compiled level into one static object, with the welding,
dropping, folding and smoothing of an OGF.

- Each `LevelVisualGeometry` holds one visual's texture, shader, vertices from `level.geom` and full-detail indices, in
  the space they are stored in (a tree's own, until its placement is applied).
- Visuals sharing a texture, shader, compiler shader and game material become one surface, and corners are welded across
  visuals.
- A result the Level Editor would refuse, under 4 points or 2 faces, comes back with each face halved.

### Normal precision

A level stores each normal component in a byte, `(n + 1) * 127.5` truncated, so the mirror of a two-sided face comes
back one step (1/127.5) off an exact negation. Level normals are compared within one step, and an OGF's float normals
within `1e-3`.

Over vanilla CoP's 22 levels at full detail, 11,692,886 mirrored corners are one step off and 36 exact. Corners sharing
a position agree exactly or differ by more than 20 steps, except 5,372 that are one step apart.

## Compile an object into an OGF

`ObjectCompiler::compile` writes an object's OGF and returns its bytes with counts (`ObjectCompile`). As in the editor's
`PrepareOGF`, an object with bones exports as a skeleton and any other as a static visual, whatever its dynamic flag
says.

### Skeleton geometry

`ObjectCompiler::build_skeleton_geometry` builds the children as the Actor Editor's `Export OGF` prepares them:

1. **Corners.** Each takes the last texture coordinate its reference names, its four strongest bone weights normalised,
   and its stored normal (`EditableMesh::corner_normals`), else the one its smoothing gives (`EditableMeshNormals`). A
   decompiled model so keeps its exporter's normals, where the Actor Editor would recompute them.
2. **Splits.** Faces go to one split per engine shader, texture and breakable part. A two-sided face is mirrored again.
3. **Packing.** Corners within a millimetre in position and normal, and `EPS_S` in texture coordinate, become one vertex
   when they share bones and weights. They are looked up through the export's grid over the object's box. Degenerate and
   repeated faces are dropped.
4. **Links.** The link count of a split is that of its widest vertex. A corner of a face following one bone is padded
   with a weightless copy.
5. **Tangents.** The export's pass (NVIDIA's MeshMender) splits a vertex where surrounding faces map the texture in
   disagreeing directions, orders vertices by first use and moves texture coordinates by whole tiles toward the origin.
   `TangentMethod` can request MikkTSpace (`bevy_mikktspace`), the basis of `blender-xray` and normal-map bakers.
6. **Limits.** A split past 65,535 vertices, which the export would overflow, is cut into children (`SplitPartition`).

`PackingMethod::Exact`, requested by the sidecar of a decompiled object, joins only corners at the same bits of
position. The export's millimetre drew fine detail together in 125 of the 1,148 models measured below.

`ObjectCompiler::build_skeleton_geometry_from_faces` starts at the splits, from faces that each follow one bone
(`SkeletonFace`), as the Build cuts a breakable part. `SkeletonGeometry::get_bone_boxes` gives the bone boxes of either
geometry, and `ObjectCompiler::write_skeleton` its OGF.

Differences from the editor, none visible in game:

- Children follow the surfaces' order in the object, where the export follows their memory addresses.
- Where the export's tangent pass divides by zero and stores infinities, the compile builds a basis from the normal.

### The OGF written

The chunks are those of the export: the header (`MT_SKELETON_ANIM` for an object with its own motions or motion
references, else `MT_SKELETON_RIGID`), the description, one child per split, bone names, parents, boxes and physics, the
class script, the LODs, and the motions or motion references.

Three deliberate departures:

- **Bone boxes** (`FlushBox`) are the smallest box flush to a face of the convex hull of every vertex linked to the
  bone, in rest space. The export fits Wild Magic's `MinBox3` around the vertices whose lowest bone it is. These boxes
  give one answer per input, are smaller than vanilla's in sum, and far fewer vertices leave them as the model animates.
  The engine uses them for culling and decals, while bullet hits test the physics shapes.
- **Triangle order** uses Forsyth's linear-speed vertex cache optimisation (`VertexCacheOrder`), where the export used
  D3DX's closed optimiser. It has as few cache misses as vanilla's order, but not its bytes.
- **Detail levels** (`ChildLevels`) are three coarser meshes for each child of a progressive object (`eoProgressive`),
  where the export writes a window for every vertex `VIPM_Convert` drops. A vertex left out by a level stays within half
  a pixel at the size where the level takes over, its texture included. Over 1,027 real children the levels keep 46, 33
  and 21% of the faces, where vanilla's keep 86, 73 and 59% at the same sizes. The children of a breakable get none.

### Static objects

A static object is built as `CExportObjectOGF` builds it:

- one child per surface, not per texture and shader, packed over the static export's grid;
- a face dropped only when degenerate;
- each corner's first texture coordinate;
- the same tangent pass, which splits and orders vertices even though the OGF stores no tangent;
- one child written as the visual itself (`MT_NORMAL`, or `MT_PROGRESSIVE` with detail levels), several as a hierarchy
  (`MT_HIERRARHY`) with the description, followed by the collision mesh the export adds.

Two mistakes of the export are not reproduced. Its second walk writes every face of a two-sided surface again, here
written once. It starts a new part at 65,535 vertices mid-surface and loses a face, where here a surface is cut after
the tangent pass.

### Motions

An object's own motions are written as `ExportMotions` writes them: every bone posed at each frame, rotation quantised
to 16 bits, translation to 8 or 16 bits within its range or held where it never changes, then the playback parameters
and the bone parts.

`PackingMethod::Exact` rounds a key to its nearest step where the export cuts it towards zero. It takes 16 bits wherever
8 would move a translation by more than a hundredth of a millimetre, and holds still only one that stays within that. A
decompiled pose already stands on its source's steps, and cutting it again dropped it by one, up to 11 mm.

A motion that moves the whole object through its root bone is refused for now.

## Verify a compile

`ObjectVerifier::verify` compiles an object and compares the result with the OGF it should replace.
`ObjectVerifier::compare` compares two OGFs already read.

| Area     | Compared                                                                                                |
| -------- | ------------------------------------------------------------------------------------------------------- |
| Model    | Model type, user data, LODs and motion references                                                       |
| Skeleton | Each bone's name, parent, order and physics                                                             |
| Motions  | Own motions by name, length and keys (within 0.01 degrees and a tenth of a millimetre), parameters      |
| Geometry | Vertices by position, normal, texture coordinate and weights, and triangles by corners in winding order |

Geometry is compared per texture and shader over all children, every layer of faces lying on one another included. A
face drawn twice counts once and its mirror separately.

Not compared: the orders the compile chooses, the spread of a surface over children, tangents, bone boxes and authoring
stamps. Progressive children are counted, but no difference: a child whose detail levels save too little is drawn whole
at any distance (`ObjectVerification::is_drawn_whole`).

`ObjectVerification` lists the differences in each area, counts what matched and tells a vertex that differs only in its
normal from one that differs more. `ObjectVerificationDurations` holds the time of each area without the compile.

Verified: of 1,148 models (two gamedata trees' meshes and level breakables, 72 of them with their own motions), 1,147
decompile and compile back equivalent, the detail models among them byte for byte. The one left is a detail model of
another exporter, whose vertices stand in an order of its own. The worst key is 0.0035 degrees and 0.04 mm off.

## Checks

Run `cargo test --locked -p xray-object-rawdata` from the repository root. The `fixtures` feature exports
`LevelHillFixture`, hilly level geometry of any size, for the benches of this crate and its dependants.
