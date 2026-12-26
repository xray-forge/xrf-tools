# xrf-spawn

Reads and writes the game's `.spawn` files. Two formats share the extension:

| Format           | Type             | Shape                                                                     |
| ---------------- | ---------------- | ------------------------------------------------------------------------- |
| Spawn set        | `SpawnFile`      | Header (0), alife objects (1), artefacts (2), patrols (3), game graph (4) |
| Level spawn list | `LevelSpawnFile` | A flat run of chunks from zero, each one `M_SPAWN` packet; no header      |

The alife simulation starts a new game from a spawn set such as `all.spawn`. A level's server spawns its list on load.
Most `.spawn` files in a game tree are level lists.

Each type refuses the other format. To read either kind:

- `AnySpawnFile::read_from_path` and `read_from_bytes` return `Game` or `Level`. `import_from_path` does the same for an
  unpacked directory, which holds `header.ltx` for a set or `level_spawns.ltx` for a list.
- `SpawnFileKind::of_chunks` tells the kind from top-level chunks and reads only the 44 bytes of the header chunk. Pass
  the same chunks to `SpawnFile::read_from_chunks` or `LevelSpawnFile::read_from_chunks`.

## Read a spawn set

`SpawnFile::read_from_path` reads the whole set and checks the header's object and level counts. The game graph is most
of a set's bytes, so read only what you need:

- `read_graphs_from_path` reads the game graph (`SpawnGraphsChunk`): levels, vertices, edges, level points and cross
  tables. It parses no alife object, so it works on sets with unsupported classes.
- `read_objects_from_chunks` reads every object with its graph level id.
- `read_level_objects_from_chunks` reads the objects of one level and the level changers that arrive there.
- `read_level_graph_from_chunks` reads one level's game vertices and the patrols whose first point is on it.

Both object readers list an unreadable object with its index and reason, and continue with the next.

## Alife objects

An object's section selects its class id (`ClsId`), and the class id selects its server class (`AlifeClass`) and the
reader of its payload (`AlifeObjectInherited`). Each object must be read to its end, so a misread class fails that object
only.

`SpawnSectionClasses` gives the class id: from the `class` key in the game's configs, read under the dialect the caller
picks, or else from the built-in tables of Call of Pripyat and Clear Sky sections. The tables cover all 679 sections of
vanilla Call of Pripyat's configs and all 458 of Clear Sky's but two multiplayer weapons.
`LevelSpawnObject::read_alife_object_by` uses the configs; `all.spawn` and LTX imports use the tables.

Stored values are kept as written, not normalized as the engine's `STATE_Read` would.

### Coverage

- Every class Call of Pripyat creates from a spawn has a reader, taken from `object_factory_register.cpp` and
  `class_registrator.script`. Classes that no shipped spawn holds were checked against packets a running game wrote.
- Spawn versions 122 to 124 (Clear Sky) and 128 (Call of Pripyat) are supported; any other version is refused. Clear
  Sky's script classes are read at script version 8 only.
- A section without a known class is refused. The spectator, the rat, the flesh, rat and spawn groups and the mounted
  weapon have no class. A rocket maps to `AlifeClass::Unknown`, since `CSE_Temporary` is not an alife object.
- Call of Pripyat spawns stalkers and monsters at runtime from squads, so no shipped set holds one. `AlifeStalker` and
  `AlifeMonster` read them; their script fields must match `STATE_Write` in xrf-engine's `Stalker.ts` and `Monster.ts`.

### The update packet

Each object has a second packet, which the engine applies over the spawn packet when it creates the object
(`CALifeSimulatorBase::create`). Where both store a field, the game uses the update packet's value.

A payload holds the update fields beside its spawn fields, named `update_*`, in the order of its `UPDATE_Read`. A class
with an empty update packet has none.

| Class                   | Update fields                                                                       |
| ----------------------- | ----------------------------------------------------------------------------------- |
| Every item              | `update_state`: the physics state, `None` for a zero byte                           |
| Physic object           | `update_state`, which a single-player game never applies                            |
| Outfit, helmet          | `update_condition` after the item's                                                 |
| Torch                   | `update_flags` after the item's: light, night vision and attached                   |
| Stationary machine gun  | `update_working` and `update_enemy_direction`, which a new gun leaves uninitialised |
| Ammo                    | `update_ammo_left` after the item's                                                 |
| Weapon                  | Condition, weapon flags, rounds loaded, addons, ammo type, state and zoom           |
| Magazined weapon        | `update_fire_mode` after the weapon's                                               |
| With a grenade launcher | `update_grenade_mode`, which opens the packet before every inherited field          |
| Shotgun (magazined)     | `update_ammo_ids`: a count byte and the loaded shells, after the magazined weapon's |
| Creature, crow, phantom | Health, timestamp, flags, position, model and torso angles, team, squad and group   |
| Monster, human          | After those: the game vertices it walks between, and its distances along that edge  |
| Stalker                 | `update_start_dialog` after the monster's                                           |
| Actor                   | Movement state, two `ScaledDirection`s, radiation, weapon, then `update_body`       |

The SDK writes some physics states uninitialised: vanilla's spawn holds 5,286 floats of `0xffffffff` and NaNs with
payloads. `RawFloat` keeps their bits, and LTX and JSON hold them as hex. A quantised field keeps its stored byte, with
an accessor for the value the engine reads (`get_update_condition`).

### Change an object

- `AlifeObject::move_to` moves an object in every packet that stores its position: the spawn packet, a creature's
  position and torso, the physics state of an item or physic object, and the actor's saved body.
- `get_built_fields` and `set_built_fields` access the fields xrAI fills in when it builds a game spawn from level lists
  (`AlifeBuiltFields`): the spawn id, the game and level vertices with their distance, a level changer's destination and
  an anomalous zone's artefact offset. In all other fields, vanilla's `all.spawn` equals its `level.spawn` files.

## Write and unpack a spawn set

- `write_to_path` and `write_to` write the binary set.
- `export_to_path` unpacks a set into a directory of editable LTX files, and `import_from_path` reads it back. Packing
  an unpacked set should reproduce the original bytes. `export` and `import` work on an `xrf_fs::UnpackedDirectory` in
  memory.
- `SpawnGraphsChunk::derive_layout` sets the counts and offsets of a graph built in memory. Every shipped graph has the
  same layout.

Each chunk logs its reads and writes at `debug`.

Writing refuses what the engine would misread:

- header or graph counts that differ from the data;
- a header graph GUID other than the graph's, or a graph that `SpawnGraphsChunk::ensure_engine_layout` refuses;
- a cross table without exactly one cell per node;
- an object whose payload is not its section's class;
- a patrol link to a missing point;
- a smart terrain or skeleton with saved state this crate does not support;
- a physics state whose opening byte cannot hold it;
- more loaded shotgun shells than a byte counts;
- an actor's dead body whose bones differ from its counts, or exceed the engine's 1,024-byte buffer.

Reading refuses update bytes that the object's class does not read, since a rewrite would drop them.

## Level spawn lists

A `LevelSpawnObject` holds the common start of a spawn packet (section, name, two script bytes, position, direction) and
keeps the rest as raw bytes in `payload`. A list therefore rewrites byte for byte for any spawn version or class.
`read_alife_object` returns the typed object, and `from_alife_object` creates a list object from a typed one.

```rust
use xrf_chunk::ChunkWriter;
use xrf_math::Vector3d;
use xrf_spawn::{LevelSpawnFile, LevelSpawnObject};

# fn main() -> xrf_error::XrfResult {
let list: LevelSpawnFile = LevelSpawnFile {
  objects: vec![LevelSpawnObject {
    id: 0,
    // `M_SPAWN`, which the reader requires of every packet.
    net_action: 1,
    section: String::from("medkit"),
    name: String::from("medkit_0000"),
    script_game_id: 0,
    script_rp: 0,
    position: Vector3d::new(1.0, 2.0, 3.0),
    direction: Vector3d::new(0.0, 0.0, 0.0),
    // The class-dependent rest of the packet, carried without being read.
    payload: vec![0x7f, 0x00],
  }],
};
let mut writer: ChunkWriter = ChunkWriter::new();

list.write(&mut writer)?;

let read: LevelSpawnFile = LevelSpawnFile::read_from_bytes(writer.buffer.clone())?;

assert_eq!(read, list);
assert_eq!(read.count_sections().get("medkit"), Some(&1));
# Ok(())
# }
```

`LevelSpawnFile::export_to_path` unpacks a list into `level_spawns.ltx`, one section per object named by its index:

- An object whose typed form writes back the same bytes uses the keys of a spawn set's alife object.
- Any other object is written with `form = verbatim`: the common fields, the rest of the packet in base64 under
  `payload`, and the refusal under `reason`. Importing uses the payload and ignores the reason.
- `chunk_id` is written only for an object stored under a chunk other than its index; no shipped list needs it.

The returned `LevelSpawnExport` counts the typed objects and groups the verbatim ones by reason. All 168 shipped lists of
the reference trees unpack and pack back byte for byte, with 579 objects of Shadow of Chernobyl's spawn version 118
written verbatim.

## The Level Editor's form

The Level Editor stores each entity of a scene in `spawn.part` as an `[object_N_spawndata]` section: the spawn packet as
numbered fields, one per value (`000001 = 1`, `000002 = "wpn_groza"`, ...). `AlifeObject::write_spawn_packet` and
`read_spawn_packet` handle both forms through
[xrf-chunk's field traits](../xrf-chunk/README.md#values-as-bytes-and-as-fields): a `ChunkWriter` takes bytes, a
`ChunkFieldRecorder` takes fields. A class that implements `AlifePacketsReadWrite` supports both.

- Reading a spawn packet alone fills the update fields as the SDK does when it builds `all.spawn`: from the spawn packet
  and the class's constructor, with zero for uninitialised values.
- In fields, the state's size is `0` and client data cannot be stored.
- Some classes write fields differently from bytes, as the engine does. A monster's `task_reached` is a byte in bytes and
  a `u16` in fields, a human's equipment and weapon preferences are left out of fields, and a level changer's
  destination position is three floats.
- A scene can lack the script fields at the end of a packet, because some SDK scripts skip them in the editor. The actor,
  level changer and smart terrain then take their script constructor's values; a zone's last spawn time reads as
  `LastSpawnTime::Absent`.

Every entity in the scenes of GSC's CoP SDK 0.7 reads and writes back field for field. Every Call of Pripyat
`level.spawn` packet of a known section survives the field form byte for byte, apart from floats that the editor's `%f`
rounds. No GSC scene holds stalkers, monsters or squads, so their field form follows the engine's source only.

## Checks

Run `cargo test --locked -p xrf-spawn` from the repository root.

Sources: the [spawn set](src/spawn_file.rs), [alife objects](src/chunks/spawn_alife_spawns_chunk.rs),
[level spawn list](src/level/level_spawn_file.rs), [spawn packet header](src/data/alife/packet/spawn_packet_header.rs),
and [public exports](src/lib.rs).
