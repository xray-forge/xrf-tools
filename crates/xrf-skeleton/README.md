# xrf-skeleton

Skeletons and clips as the game holds them, whatever file they come from. The crate knows no file format:
[xrf-skeleton-xray-import](../xrf-skeleton-xray-import/README.md) fills its types from X-Ray's files,
[xrf-visual](../xrf-visual/README.md) plays the clips, and [xrf-physics](../xrf-physics/README.md) collides the shapes.

## Skeletons

A `Skeleton` is a list of `Bone`s. Each has a name, a parent, a bind pose against that parent, and what it is to physics
and to bullets:

- `shape` is a `HitShape` in the bone's own space: a box, a sphere or a cylinder. `surface` is what a hit on it reports.
- `ignores_rays` lets bullets through the shape, and `ignores_physics` lets bodies through.
- `joint` holds how far the bone turns about each of its own axes, in radians from the bind pose. A bone without one is
  welded to its parent.

Everything is in the game's own space: metres and kilograms, left-handed, with Y up and Z ahead.

## Clips

A `ClipSet` holds the clips of one file. A `Clip` says how one plays: its frame rate and length, its speed, how fast it
blends, whether it loops, the part of the body it moves (`ClipMask`), and its `ClipMark`s in seconds.

The keys are apart from it. A `ClipTrackSource` reads the `ClipTrack`s of one clip when it first plays, because decoded
keys take many times the memory of the file. `ClipSet::bones` names the bone of each track, so a clip plays on every
skeleton that has bones of those names, in whatever order. Names match whatever their case.

```rust
use xrf_math::{Affine3d, Quaternion, Vector3d};
use xrf_skeleton::{Bone, Clip, ClipSet, ClipTrack, Skeleton};

fn main() -> xrf_error::XrfResult {
  let skeleton = Skeleton {
    bones: vec![
      Bone::new("root", None, Affine3d::IDENTITY),
      Bone::new("head", Some(0), Affine3d::IDENTITY.with_translation(Vector3d::Y)),
    ],
  };
  let set = ClipSet {
    clips: vec![Clip {
      name: "nod".into(),
      frame_rate: 24.0,
      frame_count: 12,
      speed: 1.0,
      blend_in_rate: 4.0,
      blend_out_rate: 4.0,
      is_looped: true,
      mask: None,
      marks: Vec::new(),
    }],
    masks: Vec::new(),
    bones: vec!["head".into()],
    // One key holds for the whole clip.
    tracks: Box::new(vec![vec![ClipTrack {
      rotations: vec![Quaternion::IDENTITY],
      translations: vec![Vector3d::Y],
      scales: Vec::new(),
    }]]),
  };

  assert_eq!(set.clips[0].get_length(), 0.5);
  assert_eq!(skeleton.find_bone(&set.bones[0]), Some(1));
  assert_eq!(set.tracks.read_tracks(0)?[0].translations, [Vector3d::Y]);

  Ok(())
}
```

## Checks

Run `cargo test --locked -p xrf-skeleton` from the repository root.
