# xrf-geometry

Geometry the level tools compute over: ray and box queries against a set of triangles, in the arithmetic of the
engine's collision database (`xrCDB`), and the mesh work the SDK's exports and xrLC share. It reads no file format:
callers pass vertices and triangles, and look up themselves what a face is made of.

| Type                 | Purpose                                                                                           |
| -------------------- | ------------------------------------------------------------------------------------------------- |
| `Tracer`             | The queries: every hit along a ray or a packet, faces in a box, nearest, blocked, along a line    |
| `BvhTracer`          | The exact tracer: `obvhs`' PLOC hierarchy as eight-wide nodes and leaves, tested in vector lanes  |
| `XrlcTracer`         | xrLC's ray model: xrCDB's Opcode tree and ray walk, which misses the rays xrLC misses             |
| `Triangle`           | `CDB::TestRayTri` (`cross`), the separating axis test against a box, `Fvector::mknormal`          |
| `Ray`                | Origin, direction and range; a crossing counts ahead of the origin up to the range, inclusive     |
| `TraceHit`           | A face a ray meets: its index, distance and barycentrics                                          |
| `Facing`             | Whether a ray test meets a triangle's front only (`OPT_CULL`) or either side                      |
| `Box2Pick`           | `Fbox2::pick_exact`: whether a line across the ground meets a box, as xrAI's straight walks test  |
| `MeshVertex`, `Mesh` | A split's vertex (position, basis, coordinate, bones) and its faces, 32-bit packed or 16-bit cut  |
| `VertexPacker`       | Corners packed into vertices over a grid of the object's box, as the exports' `VPack`, or exactly |
| `TangentBasis`       | The exports' MeshMender tangent pass: splits, orders and shifts a split's vertices                |
| `TangentDirections`  | A vertex's or a face's tangent and binormal, or those the mender builds from a normal alone       |
| `SplitPartition`     | A split cut into children 16-bit indices reach                                                    |
| `VertexCacheOrder`   | A child's faces ordered for the vertex cache (Forsyth), its vertices by first use                 |
| `PackGrid`           | The grid `VPack` files packed vertices in, shared by the exports' and xrLC's packers              |
| `PointWelder`        | Points welded within `EPS_L`, as in the editor's `VCPacked::add_vert`                             |
| `SpatialHash`        | Points hashed by cell; finds the first point near a position, as a scan of every point would      |
| `ProgressiveMesh`    | A mesh made progressive by sliding windows, as ETools' `VIPM_Convert` (Forsyth's VIPM, a quadric) |
| `ProgressivePoint`   | A vertex of a mesh made progressive: the position and coordinate a collapse is measured by        |
| `ProgressiveWindow`  | One level of detail: its run of the index buffer and the vertices it reaches                      |
| `MeshLevels`         | A child with a few coarser levels, by edge collapses onto its own vertices (Garland and Heckbert) |
| `LevelTolerance`     | Largest deviation of such a level from the whole child: position, texture, normal and weights     |
| `FaceArea`           | `CalcArea`, Heron's formula in single precision, and the `EPS` a face must reach                  |
| `Sky`, `SkyLight`    | The editor's generated sky (`xrHemisphereBuild`) and sun by quality, each light a `SkyLight`      |
| `HeadingPitch`       | A direction as a heading and a pitch, `Fvector::setHP`, as for the sun and a light's rotation     |
| `SymmetricEigen`     | A symmetric 3x3 matrix's axes by Jacobi rotations in double precision, as in the SDK's fits       |
| `ConvexHull2d`       | The convex hull of points in a plane, counter-clockwise, no collinear corner (monotone chain)     |

```rust
use xrf_math::glam::Vec3;
use xrf_geometry::{BvhTracer, Ray, Tracer};

let tracer: BvhTracer = BvhTracer::new(
  &[Vec3::new(-5.0, 0.0, -5.0), Vec3::new(5.0, 0.0, -5.0), Vec3::new(5.0, 0.0, 5.0), Vec3::new(-5.0, 0.0, 5.0)],
  &[[0, 2, 1], [0, 3, 2]],
);
let down: Ray = Ray::new(Vec3::new(1.0, 2.0, 1.0), Vec3::NEG_Y, 5.0);

assert!(tracer.is_blocked(&down));
assert_eq!(tracer.get_nearest_hit(&down).map(|hit| hit.distance), Some(2.0));
```

## Tracers

Every ray test is `Triangle::cross`. `BvhTracer` gives the same hits as testing every face in turn; `XrlcTracer` does
too, except for the corner rays below. The tests compare both with such a walk.

- `BvhTracer` collapses `obvhs`' binary hierarchy into nodes of eight boxes and leaves of up to eight faces, and tests
  each box or face in its own vector lane. Every lane runs `Triangle::cross`'s operations in the same order, so each
  crossing is bit-identical to the scalar test.
- A single ray's walk takes 0.31 to 0.45 of the binary walk's time; a packet's takes 0.62.
- Its box test treats the inverse of a zero direction component as infinite, and an origin on a box face as inside.
  `obvhs`' own traversals lose faces in both cases.
- `for_each_packet_hit` traces up to `BvhTracer::PACKET_RAYS` (256) rays at a time, which is faster where they run close
  together, such as a set of points' rays toward one light.
- `XrlcTracer` is for results matched point for point against xrLC's. It builds xrCDB's Opcode tree
  (`MODEL::build_internal`) and walks it as `ray_collider::_stab` does, its box test `isect_sse` lane for lane. Opcode
  stores a node's box as a centre and half extents, which can end a rounding short of a corner, so a ray along an axis
  exactly there misses every face below that node, as in xrLC. `BvhTracer` finds those faces.

## Detail levels

`ProgressiveMesh` follows the SDK, whose every collapse is a window of its own, as xrLC writes a level. `MeshLevels`
builds the levels a caller asks for, each as coarse as its `LevelTolerance` allows:

- Each vertex a level leaves out is compared with the face standing in for it, by position, texture, normal and weights.
  The vertices lost to earlier levels are compared too, so errors never add up.
- A collapse runs along a texture seam or the edge of the surface, never across it. A vertex on an edge that another
  child continues from stays in every level.
- A level that would keep over nine tenths of the previous run's faces draws that run instead. A child where no level
  saves enough faces is left unchanged.

## Checks

```bash
cargo test -p xrf-geometry
```
