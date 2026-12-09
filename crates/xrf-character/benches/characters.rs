//! What reading character files and resolving profiles cost, over files made here.
//!
//! The character file declares 3,000 specific characters, about an Anomaly tree's, each including the shared part its
//! class writes as Anomaly's do under `gameplay\profiles`, so every character expands an `#include`. The profile list
//! names 600 profiles: a class with a rank and reputation to pick by, or a pinned character.

use std::fmt::Write;
use std::hint::black_box;
use std::time::Duration;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use xrf_character::{CharacterFileKind, CharacterProfile, Characters};
use xrf_error::XrfResult;

/// Specific characters the file declares.
const CHARACTERS: usize = 3_000;

/// Profiles the list declares.
const PROFILES: usize = 600;

/// Classes the characters fall into, each with a shared part.
const CLASSES: usize = 20;

fn characters_file() -> String {
  let mut text: String = String::from("<?xml version=\"1.0\" encoding=\"windows-1251\"?>\n<xml>\n");

  for index in 0..CHARACTERS {
    let class: usize = index % CLASSES;

    write!(
      text,
      "  <specific_character id=\"sim_{class}_char_{index}\" team_default=\"1\">\n\
       #include \"gameplay\\profiles\\character_desc_{class}.xml\"\n    \
       <name>st_name_{index}</name>\n    <icon>ui_inGame2_neutral_{}</icon>\n    \
       <visual>actors\\stalker_neutral\\stalker_neutral_{}</visual>\n    \
       <start_dialog>dm_hello_dialog</start_dialog>\n    <actor_dialog>dm_help_wounded</actor_dialog>\n    \
       <supplies>\n      [spawn] \\n\n      wpn_pm = 1 \\n\n    </supplies>\n  </specific_character>\n",
      index % 7,
      index % 4
    )
    .expect("a written character");
  }

  text.push_str("</xml>\n");
  text
}

/// The shared part a class's characters include: its class, community, rank and reputation.
fn shared_part(class: usize) -> String {
  format!(
    "<class>sim_default_{class}</class>\r\n<community>stalker</community>\r\n<rank min=\"{}\" max=\"{}\" />\r\n\
     <reputation min=\"-500\" max=\"600\" />\r\n",
    class * 100,
    class * 100 + 400
  )
}

fn profiles_file() -> String {
  let mut text: String = String::from("<xml>\n");

  for index in 0..PROFILES {
    let class: usize = index % CLASSES;

    if index % 5 == 0 {
      writeln!(
        text,
        "  <character id=\"pinned_{index}\"><specific_character>sim_{class}_char_{index}</specific_character></character>"
      )
    } else {
      writeln!(
        text,
        "  <character id=\"profile_{index}\"><class>sim_default_{class}</class><rank>{}</rank></character>",
        class * 100 + 200
      )
    }
    .expect("a written profile");
  }

  text.push_str("</xml>\n");
  text
}

fn read(characters: &mut Characters, source: &str, kind: CharacterFileKind) -> usize {
  let mut include = |path: &str| -> XrfResult<Vec<u8>> {
    let class: usize = path
      .trim_end_matches(".xml")
      .rsplit('_')
      .next()
      .and_then(|class| class.parse().ok())
      .expect("an include naming its class");

    Ok(shared_part(class).into_bytes())
  };

  characters
    .read_bytes("configs\\gameplay\\bench.xml", source.as_bytes(), kind, &mut include)
    .len()
}

fn bench_characters(criterion: &mut Criterion) {
  let characters_source: String = characters_file();
  let profiles_source: String = profiles_file();
  let mut characters: Characters = Characters::default();

  assert_eq!(
    read(&mut characters, &characters_source, CharacterFileKind::Characters),
    0,
    "a clean read"
  );
  assert_eq!(
    read(&mut characters, &profiles_source, CharacterFileKind::Profiles),
    0,
    "a clean read"
  );
  assert_eq!(characters.get_characters().len(), CHARACTERS, "every character read");

  let profiles: Vec<&CharacterProfile> = characters.get_profiles().values().collect();

  assert!(
    profiles.iter().all(|profile| characters.is_profile_resolvable(profile)),
    "every profile spawns"
  );

  let mut group = criterion.benchmark_group("characters");

  group.throughput(Throughput::Elements(CHARACTERS as u64));
  group.bench_function("read", |bencher| {
    bencher.iter(|| {
      let mut read_into: Characters = Characters::default();

      black_box(read(
        &mut read_into,
        black_box(&characters_source),
        CharacterFileKind::Characters,
      ));
      black_box(read_into)
    });
  });
  group.throughput(Throughput::Elements(PROFILES as u64));
  group.bench_function("resolve", |bencher| {
    bencher.iter(|| {
      profiles
        .iter()
        .map(|profile| characters.resolve_profile(black_box(profile)).len())
        .sum::<usize>()
    });
  });
  group.finish();
}

fn configure() -> Criterion {
  Criterion::default()
    .warm_up_time(Duration::from_secs(1))
    .measurement_time(Duration::from_secs(3))
}

criterion_group! {
  name = benches;
  config = configure();
  targets = bench_characters
}
criterion_main!(benches);
