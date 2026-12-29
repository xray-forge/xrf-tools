# xrf-game-volumes

Volumes of a level and the creatures inside them. A volume is a space with a name that shows nothing and stops nobody: a
quest zone, a smart terrain, an anomaly's field, a camp. X-Ray calls the object a space restrictor.

`Volumes` keeps no state. The game keeps the `VolumeIndex` of the played level and the saved `VolumeOccupants`.

## Shapes

A placement whose object has a volume has a `VolumePart`: balls and boxes in the object's own space. Whoever reads the
world's files gives the parts, by placement key. A `placement` definition writes one as a `VolumeDefinition`, each shape
a ball of a `radius` or a box of a `size`. `SpawnVolumes` takes those of every level at the game's start and
`VolumeShape::place` moves them into the world, as they never move in play. A box flat along a side holds nothing and is
dropped. Ladders and smart covers have shapes too, but are no volumes and get no part: the player's climbing and
stalkers' covers own them.

`LevelVolumes` puts the volumes of a level in cells of 16 m seen from above. A creature is tested against the volumes of
its own cell alone, so the cost follows the number of creatures online and not the size of the level.

## Each step

1. **Who is inside.** Each creature online is inside every volume that holds its position, the point at its feet.
   Volumes overlap freely: a quest zone may lie in a smart terrain.
2. **What changed.** `VolumeOccupants` compares the creatures with those of the last step and tells a `VolumeEvent` for
   each that `Exited`, then for each that `Entered`.

A creature that goes offline or leaves the level exits what it was in. A dead body online stays inside. A volume whose
object was released holds nobody.

## Saves

A save keeps the occupants, so a load tells of nobody entering anew. A volume names its object by placement key, as the
object's id may differ in another game. `VolumeIndex::forget_objects` has the index find its volumes' objects again after
a load.

## Who uses it

Rules and state machines wait for `volume_entered` and `volume_exited`, and ask `in_volume(subject, name)`
([xrf-game-script](../xrf-game-script/README.md)).
