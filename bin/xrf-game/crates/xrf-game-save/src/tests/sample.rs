use uuid::Uuid;

use crate::{
  SaveBuild, SaveFile, SaveHeader, SaveKey, SaveKeySpace, SaveLevel, SaveMoment, SaveOrigin, SavePart, SavePlayer,
};

/// Returns the key space `name` of `keys`, each with its length as its fingerprint.
pub(crate) fn space(name: &str, keys: &[&str]) -> SaveKeySpace {
  SaveKeySpace {
    name: name.to_owned(),
    entries: keys
      .iter()
      .map(|key| SaveKey {
        name: (*key).to_owned(),
        fingerprint: Some(key.len() as u64),
      })
      .collect(),
  }
}

pub(crate) fn origin() -> SaveOrigin {
  SaveOrigin {
    build: SaveBuild {
      version: "0.1.0".to_owned(),
      commit: Some("0b51ea0c8f00d1e2a3b4c5d6e7f8091a2b3c4d5e".to_owned()),
      is_dirty: false,
    },
    spawn: "all".to_owned(),
    spawn_guid: Uuid::from_u128(1),
    level: SaveLevel {
      name: "shore".to_owned(),
      identity: 0x1f2e_3d4c_5b6a_7980,
    },
    key_spaces: vec![space("effects", &["bleeding", "radiation", "psy"])],
  }
}

pub(crate) fn file(written_unix_ms: u64, body: usize) -> SaveFile {
  SaveFile {
    header: SaveHeader {
      name: String::from("Before the bridge"),
      origin: origin(),
      moment: SaveMoment {
        tick: 10_725,
        game_ms: 3_600_000,
        time_of_day_s: 43_200.0,
        written_unix_ms,
      },
      player: SavePlayer {
        name: "Marked One".to_owned(),
        section: String::from("actor"),
        health: 0.75,
      },
      seed: 42,
      parts: vec![
        SavePart {
          name: "world".to_owned(),
          version: 1,
        },
        SavePart {
          name: "progress".to_owned(),
          version: 1,
        },
      ],
      migrations: Vec::new(),
      digest: 0xf709_9425_c2ea_66a8,
    },
    thumbnail: b"\x89PNG\r\n\x1a\nthumbnail".to_vec(),
    body: (0..body)
      .map(|index| (index % 251) as u8 ^ (index / 997) as u8)
      .collect(),
  }
}
