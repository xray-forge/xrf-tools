# xrf-object-rawdata

Converts single objects between the game's compiled assets and the SDK's rawdata, the tree the editors author in. Whole
levels are [xrf-level-rawdata](../xrf-level-rawdata/README.md)'s, which builds on this crate.

| Direction                            | Entry point                                  |
| ------------------------------------ | -------------------------------------------- |
| OGF → editable `.object`             | `ObjectDecompiler::decompile`                |
| `.dm` detail model → `.object`       | `ObjectDecompiler::decompile_detail`         |
| Level visuals → one static `.object` | `ObjectDecompiler::decompile_level_geometry` |
| `.object` → OGF                      | `ObjectCompiler::compile`                    |
| `.object` → `.dm`                    | `ObjectCompiler::compile_detail`             |
| Compare a compiled OGF with another  | `ObjectVerifier::verify`                     |

It sits beside the format crates because each conversion reads one format and writes another, so `xrf-ogf` and
`xrf-editable-object` stay independent of each other.

The crate root exports the object compiler, decompiler and verifier, the data they take and return, and the sidecar
convention (`ProvenanceSidecar`).

## Decompile an OGF

`ObjectDecompiler::decompile` turns an OGF into an `xrf-editable-object` `EditableObjectFile` the Actor Editor opens.

- Accepted: skeleton OGFs, and static ones (`MT_NORMAL`, `MT_PROGRESSIVE`, or an `MT_HIERRARHY` holding them).
- Refused: every other model type (trees, LODs, particles).

It undoes what the editor's `Export OGF` did:

**Surfaces and faces.**

- Every OGF child becomes a surface (texture and engine shader), taking only its full-detail sliding window.
- A face written twice on the same points with the same winding is dropped: the static export walks a two-sided
  surface's faces twice.
- A face written twice with the copy mirrored, its normals inverted and its texture where the first one's is, whole
  tiles aside, becomes one face of a two-sided surface. A back mapped otherwise stays a face of its own.

**Points and weights.**

- Corners split at seams and hard edges are welded back into points: same bits of position, same bones, weights equal
  within rounding. Two points the export's `VPack` moved onto one position stay two.
- Each vertex's links (padded to its child's layout) become the bones its point follows and their weights, normalised
  as the export left them, and from those one weight map per bone.

**Normals.**

- Per-face smoothing flags (`face_smoth_flags.h`) are recovered from where welded corners' normals agree, for the SDK.
- The corners' own normals go into `blender-xray`'s corner normals chunk, which the SDK does not read.

**Skeleton and motions.**

- Bones come from the bones and IK data chunks, with joint limits converted back from the physics engine's sense.
- The OGF's own motions become the object's: each bone keyed at every frame, rotations turned back into the angles the
  editor keys, plus how each motion plays and the bone parts it plays on. Parts naming one bone twice are refused,
  naming it, as the export refuses them: the second key run would overwrite the first and leave a bone unanimated.

A static OGF becomes a static object laid out as the SDK lays one out: object flags `0` (progressive when the OGF has
sliding windows), no bones, and one mesh whose UV maps are named `Texture`, with no weight map.

### Inferred values and provenance

What the OGF does not store is inferred and listed in `ObjectDecompile::inferred`:

- surface names, compiler shaders and game materials (the Actor Editor's `default`);
- the mesh name (`skin`, or `mesh` for a static object);
- a skeleton's bone lengths (the SDK's 0.5);
- smoothing and the two-sided flag;
- for an animated model, its motions' curves between frames, and for a motion holding one more key per bone than it
  declares (`blender-xray`'s, for an action starting between frames), its length from its keys.

`ObjectProvenance` is a sidecar written beside each decompiled file, so it is never mistaken for an authored one. It
records every inference, the tangent method the source was made with (MikkTSpace when its description names Blender as
the converter), and that the object packs exactly. `ObjectCompileOptions::following` compiles it back with both, and
`ObjectProvenance::is_decompiled` tells a decompiled file from an authored one. A compile reads it, so it names no path,
time or tool version: the same source gives the same object and sidecar wherever and whenever it is decompiled. Its name
follows `ProvenanceSidecar`: the `.xrf.json` suffix beside the file.

`ObjectCompiler::compile_to_path` describes its OGF likewise (`ObjectCompileSource::of_file`): the object's file name,
`xrf-tools` and no time, so the same object and sidecar always give the same bytes.

## Detail models

**Decompile.** `ObjectDecompiler::decompile_detail` turns a `.dm` (`xrf-level`'s `DetailModel`) into a static object
with one mesh and one surface: its engine shader and texture, and its triangles over positions and texture coordinates,
welded by position.

- A `.dm` stores no normals and no mirrored copy, so every edge comes back smooth, no surface is two-sided, and no
  corner normals are written.
- Its flags and scale range, which the Level Editor keeps on the `EDetail` entry rather than in the object, come back
  in `ObjectDecompile::detail` and the sidecar's `detail`.

**Compile.** `ObjectCompiler::compile_detail` writes a `.dm` as `EDetail::Update` and `Export` do (`compile/detail/`):

- one surface, from the faces of the first mesh in order;
- each corner takes the texture coordinate of its reference's first entry;
- a vertex within `EPS_L` of position and coordinate is reused, else appended;
- a face is dropped when two of its corners share a vertex, or it repeats a kept face in any order (mirrored copies
  included);
- flags and scale range come from `DetailParameters` (editor defaults `0` and `0.5..2`).

`ObjectCompiler::build_detail_model` gives the same model as a `DetailModel`, for `level.details`, which holds its
models in one file.

Verified: the SDK's 12 lightning sources compile byte for byte to vanilla's `.dm`, and each of vanilla's 12 lightning
`.dm` files decompiles and compiles back byte for byte.

## Decompile a level's visuals

`ObjectDecompiler::decompile_level_geometry` turns visuals of a compiled level into one static object, with the same
welding, duplicate dropping, two-sided folding and smoothing inference as an OGF.

- Each `LevelVisualGeometry` is one visual's texture and shader, its vertices from `level.geom`, and its full-detail
  indices, in the space they are stored in (a tree's own, until its placement is applied).
- Visuals sharing a texture and shader become one surface, and corners are welded across visuals, so faces that met in
  the source meet again.

### Normal precision

A level stores each normal component in a byte, `(n + 1) * 127.5` truncated, so a two-sided face's mirror comes back
one step (1/127.5) off an exact negation. Level normals are therefore compared within one step; an OGF's float normals
within `1e-3`.

Over vanilla CoP's 22 levels at full detail: 11,692,886 mirrored corners are one step off and 36 exact. Corners sharing
a position agree exactly or differ by more than 20 steps, except 5,372 that are one step apart.

## Compile an object into an OGF

`ObjectCompiler::compile` writes an object's OGF and reports what the export made of it (`ObjectCompile`: its `bytes`
and counts; `compile_detail` fills the same for a `.dm`).

As the editor's `PrepareOGF` does, an object with bones exports as a skeleton and any other as a static visual, whatever
its dynamic flag says.

### Skeleton geometry

`ObjectCompiler::build_skeleton_geometry` builds a skeleton object's children as the Actor Editor's `Export OGF`
prepares them:

1. **Corners.** Each face corner takes:
   - the normal the mesh stores for it (`EditableMesh::corner_normals`, written by a decompile or by `blender-xray`),
     else the one its smoothing gives (`EditableMeshNormals`). A decompiled model so keeps its exporter's normals,
     including Blender's corner-angle weighting, where the Actor Editor would recompute them;
   - the last texture coordinate its vertex map reference names;
   - its four strongest bone weights, normalised.
2. **Splits.** Faces go to one split per engine shader, texture and breakable part; a two-sided face is mirrored again.
3. **Packing.** Corners pack into vertices as the export packs them: positions and normals within a millimetre, texture
   coordinates within `EPS_S`, the same bones and weights, looked up through the export's grid over the object's box. A
   near corner moves onto the vertex it stood near. Degenerate and repeated faces are dropped. `PackingMethod::Exact`,
   which a decompiled object's sidecar asks for, makes one point only of corners at the same bits of position: the
   export's millimetre drew fine detail together in 125 of the 1,148 models measured below.
4. **Links.** A split's link count is its widest vertex's; a corner of a face following one bone is padded with a
   weightless copy.
5. **Tangents.** The export's tangent pass (NVIDIA's MeshMender, as the SDK calls it) splits a vertex where surrounding
   faces map the texture in disagreeing directions. Vertices are then ordered by first use, and texture coordinates
   moved by whole tiles toward the origin. `ObjectCompileOptions` can request MikkTSpace instead (`TangentMethod`,
   `bevy_mikktspace`), the basis `blender-xray` exports and normal-map bakers assume, split and ordered the same way.
6. **Limits.** A split past 65,535 vertices is cut, faces in order, into children that 16-bit indices can address
   (`SplitPartition`), where the export would overflow. High-poly models from other tools spread a surface over several
   children.

`ObjectCompiler::build_skeleton_geometry_from_faces` starts at the splits, from faces with no mesh behind them, each
following one bone (`SkeletonFace`), as the Build cuts a breakable part. `SkeletonGeometry::get_bone_boxes` gives either
geometry's bone boxes, and `ObjectCompiler::write_skeleton` its OGF.

Differences from the editor, none visible in game:

- Children follow the surfaces' order in the object, where the export follows their memory addresses.
- Where the export's tangent pass divides by zero and stores infinities, the compile builds a basis from the normal.

### The OGF written

`ObjectCompiler::compile` writes, as the export does:

- the header: `MT_SKELETON_ANIM` for an object referencing motion libraries, else `MT_SKELETON_RIGID`;
- the description, and one child per split;
- each bone's name, parent and box, and its physics with joint limits as the physics engine reads them;
- the class script, the LODs and the motion references.

Two deliberate departures:

- **Bone boxes** (`BoneBoxes`) are the smallest box flush to a face of the convex hull (`FlushBox`, over the crate's own
  quickhull `ConvexHull`) around every vertex linked to the bone, in rest space. The export fits Wild Magic's `MinBox3`
  around the vertices whose lowest bone it is. This gives one answer per input, is smaller than vanilla's in sum, and
  far fewer vertices leave it as the model animates, so culling bounds and decals on bodies hold better. Bullet hits do
  not use these boxes; they test the bones' physics shapes.
- **Triangle order** uses Forsyth's linear-speed vertex cache optimisation (`VertexCacheOrder`), with vertices numbered
  by first use. The export used D3DX's closed optimiser. The result has as few cache misses as vanilla's order, but not
  its bytes.

- **Detail levels** (`ChildLevels`) are three coarser meshes for each child of a progressive object (`eoProgressive`),
  skinned or static, where the export writes a window for every vertex `VIPM_Convert` drops. The engine picks a level by
  the child's size on screen, so what a pixel covers where each takes over is known. A vertex a level leaves out stays
  within half a pixel of the surface left there, its texture included. Over 1,027 real children the levels keep 46, 33
  and 21% of the faces, where vanilla's keep 86, 73 and 59% at the same sizes. A breakable's children get none.

### Static objects

A static object is built as `CExportObjectOGF` builds it (`compile/rigid/`):

- one child per surface (not per texture and shader), packed over the static export's grid of the object's box;
- a face dropped only when degenerate;
- each corner's first texture coordinate;
- the same tangent pass, which splits and orders vertices even though the OGF stores no tangent;
- one child is written as the visual itself (`MT_NORMAL`, or `MT_PROGRESSIVE` with detail levels); several as a
  hierarchy (`MT_HIERRARHY`) carrying the description, followed by the collision mesh the export adds.

Two of the export's mistakes are not reproduced:

- A two-sided surface's faces are written once; the export's second walk writes them all again.
- A surface past 65,535 vertices is cut after the tangent pass; the export starts a new part mid-surface and loses a
  face.

### Motions

An object's own motions are written as `ExportMotions` writes them:

- every bone posed at each frame from its channels;
- rotation quantised to 16 bits, translation to 8 or 16 bits within its range, or held where it never changes;
- then how each motion plays and the bone parts it plays on.

`PackingMethod::Exact` rounds a key to its nearest step where the export cuts it towards zero, writes a translation in 16
bits wherever 8 would move it by more than a hundredth of a millimetre, and holds still only one that stays within that.
A decompiled pose already stands on its source's steps, and cutting it again dropped it by one, up to 11 mm.

A motion that moves the whole object through its root bone is refused for now.

## Verify a compile

`ObjectVerifier::verify` compiles an object and compares the result with the OGF it should replace, by what the engine
reads.

Compared:

- model type, user data, LODs and motion references;
- each bone's name, parent, order and physics;
- the object's own motions by name, length and keys (within 0.01 degrees and a tenth of a millimetre), with their
  parameters;
- geometry: what each texture and shader draws across all children using them, skinned or static. Vertices by
  position, normal, texture coordinate and weights; distinct triangles by their corners in winding order, each layer of
  faces lying on one another included (a face drawn twice counts once; its mirror counts separately).

Not compared: the orders the compile chooses, how a surface's faces fall among children (the export splits by breakable
part; other tools spread one surface over several), tangents, bone boxes, and authoring stamps.

Counted but no difference: the progressive children of each side. A compile builds detail levels of its own, and where
no child has one worth its faces the engine draws the model whole at any distance
(`ObjectVerification::is_drawn_whole`).

`ObjectVerification` lists the differences in each area and counts what matched. It distinguishes a vertex that differs
only in its normal from one that differs more. `ObjectVerificationDurations` holds how long each area's comparison
took, the compile left out; `object verify` reports each check with its own. `ObjectVerifier::compare` compares two
OGFs already read.

Verified: of 1,148 models (two gamedata trees' meshes and level breakables, 72 of them with their own motions), 1,147
decompile and compile back equivalent, the detail models among them byte for byte. The one left is a detail model of
another exporter, whose vertices stand in an order of its own. The worst key is 0.0035 degrees and 0.04 mm off.

## Checks

Run `cargo test --locked -p xrf-object-rawdata` from the repository root. The `fixtures` feature exports
`LevelHillFixture`, hilly level geometry of any size, for the benches of this crate and its dependants.

Sources: the [decompiler](src/object/decompile/), the [compiler](src/object/compile/), the
[verifier](src/object/verify/), and an [object's provenance](src/provenance/).
