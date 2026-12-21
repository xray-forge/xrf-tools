use ddsfile::{D3DFormat, Dds, NewD3dParams};

use crate::scene::texture::sequence::decoded_sequence::DecodedSequence;
use crate::scene::texture::sequence::texture_sequence::TextureSequence;
use crate::scene::texture::sequence::texture_sequence_frame::TextureSequenceFrame;
use crate::scene::texture::sequence::texture_sequence_timing::TextureSequenceTiming;

#[test]
fn reads_a_vanilla_frame_list() {
  // `textures\artifact\artifact_anim_dist.seq`, cut to three frames, with the archive's CRLF endings.
  let sequence: TextureSequence = TextureSequence::parse(
    "21\r\nartifact\\artifact_anim_dist_01\r\nartifact\\artifact_anim_dist_02\r\nartifact\\artifact_anim_dist_03",
  )
  .unwrap();

  assert_eq!(
    sequence.timing,
    TextureSequenceTiming {
      frame_ms: 47,
      is_cycled: false
    }
  );
  assert_eq!(
    sequence.frames,
    [
      r"artifact\artifact_anim_dist_01",
      r"artifact\artifact_anim_dist_02",
      r"artifact\artifact_anim_dist_03"
    ]
  );
}

#[test]
fn reads_a_cycled_list_and_skips_blank_lines_and_trims_names() {
  let sequence: TextureSequence =
    TextureSequence::parse("Cycled\n 25 fps\n\n  ui\\ui_noise_00 \n\t\nui\\ui_noise_01\n").unwrap();

  assert_eq!(
    sequence.timing,
    TextureSequenceTiming {
      frame_ms: 40,
      is_cycled: true
    }
  );
  assert_eq!(sequence.frames, [r"ui\ui_noise_00", r"ui\ui_noise_01"]);
}

#[test]
fn refuses_a_rate_the_engine_divides_by_zero_with() {
  for text in ["", "0\nframe", "fast\nframe", "-5\nframe", "1001\nframe", "cycled\n"] {
    assert!(TextureSequence::parse(text).is_err(), "'{text}' is read");
  }
}

#[test]
fn loops_its_frames_by_whole_frame_times() {
  let timing: TextureSequenceTiming = TextureSequenceTiming {
    frame_ms: 47,
    is_cycled: false,
  };

  assert_eq!(timing.get_frame(0, 15), 0);
  assert_eq!(timing.get_frame(46, 15), 0);
  assert_eq!(timing.get_frame(47, 15), 1);
  assert_eq!(timing.get_frame(47 * 14, 15), 14);
  assert_eq!(timing.get_frame(47 * 15, 15), 0);
  assert_eq!(timing.get_frame(47 * 31, 15), 1);
}

#[test]
fn plays_a_cycled_sequence_back_and_forth_its_ends_shown_twice() {
  let timing: TextureSequenceTiming = TextureSequenceTiming {
    frame_ms: 10,
    is_cycled: true,
  };
  let shown: Vec<u32> = (0..8).map(|step| timing.get_frame(step * 10, 3)).collect();

  // `apply_seq`: id = frame % 2n, and past n, n - 1 - id % n.
  assert_eq!(shown, [0, 1, 2, 2, 1, 0, 0, 1]);
}

const TIMING: TextureSequenceTiming = TextureSequenceTiming {
  frame_ms: 50,
  is_cycled: false,
};

/// A square DDS frame of `format` (DXT1 or DXT5), `width` texels a side in `levels` levels, its blocks all `fill`.
fn dds(format: D3DFormat, width: u32, levels: u32, fill: u8) -> Vec<u8> {
  let block: usize = if format == D3DFormat::DXT1 { 8 } else { 16 };
  let mut file: Dds = Dds::new_d3d(NewD3dParams {
    width,
    height: width,
    depth: None,
    format,
    mipmap_levels: Some(levels),
    caps2: None,
  })
  .expect("a DDS frame");
  let mut bytes: Vec<u8> = Vec::new();

  file.data = (0..levels)
    .flat_map(|level| {
      let blocks: usize = ((width >> level).max(1).div_ceil(4) as usize).pow(2);

      vec![fill; blocks * block]
    })
    .collect();
  file.write(&mut bytes).expect("a written frame");

  bytes
}

fn frame(name: &str, bytes: Vec<u8>, dropped_levels: u32) -> TextureSequenceFrame {
  TextureSequenceFrame {
    name: String::from(name),
    bytes,
    dropped_levels,
  }
}

#[test]
fn stacks_alike_frames_as_layers_as_stored() {
  let sequence: DecodedSequence = DecodedSequence::read(
    "anim",
    [
      frame("a", dds(D3DFormat::DXT1, 8, 2, 1), 0),
      frame("b", dds(D3DFormat::DXT1, 8, 2, 2), 0),
    ],
    TIMING,
  )
  .unwrap();

  assert_eq!(sequence.get_count(), 2);
  assert_eq!(sequence.timing, TIMING);
  assert_eq!(sequence.frames.format, wgpu::TextureFormat::Bc1RgbaUnorm);
  // Each level holds the first frame's blocks, then the second's.
  assert_eq!(sequence.frames.levels[1], [[1; 8], [2; 8]].concat());
}

#[test]
fn plays_frames_unlike_each_other_expanded_to_the_largest_as_the_engine_binds_each_its_own() {
  // As the extended engine's `pfx_flame_01`: a smaller DXT1 frame among larger DXT5 ones, each its own layout.
  let sequence: DecodedSequence = DecodedSequence::read(
    "anim",
    [
      frame("small", dds(D3DFormat::DXT1, 4, 1, 0), 0),
      frame("large", dds(D3DFormat::DXT5, 8, 2, 0), 0),
    ],
    TIMING,
  )
  .unwrap();

  assert_eq!(sequence.get_count(), 2, "no frame left out");
  assert_eq!(sequence.frames.format, wgpu::TextureFormat::Rgba8Unorm);
  assert_eq!((sequence.frames.width, sequence.frames.height), (8, 8));
  assert_eq!(sequence.frames.levels.len(), 2, "the larger frame's own levels");
  assert_eq!(sequence.frames.levels[0].len(), 2 * 8 * 8 * 4);
  assert_eq!(sequence.frames.levels[1].len(), 2 * 4 * 4 * 4);

  // Zeroed DXT1 blocks are opaque black and zeroed DXT5 ones clear black: each frame keeps its own alpha.
  let (small, large) = sequence.frames.levels[0].split_at(8 * 8 * 4);

  assert!(small.as_chunks::<4>().0.iter().all(|texel| *texel == [0, 0, 0, 255]));
  assert!(large.as_chunks::<4>().0.iter().all(|texel| *texel == [0, 0, 0, 0]));
}

#[test]
fn cuts_each_frame_by_its_own_dropped_levels() {
  let sequence: DecodedSequence = DecodedSequence::read(
    "anim",
    [
      frame("a", dds(D3DFormat::DXT1, 8, 2, 0), 1),
      frame("b", dds(D3DFormat::DXT1, 8, 2, 0), 1),
    ],
    TIMING,
  )
  .unwrap();

  assert_eq!((sequence.frames.width, sequence.frames.levels.len()), (4, 1));
  assert_eq!(sequence.frames.format, wgpu::TextureFormat::Bc1RgbaUnorm);
}

#[test]
fn expands_a_cut_frame_from_its_first_kept_level() {
  // A larger DXT5 frame cut a level by quality matches a smaller DXT1 one, so neither is resampled.
  let sequence: DecodedSequence = DecodedSequence::read(
    "anim",
    [
      frame("cut", dds(D3DFormat::DXT5, 8, 2, 0), 1),
      frame("small", dds(D3DFormat::DXT1, 4, 1, 0), 0),
    ],
    TIMING,
  )
  .unwrap();

  assert_eq!(sequence.frames.format, wgpu::TextureFormat::Rgba8Unorm);
  assert_eq!((sequence.frames.width, sequence.frames.levels.len()), (4, 1));

  let (cut, small) = sequence.frames.levels[0].split_at(4 * 4 * 4);

  assert!(cut.as_chunks::<4>().0.iter().all(|texel| *texel == [0, 0, 0, 0]));
  assert!(small.as_chunks::<4>().0.iter().all(|texel| *texel == [0, 0, 0, 255]));
}

#[test]
fn leaves_out_a_frame_that_does_not_read_and_plays_the_rest() {
  let sequence: DecodedSequence = DecodedSequence::read(
    "anim",
    [
      frame("a", dds(D3DFormat::DXT1, 8, 2, 0), 0),
      frame("broken", vec![1, 2, 3], 0),
      frame("b", dds(D3DFormat::DXT1, 8, 2, 0), 0),
    ],
    TIMING,
  )
  .unwrap();

  assert_eq!(sequence.get_count(), 2);
}

#[test]
fn warns_once_a_sequence_of_the_frames_it_leaves_out_naming_the_first_few() {
  let left_out: Vec<String> = ["b", "c", "d", "e", "f"]
    .map(|name| format!("'{name}' (not a flat texture)"))
    .into();

  assert_eq!(
    DecodedSequence::describe_left_out("anim", 8, &left_out),
    "Texture sequence 'anim' leaves out 5 of the 8 frames read: 'b' (not a flat texture), 'c' (not a flat texture), \
     'd' (not a flat texture) and 2 more"
  );
}

#[test]
fn stacks_nothing_from_no_frames() {
  assert!(DecodedSequence::read("anim", [], TIMING).is_none());
}
