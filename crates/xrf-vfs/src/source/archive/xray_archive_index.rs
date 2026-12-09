use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::path::PathBuf;

use xrf_archive::{ArchiveDataRoot, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveProject};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};

use crate::asset::{XrayAsset, XrayAssetContainer};
use crate::path::{XrayCollisionSite, XrayLogicalPath, XrayPathCollision};
use crate::search::XrayShadowedCopy;
use crate::source::XrayOutsideEntries;
use crate::source::archive::{EntryPlace, IndexKey, XrayArchiveLoser};

/// What one fold of a volume set onto engine identities produced.
pub(crate) struct XrayArchiveIndex {
  /// The position, in [`ArchiveProject::list_entries`], of the copy each engine identity resolves to.
  pub(super) entries: BTreeMap<String, u32>,
  /// Copies no lookup reaches, because another entry of the same volume claims their identity.
  pub(super) collisions: Vec<XrayPathCollision>,
  /// Copies a higher-ranked volume overrode, in engine-path order.
  pub(super) shadowed: Vec<XrayShadowedCopy>,
  /// Files registered outside the gamedata directory, per volume in merge order.
  pub(super) outside: Vec<XrayOutsideEntries>,
}

impl XrayArchiveIndex {
  /// Folds authored names to engine identities, ranking every copy of one identity and classifying what lost.
  ///
  /// Every file row of the project is folded, in merge order: what the name-table merge displaced is outranked by the
  /// row that displaced it - same name within the project, so same identity, later row - so it loses here as it lost
  /// there, without a pass of its own.
  pub(super) fn build(project: &ArchiveProject, key: &IndexKey<'_>) -> Self {
    // Every placed copy as (engine identity, position), settled below once sorted.
    let mut placed: Vec<(String, u32)> = Vec::new();
    // Losers only, so an uncontested identity - which is nearly all of them - allocates nothing here at all.
    let mut losers: Vec<XrayArchiveLoser> = Vec::new();
    // Keyed by volume so the report reads in merge order; empty for nearly every set.
    let mut outside: BTreeMap<u32, XrayOutsideEntries> = BTreeMap::new();
    let rows: &[ArchiveFileDescriptor] = project.list_entries();
    // Whether each volume mounts at gamedata itself depends on the volume alone, so it is decided once per volume
    // rather than once per entry it holds.
    let at_data_root: Vec<bool> = match key {
      IndexKey::Logical(data_root) => project
        .list_archives()
        .iter()
        .map(|volume| data_root.is_mounted_at(&volume.mount_prefix))
        .collect(),
      IndexKey::Name => Vec::new(),
    };

    for (position, descriptor) in (0u32..).zip(rows) {
      if descriptor.is_directory {
        continue;
      }

      let normalized: String = match Self::find_place(project, key, &at_data_root, descriptor) {
        EntryPlace::Logical(identity) => identity,
        EntryPlace::Outside(registered) => {
          Self::count_outside(project, &mut outside, descriptor.volume, &registered);
          continue;
        }
        EntryPlace::Unnamed => continue,
      };

      placed.push((normalized, position));
    }

    // Sorted by identity and then by position, which is merge order, so every copy of one identity sits in one run and
    // a later copy comes after an earlier one; the winners then come out in key order, which builds the map in bulk
    // rather than by an ordered insert per identity.
    placed.sort_unstable();

    let mut winners: Vec<(String, u32)> = Vec::with_capacity(placed.len());

    for (identity, position) in placed {
      match winners.last_mut() {
        Some((incumbent_identity, incumbent)) if *incumbent_identity == identity => {
          // A later copy outranks the incumbent; compared rather than assumed, since precedence is what the engine
          // decides by.
          let (winner, loser): (u32, u32) =
            if rows[position as usize].get_precedence() > rows[*incumbent as usize].get_precedence() {
              (position, *incumbent)
            } else {
              (*incumbent, position)
            };

          *incumbent = winner;
          losers.push(XrayArchiveLoser {
            logical_path: identity,
            position: loser,
          });
        }
        _ => winners.push((identity, position)),
      }
    }

    let entries: BTreeMap<String, u32> = winners.into_iter().collect();

    let (collisions, shadowed) = Self::classify(project, &entries, losers);
    let outside: Vec<XrayOutsideEntries> = outside
      .into_values()
      .map(|mut volume| {
        volume.directories.sort();
        volume
      })
      .collect();

    Self {
      entries,
      collisions,
      shadowed,
      outside,
    }
  }

  /// Counts one file registered outside gamedata against its volume, under the first directory of its path.
  fn count_outside(
    project: &ArchiveProject,
    outside: &mut BTreeMap<u32, XrayOutsideEntries>,
    volume: u32,
    registered: &str,
  ) {
    let entries: &mut XrayOutsideEntries = outside.entry(volume).or_insert_with(|| XrayOutsideEntries {
      volume: Self::resolve_volume_path(project, volume),
      count: 0,
      directories: Vec::new(),
    });
    let first: &str = registered.split('\\').next().unwrap_or(registered);

    entries.count += 1;

    if !entries.directories.iter().any(|directory| directory == first) {
      entries.directories.push(first.to_string());
    }
  }

  /// Sorts each contested identity into the copies a patch buried and the copies nothing can reach.
  fn classify(
    project: &ArchiveProject,
    entries: &BTreeMap<String, u32>,
    losers: Vec<XrayArchiveLoser>,
  ) -> (Vec<XrayPathCollision>, Vec<XrayShadowedCopy>) {
    let rows: &[ArchiveFileDescriptor] = project.list_entries();
    let mut collisions: Vec<XrayPathCollision> = Vec::new();
    let mut shadowed: Vec<XrayShadowedCopy> = Vec::new();
    let mut contested: HashMap<String, Vec<&ArchiveFileDescriptor>> = HashMap::new();

    for loser in losers {
      contested
        .entry(loser.logical_path)
        .or_default()
        .push(&rows[loser.position as usize]);
    }

    for (logical_path, mut behind) in contested {
      let Some(winner) = entries.get(&logical_path).map(|position| &rows[*position as usize]) else {
        continue;
      };

      // Highest precedence first, so each copy is judged against the one directly ahead of it. The winner outranks
      // every one of them by construction, so it leads without being sorted in.
      behind.sort_by_key(|descriptor| Reverse(descriptor.get_precedence()));

      for (index, loser) in behind.iter().enumerate() {
        let ahead: &ArchiveFileDescriptor = if index == 0 { winner } else { behind[index - 1] };

        if ahead.volume == loser.volume {
          collisions.push(XrayPathCollision {
            kept: Self::resolve_site(project, ahead),
            logical_path: XrayLogicalPath::from_normalized(logical_path.clone()),
            unreachable: Self::resolve_site(project, loser),
          });
        } else {
          let asset: XrayAsset = XrayAsset::new(
            XrayLogicalPath::from_normalized(logical_path.clone()),
            Self::resolve_volume_container(project, loser.volume),
          );

          shadowed.push(XrayShadowedCopy::new(asset, u64::from(loser.size_real)));
        }
      }
    }

    // Sorted, so a report reads the same twice: the groups above come out of a `HashMap` in no order at all.
    collisions.sort_by(|first, second| first.logical_path.as_str().cmp(second.logical_path.as_str()));
    shadowed.sort_by(|first, second| first.asset.get_logical_path().cmp(second.asset.get_logical_path()));

    (collisions, shadowed)
  }

  /// Returns where the engine registers an entry, keyed as `key` asks; `at_data_root` says, per volume, whether it
  /// mounts at gamedata itself.
  fn find_place(
    project: &ArchiveProject,
    key: &IndexKey<'_>,
    at_data_root: &[bool],
    descriptor: &ArchiveFileDescriptor,
  ) -> EntryPlace {
    match key {
      IndexKey::Name => match XrayLogicalPath::normalize(&descriptor.name) {
        Ok(name) => EntryPlace::Logical(name),
        Err(error) => Self::skip(descriptor, &error),
      },
      IndexKey::Logical(data_root) => {
        let volume: &ArchiveDescriptor = match project.get_volume_of(descriptor) {
          Ok(volume) => volume,
          Err(error) => return Self::skip(descriptor, &error),
        };

        // Nearly every volume mounts at gamedata itself, whose entries' logical paths are their authored names, unless
        // a name is one no lookup spells.
        let identity: XrfResult<String> =
          if at_data_root[descriptor.volume as usize] && ArchiveDataRoot::is_spelled(&descriptor.authored_name) {
            XrayLogicalPath::normalize(&descriptor.authored_name)
          } else {
            let registered: String = volume.join_registered_path(&descriptor.authored_name);

            match data_root.find_below(&registered) {
              Some(below) if !below.is_empty() => XrayLogicalPath::normalize(below),
              // Registered at the gamedata directory itself, or where no lookup spells at all, as a doubled separator
              // does: not outside gamedata, nowhere.
              Some(_) => {
                return Self::skip(
                  descriptor,
                  &XrfError::invalid(format!("it registers at the gamedata directory '{registered}' itself")),
                );
              }
              None if !ArchiveDataRoot::is_spelled(&registered) => {
                return Self::skip(
                  descriptor,
                  &XrfError::invalid(format!("it registers at '{registered}', which no lookup spells")),
                );
              }
              None => {
                return match XrayLogicalPath::normalize(&registered) {
                  Ok(registered) => EntryPlace::Outside(registered),
                  Err(error) => Self::skip(descriptor, &error),
                };
              }
            }
          };

        match identity {
          Ok(identity) => EntryPlace::Logical(identity),
          Err(error) => Self::skip(descriptor, &error),
        }
      }
    }
  }

  /// Logs and returns a skipped entry that no path can name.
  fn skip(descriptor: &ArchiveFileDescriptor, error: &XrfError) -> EntryPlace {
    log::warn!("Skipping archive entry '{}': {error}", descriptor.name);

    EntryPlace::Unnamed
  }

  /// The volume one copy sits in, which is what a person needs to act on it.
  pub(super) fn resolve_volume_container(project: &ArchiveProject, volume: u32) -> XrayAssetContainer {
    XrayAssetContainer::Archive {
      path: Self::resolve_volume_path(project, volume),
    }
  }

  /// Returns the file of volume `volume`, or the set's root when there is none.
  fn resolve_volume_path(project: &ArchiveProject, volume: u32) -> PathBuf {
    project
      .list_archives()
      .get(volume as usize)
      .map_or_else(|| project.get_root().to_path_buf(), |volume| volume.path.clone())
  }

  /// Where an authored entry sits, for a collision diagnostic.
  fn resolve_site(project: &ArchiveProject, descriptor: &ArchiveFileDescriptor) -> XrayCollisionSite {
    XrayCollisionSite::Archived {
      name: descriptor.name.to_string(),
      volume: project
        .list_archives()
        .get(descriptor.volume as usize)
        .map(|volume| volume.path.clone())
        .unwrap_or_default(),
    }
  }
}
