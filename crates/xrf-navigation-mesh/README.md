# xrf-navigation-mesh

Navigation meshes: the ground of a level as convex polygons creatures walk on, built from its walkable cells.

The crate knows no file format. An importer fills a `WalkableHeightfield` from whatever the level holds, and
`NavigationMeshBuilder` turns it into a `NavigationMesh`.

```rust
use xrf_error::XrfResult;
use xrf_math::glam::Vec2;
use xrf_navigation_mesh::{NavigationMesh, NavigationMeshBuilder, WalkableCell, WalkableHeightfield};

fn main() -> XrfResult {
  // Two cells of 0.7 m side by side, each linked to the other.
  let none: u32 = WalkableCell::NO_LINK;
  let cells: Vec<WalkableCell> = vec![
    WalkableCell { column: 0, row: 0, height: 1.0, links: [none, none, 1, none] },
    WalkableCell { column: 1, row: 0, height: 1.0, links: [0, none, none, none] },
  ];
  let heightfield: WalkableHeightfield = WalkableHeightfield::new(Vec2::ZERO, 0.7, cells)?;
  let mesh: NavigationMesh = NavigationMeshBuilder::build(&heightfield)?;

  assert_eq!(mesh.get_polygon_count(), 1);

  Ok(())
}
```

## Cells

A `WalkableCell` is a square of ground with a height and up to four links to the cells beside it. Cells of one column
are floors over each other. `WalkableHeightfield::new` refuses cells out of order, a link to a cell that is not beside
its own, and numbers no level has, so the builder never meets them.

The links decide everything. Two cells side by side without a link have a wall between them, however thin.

## Mesh

- **`NavigationPolygon`** is a convex piece of ground with up to six corners, counter-clockwise with x to the right and
  z up. Its height triangles follow the ground, which `get_height` reads.
- **`NavigationPortal`** is a part of an edge open to a neighbour. A path from polygon to polygon is pulled tight
  through them.
- **`NavigationLink`** is a way no plain step crosses, kept with the polygon it starts on:

| Kind         | Cells it comes from                                                 | Meaning                            |
| ------------ | ------------------------------------------------------------------- | ---------------------------------- |
| `Connection` | Linked over 1.5 m apart, or one way up over 1.5 m, or down over 4 m | Ties a separate place to the level |
| `Drop`       | Any other link that leads one way                                   | Ledge with no way back up          |

## Lookups and cache

A `NavigationLocation` is a point on the ground with its polygon. Lookups return one:

| Lookup          | Ground it finds                                                                 |
| --------------- | ------------------------------------------------------------------------------- |
| `find_standing` | Under a creature's feet: no further over them than a step, or under than a drop |
| `find_landing`  | The same, or up to `reach` metres beside the feet                               |
| `find_ground`   | Nearest in space within a reach aside, at any height, for a place off the mesh  |

Ground within a step straight under or over a point is the nearest there is, and of such floors the one nearest in
height wins. Ground just beside a point wins over a floor a storey under it.

Three walks go straight, without a search:

- `raycast` ends at the first wall or ledge. `is_way_clear` tells whether it gets to a place, on its floor.
- `NavigationFilter::measure_walk` tells what such a walk costs beyond its length, or that it does not get there. One
  that costs nothing needs no path.
- `move_along` is a step that slides along the walls in its way and never leaves the ground.

`find_nearest_polygon` and `find_polygons` list the ground for tools.

`is_reachable` tells without a search whether a creature gets from one polygon to another on foot: through portals and
down drops, never across a connection. It goes by the mesh's islands, the parts no portal joins, which are found as a
mesh is built or restored.

`save_state` turns a mesh into bytes for a cache, and `restore_state` reads them back, refusing any that do not hold a
whole mesh. A cache's key names `NavigationMeshBuilder::REVISION`, raised when the same cells give another mesh.

## Paths

`NavigationPathSearch::find_leg` finds a path one `NavigationLeg` at a time, so a trip across a level costs a creature
one short search every 60 m or so:

1. `NavigationMesh::is_reachable` refuses a goal nobody gets to, and nothing is searched.
2. A route is searched over clusters, the parts of a tile that portals join. Its first three clusters and those beside
   them are the leg's corridor.
3. A* searches the portals and drops of the corridor. Each portal is crossed where the way to the goal through it is
   shortest, so a way costs about what it is long in the end.
4. `StringPuller` pulls the way tight. It turns a body's radius from the corners of walls, or in the middle of an
   opening narrower than that.

A leg that is not the last ends in the fourth cluster of its route, and the next is searched from there.

A leg is a list of `NavigationTurn`. One at a ledge holds the place to be put down at as its `landing`.

`NavigationFilter` holds the body's radius and the `NavigationObstacles`, bodies that stand still. Nothing is closed to
anybody: a body goes 1.4 m round an opening narrower than itself, and 7 m round somebody who leaves no room to pass
between two walls or in a doorway. In open ground such a body costs nothing, as a creature steps round it.

Costs are whole millimetres and ties go by the place in the mesh, so a search repeats.

## Build

The level is cut into tiles of 32 by 32 cells, built in parallel on the caller's pool. The same cells give the same mesh
on any number of threads.

1. `RegionBuilder` splits a tile into regions that never lie over themselves and hold no wall and no hole.
2. Recast, through its Rust port [rerecast](https://github.com/janhohenheim/rerecast), outlines the regions and cuts
   them into polygons and height triangles. Only the `recast` module knows its types.
3. `PolygonReader` joins polygons by the region beyond each side of an outline, and sets heights from the cells round
   each vertex. Recast's own joins lead through thin walls, and its heights are off by up to a cell's rise on a slope.
4. `LoneCells` adds the regions of one cell, narrow doorways among them, which Recast leaves out.
5. `MeshAssembler` joins the tiles where a step leads across, and adds the links.

## Limits

- An outline may stray half a cell from the cells. A link whose end it leaves out takes the nearest polygon within a
  cell, and a link with none is an error.
- Heights are sampled three cells apart. On a shipped level 95% of cells lie within 0.15 m of the mesh, and a few dozen
  on steep ground over 1.5 m off it.
- A level spans at most 16,384 cells a side and 3 km of height, with 63 floors over each other.
- The mesh knows no body width. A path keeps a body's radius from the corners it turns on, not from walls it passes.
- An obstacle counts on the polygon it stands on alone, not on one its body reaches into.

## Checks

Run `cargo test --locked -p xrf-navigation-mesh` from the repository root. Other crates build their test levels with
`FloorPlan`, of the `fixtures` feature, from the height of each cell.
