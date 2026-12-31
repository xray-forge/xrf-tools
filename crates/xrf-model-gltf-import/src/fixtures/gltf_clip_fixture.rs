use xrf_collections::HashMap;
use xrf_gltf::GltfBuilder;
use xrf_gltf::json::animation::{Channel, Sampler, Target};
use xrf_gltf::json::validation::Checked;
use xrf_gltf::json::{Accessor, Animation, Index, Node};

use crate::fixtures::gltf_track_fixture::GltfTrackFixture;

/// Clip of a [`crate::fixtures::GltfRiggedFixture`].
pub struct GltfClipFixture {
  pub name: Option<&'static str>,
  pub tracks: Vec<GltfTrackFixture>,
}

impl GltfClipFixture {
  /// Adds the clip to a document in which its tracks count in `nodes`. Tracks with the same times share an array of
  /// them.
  pub fn push_into(self, builder: &mut GltfBuilder, nodes: &[Index<Node>]) {
    let mut channels: Vec<Channel> = Vec::new();
    let mut samplers: Vec<Sampler> = Vec::new();
    let mut times: HashMap<Vec<u32>, Index<Accessor>> = HashMap::default();

    for track in self.tracks {
      channels.push(Channel {
        sampler: Index::new(samplers.len() as u32),
        target: Target {
          extensions: None,
          extras: Default::default(),
          node: nodes[track.node],
          path: Checked::Valid(track.path),
        },
        extensions: None,
        extras: Default::default(),
      });
      samplers.push(Sampler {
        extensions: None,
        extras: Default::default(),
        input: *times
          .entry(track.times.iter().map(|it| it.to_bits()).collect())
          .or_insert_with(|| builder.push_key_times(&track.times)),
        interpolation: Checked::Valid(track.interpolation),
        output: track.push_values(builder),
      });
    }

    builder.push(Animation {
      extensions: None,
      extras: Default::default(),
      channels,
      name: self.name.map(String::from),
      samplers,
    });
  }
}
