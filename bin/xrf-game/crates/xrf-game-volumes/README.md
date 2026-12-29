# xrf-game-volumes

Volumes of a level and the creatures inside them. A volume is a space with a name that shows nothing and stops nobody: a
quest zone, a smart terrain, an anomaly's field, a camp. X-Ray calls the object a space restrictor.

`Volumes` keeps no state. The game keeps the `VolumeIndex` of the played level and the saved `VolumeOccupants`.

## Shapes

A placement whose object has a volume has a `VolumePart`: balls and boxes in the object's own space. A `placement`
definition writes one as a `VolumeDefinition`, each shape a ball of a `radius` or a box of a `size`.
`LevelVolume::place` moves its shapes into the world as its level is entered, as they never move in play. A box flat
along a side holds nothing and is dropped. Ladders and smart covers are no volumes: the player's climbing and stalkers'
covers own them.

`LevelVolumes` puts the volumes of a level in cells of 16 m seen from above. A creature is tested against the volumes of
its own cell alone, so the cost follows the number of creatures online and not the size of the level.

## Each step

1. **Who is inside.** Each creature online is inside every volume that holds its position, the point at its feet.
   Volumes overlap freely: a quest zone may lie in a smart terrain.
2. **What changed.** `VolumeOccupants` compares the creatures with those of the last step and tells a `VolumeEvent` for
   each that `Exited`, then for each that `Entered`.

A creature that goes offline or leaves the level exits what it was in. A dead body online stays inside. A volume whose
object was released holds nobody, so leaving a level ends every stay in its volumes.

An occupant and an event carry the volume's placement key beside its object, so what waits for the volume by its name
wakes even when the object went with its level.

## Saves

A save keeps the occupants, so a load tells of nobody entering anew. A volume names its object by placement key, as the
object's id may differ in another game. `VolumeIndex::forget_objects` has the index find its volumes' objects again
after a load.

## Who uses it

Rules and state machines wait for `volume_entered` and `volume_exited`, and ask `in_volume(subject, name)`
([xrf-game-script](../xrf-game-script/README.md)).
