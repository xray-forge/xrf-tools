# xrf-skeleton-xray-import

Reads the bones and motions of X-Ray's files into the types of [xrf-skeleton](../xrf-skeleton/README.md), so the crates
that play, collide and shoot them know no X-Ray format. A cycle plays at the engine's times and weights.

- `XraySkeletonImport::read` takes the bones of an OGF with their bind records.
  - Limits are stored negated with their ends swapped, and come out as the turns they allow.
  - A bone of a rigid joint is welded to its parent. Every other named kind turns by the limits that the engine takes
    for it: a ball by all three, a wheel freely about Z and within the first about X, a slider within the second about Z,
    and cloth or no joint every way. The slide of a slider, springs, friction and breaking are not read.
  - A limit with its greatest turn first locks its axis.
  - A record whose shape or joint is of a kind the engine does not name holds whatever was in memory when it was saved,
    so the bone gets no shape and is welded.
- `XrayClipImport::read_bank` takes the motion bank of an OGF, and `read_omf` the bytes of an animation file.
  - Speed and blend rates are the ones the engine keeps after it rounds them, not those stored. A speed that rounds to
    zero plays at 1.
  - An effect, a motion that plays over others, names a bone where a cycle names a partition. It is read as a cycle, so
    its `mask` is the number of that bone and means nothing.
  - The flags for idle, synchronised and root motions are not read, nor is a mark without an interval, which never
    happens.
  - Tracks are matched to bones by the run a partition gives each, the last bone listed for a run winning, and every
    partition becomes a mask.
  - Keys stay as stored, and are decoded for a clip when it first plays.

[xrf-model-xray-import](../xrf-model-xray-import/README.md) turns the same data into files for an editor.

## Checks

Run `cargo test --locked -p xrf-skeleton-xray-import` from the repository root.
