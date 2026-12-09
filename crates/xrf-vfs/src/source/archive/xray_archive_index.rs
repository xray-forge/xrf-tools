use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::path::PathBuf;

use xrf_archive::{ArchiveDataRoot, ArchiveDescriptor, ArchiveFileDescriptor, ArchiveProject};
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};

use crate::asset::{XrayAsset, XrayAssetContainer};
use crate::path::{XrayCollisionSite, XrayLogicalPath, XrayPathCollision};
use crate::search::XrayShadowedCopy;
use crate::source::XrayOutsideEntries;
use crate::source::archive::{EntryPlace, IndexKey};

/// What one fold of a volume set onto engine identities produced.
pub(crate) struct XrayArchiveIndex {
  /// The copy each engine identity resolves to.
  pub(super) entries: BTreeMap<String, ArchiveFileDescriptor>,
  /// Copies no lookup reaches, because another entry of the same volume claims their identity.
  pub(super) collisions: Vec<XrayPathCollision>,
  /// Copies a higher-ranked volume overrode, in engine-path order.
  pub(super) shadowed: Vec<XrayShadowedCopy>,
  /// Files registered outside the gamedata directory, per volume in merge order.
  pub(super) outside: Vec<XrayOutsideEntries>,
}

impl XrayArchiveIndex {
  /// Folds authored names to engine identities, ranking every copy of one identity and classifying what lost.
  pub(super) fn build(project: &ArchiveProject, key: &IndexKey<'_>) -> Self {
    let mut entries: BTreeMap<String, ArchiveFileDescriptor> = BTreeMap::new();
    // Losers only, so an uncontested identity - which is nearly all of them - allocates nothing here at all.
    let mut losers: Vec<(String, &ArchiveFileDescriptor)> = Vec::new();
    // Keyed by volume so the report reads in merge order; empty for nearly every set.
    let mut outside: BTreeMap<u32, XrayOutsideEntries> = BTreeMap::new();
    let mut place = |descriptor: &ArchiveFileDescriptor| match Self::find_place(project, key, descriptor) {
      EntryPlace::Logical(identity) => Some(identity),
      EntryPlace::Outside(registered) => {
        let volume: &mut XrayOutsideEntries = outside.entry(descriptor.volume).or_insert_with(|| XrayOutsideEntries {
          volume: Self::resolve_volume_path(project, descriptor.volume),
          count: 0,
          directories: Vec::new(),
        });
        let first: &str = registered.split('\\').next().unwrap_or(&registered);

        volume.count += 1;

        if !volume.directories.iter().any(|directory| directory == first) {
          volume.directories.push(first.to_string());
        }

        None
      }
      EntryPlace::Unnamed => None,
    };

    for descriptor in project.files.values() {
      if descriptor.is_directory {
        continue;
      }

      let Some(normalized) = place(descriptor) else {
        continue;
      };

      match entries.entry(normalized) {
        Entry::Vacant(slot) => {
          slot.insert(descriptor.clone());
        }
        Entry::Occupied(mut slot) => {
          if descriptor.get_precedence() > slot.get().get_precedence() {
            let incumbent: &ArchiveFileDescriptor = project
              .files
              .get(&slot.get().name)
              .expect("an indexed name belongs to the table it was read from");

            losers.push((slot.key().clone(), incumbent));
            slot.insert(descriptor.clone());
          } else {
            losers.push((slot.key().clone(), descriptor));
          }
        }
      }
    }

    // What the name-table merge overwrote. Each is outranked by the entry that displaced it - same name within the
    // project, so same mount, later volume - so one can never win its identity, and every one of them is a loser
    // without being compared.
    for descriptor in &project.shadowed {
      if descriptor.is_directory {
        continue;
      }

      if let Some(normalized) = place(descriptor) {
        losers.push((normalized, descriptor));
      }
    }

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

  /// Sorts each contested identity into the copies a patch buried and the copies nothing can reach.
  fn classify(
    project: &ArchiveProject,
    entries: &BTreeMap<String, ArchiveFileDescriptor>,
    losers: Vec<(String, &ArchiveFileDescriptor)>,
  ) -> (Vec<XrayPathCollision>, Vec<XrayShadowedCopy>) {
    let mut collisions: Vec<XrayPathCollision> = Vec::new();
    let mut shadowed: Vec<XrayShadowedCopy> = Vec::new();
    let mut contested: HashMap<String, Vec<&ArchiveFileDescriptor>> = HashMap::new();

    for (logical_path, descriptor) in losers {
      contested.entry(logical_path).or_default().push(descriptor);
    }

    for (logical_path, mut behind) in contested {
      let Some(winner) = entries.get(&logical_path) else {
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

  /// Returns where the engine registers an entry, keyed as `key` asks.
  fn find_place(project: &ArchiveProject, key: &IndexKey<'_>, descriptor: &ArchiveFileDescriptor) -> EntryPlace {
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
          if data_root.is_mounted_at(&volume.mount_prefix) && ArchiveDataRoot::is_spelled(&descriptor.authored_name) {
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
      .archives
      .get(volume as usize)
      .map_or_else(|| project.root.clone(), |volume| volume.path.clone())
  }

  /// Where an authored entry sits, for a collision diagnostic.
  fn resolve_site(project: &ArchiveProject, descriptor: &ArchiveFileDescriptor) -> XrayCollisionSite {
    XrayCollisionSite::Archived {
      name: descriptor.name.to_string(),
      volume: project
        .archives
        .get(descriptor.volume as usize)
        .map(|volume| volume.path.clone())
        .unwrap_or_default(),
    }
  }
}
