use std::cmp::Reverse;
use std::path::PathBuf;

use xrf_archive::{ArchiveDataRoot, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveProject};
use xrf_collections::{BTreeMap, HashMap};
use xrf_error::{XrfError, XrfResult};

use crate::asset::{XrayAsset, XrayAssetContainer};
use crate::path::{XrayCollisionSite, XrayLogicalPath, XrayPathCollision};
use crate::search::XrayShadowedCopy;
use crate::source::XrayOutsideEntries;
use crate::source::archive::{EntryPlace, IndexKey, XrayArchiveLoser};

/// Index of a volume set by engine identity.
pub(crate) struct XrayArchiveIndex {
  /// Position in [`ArchiveProject::list_entries`] of the copy each engine identity resolves to.
  pub(super) entries: BTreeMap<String, u32>,
  /// Copies no lookup reaches, because another entry of the same volume has their identity.
  pub(super) collisions: Vec<XrayPathCollision>,
  /// Copies a higher-ranked volume overrode, in engine-path order.
  pub(super) shadowed: Vec<XrayShadowedCopy>,
  /// Files registered outside the gamedata directory, per volume in merge order.
  pub(super) outside: Vec<XrayOutsideEntries>,
}

impl XrayArchiveIndex {
  /// Indexes every file row of the project by engine identity, ranking the copies of one identity and sorting out the
  /// losers.
  ///
  /// Rows are read in merge order, so a row the name-table merge displaced also loses here to the later row that
  /// displaced it.
  pub(super) fn build(project: &ArchiveProject, key: &IndexKey<'_>) -> Self {
    // Every placed copy as (engine identity, position).
    let mut placed: Vec<(String, u32)> = Vec::new();
    // Only losers are collected, so the usual uncontested identity allocates nothing here.
    let mut losers: Vec<XrayArchiveLoser> = Vec::new();
    // Keyed by volume, so the report is in merge order.
    let mut outside: BTreeMap<u32, XrayOutsideEntries> = BTreeMap::new();
    let rows: &[ArchiveFileDescriptor] = project.list_entries();
    // Depends on the volume alone, so it is decided once per volume instead of once per entry.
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

    // Sorted by identity, then position, so copies of one identity are adjacent and later copies come last. The winners
    // then come out in key order, which builds the map in bulk.
    placed.sort_unstable();

    let mut winners: Vec<(String, u32)> = Vec::with_capacity(placed.len());

    for (identity, position) in placed {
      match winners.last_mut() {
        Some((incumbent_identity, incumbent)) if *incumbent_identity == identity => {
          // Compared instead of assumed, because the engine decides by precedence.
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

  /// Counts one file registered outside gamedata for its volume, under the first directory of its path.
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

  /// Sorts the losers into collisions and shadowed copies.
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

      // Highest precedence first, so each copy is compared with the one directly ahead of it. The winner outranks them
      // all, so it leads without being sorted in.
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

          shadowed.push(XrayShadowedCopy::new(asset, loser.size_real));
        }
      }
    }

    // Sorted, because the groups above come out of a `HashMap` in no fixed order.
    collisions.sort_by(|first, second| first.logical_path.as_str().cmp(second.logical_path.as_str()));
    shadowed.sort_by(|first, second| first.asset.get_logical_path().cmp(second.asset.get_logical_path()));

    (collisions, shadowed)
  }

  /// Returns the place the engine registers an entry at, keyed as `key` asks. `at_data_root` tells per volume whether
  /// it mounts at gamedata itself.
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

        // Nearly every volume mounts at gamedata itself, so an entry's logical path is its authored name when that name
        // is valid.
        let identity: XrfResult<String> =
          if at_data_root[descriptor.volume as usize] && ArchiveDataRoot::is_spelled(&descriptor.authored_name) {
            XrayLogicalPath::normalize(&descriptor.authored_name)
          } else {
            let registered: String = volume.join_registered_path(&descriptor.authored_name);

            match data_root.find_below(&registered) {
              Some(below) if !below.is_empty() => XrayLogicalPath::normalize(below),
              // The gamedata directory itself, or a name no lookup can spell, such as one with a doubled separator.
              // Neither is outside gamedata.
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

  /// Logs an entry no path can name and returns [`EntryPlace::Unnamed`].
  fn skip(descriptor: &ArchiveFileDescriptor, error: &XrfError) -> EntryPlace {
    log::warn!("Skipping archive entry '{}': {error}", descriptor.name);

    EntryPlace::Unnamed
  }

  /// Returns the container of a copy: its volume file.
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

  /// Returns the location of an authored entry, for a collision report.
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
