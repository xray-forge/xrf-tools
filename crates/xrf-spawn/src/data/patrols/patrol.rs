use serde::{Deserialize, Serialize};
use xrf_chunk::{
  ChunkDataSource, ChunkIterator, ChunkReadWrite, ChunkReadWriteList, ChunkReader, ChunkWriter, XrayRead, XrayWrite,
};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{Ltx, LtxImportExport, LtxSectionWrite, LtxWrite, Section};
use xrf_utils::{assert_equal, assert_length, narrow_format_size, new_bounded_vec};

use crate::data::patrols::patrol_link::PatrolLink;
use crate::data::patrols::patrol_point::PatrolPoint;

/// Patrols list is represented by list of samples containing patrol chunk.
/// 0...N, where N is chunk.
///
/// `CPatrolPathStorage::load`, `CPatrolPath::load_raw` in xray codebase.
///
/// Patrol chunk has the following structure:
/// 0 - metadata
///   - name
/// 1 - data
///     0 - points count
///     1 - patrol points
///     2 - patrol points links
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Patrol {
  pub name: String,
  pub points: Vec<PatrolPoint>,
  pub links: Vec<PatrolLink>,
}

impl Patrol {
  pub const META_CHUNK_ID: u32 = 0;
  pub const DATA_CHUNK_ID: u32 = 1;
  pub const DATA_POINT_COUNT_CHUNK_ID: u32 = 0;
  pub const DATA_POINT_DATA_CHUNK_ID: u32 = 1;
  pub const DATA_LIST_CHUNK_ID: u32 = 2;

  /// Sections one imported link occupies in the links file.
  pub const MIN_LINK_SECTIONS: u64 = 1;

  /// Sections one imported point occupies in the points file.
  pub const MIN_POINT_SECTIONS: u64 = 1;

  /// Refuse a link from or to a point the patrol does not hold: `CGraphAbstract::add_edge` looks both ends up and
  /// dereferences what it finds.
  fn assert_links_in_range(&self) -> XrfResult {
    let count: usize = self.points.len();

    for link in &self.links {
      for point in std::iter::once(link.index).chain(link.links.iter().map(|(to, _)| *to)) {
        if point as usize >= count {
          return Err(XrfError::new_invalid_error(format!(
            "Patrol '{}' links point {point}, it holds {count} points",
            self.name
          )));
        }
      }
    }

    Ok(())
  }
}

impl ChunkReadWriteList for Patrol {
  /// Read chunk as list of patrol samples.
  fn read_list<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Vec<Self>> {
    let mut patrols: Vec<Self> = Vec::new();

    for patrol_reader in ChunkIterator::from_start(reader)? {
      let mut patrol_reader: ChunkReader<D> = patrol_reader?;

      patrols.push(Self::read(&mut patrol_reader)?);
    }

    reader.assert_read("Chunk data should be read for patrols list")?;

    Ok(patrols)
  }

  /// Write list of patrols into chunk writer.
  fn write_list(writer: &mut ChunkWriter, list: &[Self]) -> XrfResult {
    for (index, patrol) in list.iter().enumerate() {
      let mut patrol_writer: ChunkWriter = ChunkWriter::new();

      patrol.write(&mut patrol_writer)?;

      patrol_writer.flush_chunk_into(writer, narrow_format_size(index, "patrol chunk id")?)?;
    }

    Ok(())
  }
}

impl ChunkReadWrite for Patrol {
  /// Read chunk as patrol.
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let mut meta_reader: ChunkReader<D> = reader.read_child_by_index(Self::META_CHUNK_ID)?;
    let mut data_reader: ChunkReader<D> = reader.read_child_by_index(Self::DATA_CHUNK_ID)?;

    let mut point_count_reader: ChunkReader<D> = data_reader.read_child_by_index(Self::DATA_POINT_COUNT_CHUNK_ID)?;
    let mut points_reader: ChunkReader<D> = data_reader.read_child_by_index(Self::DATA_POINT_DATA_CHUNK_ID)?;
    let mut links_reader: ChunkReader<D> = data_reader.read_child_by_index(Self::DATA_LIST_CHUNK_ID)?;

    let name: String = meta_reader.read_w1251_string()?;

    assert_equal(
      name.len() + 1,
      meta_reader.size as usize,
      "Expect correct patrol name data to be read",
    )?; // Count null termination char.

    let points_count: u32 = point_count_reader.read_u32()?;
    let points: Vec<PatrolPoint> = points_reader.read_xr_list()?;
    let links: Vec<PatrolLink> = links_reader.read_xr_list()?;

    assert_length(
      &points,
      points_count as usize,
      "Expected defined count of patrol points to be read",
    )?;
    reader.assert_read("Expect patrol chunk to be ended")?;

    let patrol: Self = Self { name, points, links };

    patrol.assert_links_in_range()?;

    Ok(patrol)
  }

  /// Write single patrol entity into chunk writer.
  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    self.assert_links_in_range()?;

    let mut meta_writer: ChunkWriter = ChunkWriter::new();
    let mut data_writer: ChunkWriter = ChunkWriter::new();

    let mut point_count_writer: ChunkWriter = ChunkWriter::new();
    let mut points_writer: ChunkWriter = ChunkWriter::new();
    let mut links_writer: ChunkWriter = ChunkWriter::new();

    meta_writer.write_w1251_string(&self.name)?;
    meta_writer.flush_chunk_into(writer, Self::META_CHUNK_ID)?;

    point_count_writer.write_u32(narrow_format_size(self.points.len(), "patrol points")?)?;
    point_count_writer.flush_chunk_into(&mut data_writer, Self::DATA_POINT_COUNT_CHUNK_ID)?;

    points_writer.write_xr_list(&self.points)?;
    points_writer.flush_chunk_into(&mut data_writer, Self::DATA_POINT_DATA_CHUNK_ID)?;

    links_writer.write_xr_list(&self.links)?;
    links_writer.flush_chunk_into(&mut data_writer, Self::DATA_LIST_CHUNK_ID)?;

    data_writer.flush_chunk_into(writer, Self::DATA_CHUNK_ID)?;

    Ok(())
  }
}

// todo: Generic import-export impl.
impl Patrol {
  /// Import patrols data from provided path.
  pub fn import(
    section_name: &str,
    patrols_ltx: &Ltx,
    patrol_points_ltx: &Ltx,
    patrol_links_ltx: &Ltx,
  ) -> XrfResult<Self> {
    let section: &Section = patrols_ltx.section(section_name).ok_or_else(|| {
      XrfError::new_invalid_error(format!(
        "Patrol section '{}' should be defined in ltx file ({})",
        section_name,
        file!()
      ))
    })?;

    let name: String = section.read_field("name")?;
    let points_count: usize = section.read_field("points_count")?;
    let links_count: usize = section.read_field("links_count")?;

    // Every point and link is imported from its own section, so neither file can hold more than it has sections.
    let mut points: Vec<PatrolPoint> = new_bounded_vec(
      points_count as u64,
      patrol_points_ltx.len() as u64,
      Self::MIN_POINT_SECTIONS,
      "patrol points",
    )?;
    let mut links: Vec<PatrolLink> = new_bounded_vec(
      links_count as u64,
      patrol_links_ltx.len() as u64,
      Self::MIN_LINK_SECTIONS,
      "patrol links",
    )?;

    for index in 0..points_count {
      points.push(PatrolPoint::import(&format!("{name}.{index}"), patrol_points_ltx)?);
    }

    for index in 0..links_count {
      links.push(PatrolLink::import(&format!("{name}.{index}"), patrol_links_ltx)?);
    }

    assert_length(&links, links_count, "Expect defined count of patrols to be imported")?;

    Ok(Self { name, points, links })
  }

  /// Export patrol data into ltx config files.
  /// Creates separate files for patrols, points and links: each point and link in a section keyed by its index, as no
  /// name is safe in a section header, the point's name among its fields.
  pub fn export(
    &self,
    section_name: &str,
    patrols_ltx: &mut impl LtxWrite,
    patrol_points_ltx: &mut impl LtxWrite,
    patrol_links_ltx: &mut impl LtxWrite,
  ) -> XrfResult {
    patrols_ltx
      .with_section(section_name)
      .set("name", &self.name)
      .set("points_count", self.points.len())
      .set("links_count", self.links.len());

    for (index, point) in self.points.iter().enumerate() {
      point.export(&format!("{}.{}", self.name, index), patrol_points_ltx)?;
    }

    for (index, link) in self.links.iter().enumerate() {
      link.export(&format!("{}.{}", self.name, index), patrol_links_ltx)?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use std::fs::File;
  use std::io::{Seek, SeekFrom, Write, read_to_string};
  use std::path::Path;

  use serde_json::to_string_pretty;
  use xrf_chunk::{ChunkReadWrite, ChunkReadWriteList, ChunkReader, ChunkWriter};
  use xrf_error::{MapXrfErr, XrfResult};
  use xrf_ltx::{Ltx, LtxSectionWrite};
  use xrf_math::Vector3d;
  use xrf_test_utils::{FileSlice, GeneratedResources};

  use crate::data::patrols::patrol::Patrol;
  use crate::data::patrols::patrol_link::PatrolLink;
  use crate::data::patrols::patrol_point::PatrolPoint;

  #[test]
  fn test_read_write() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();
    let filename: String = GeneratedResources::sample_name(file!(), "read_write.chunk");

    let original: Patrol = Patrol {
      name: String::from("patrol-name"),
      points: vec![
        PatrolPoint {
          name: String::from("patrol-point-1"),
          position: Vector3d::new(7.5, -2.3, -100.0),
          flags: 33,
          level_vertex_id: 63463634,
          game_vertex_id: 555,
        },
        PatrolPoint {
          name: String::from("patrol-point-2"),
          position: Vector3d::new(2.5, -5.3, 3.0),
          flags: 64,
          level_vertex_id: 5500,
          game_vertex_id: 666,
        },
      ],
      links: vec![PatrolLink {
        index: 0,
        links: vec![(1, 50.5), (0, 60.25)],
      }],
    };

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written(), 210);

    let bytes_written: usize = writer.flush_chunk_into(&mut GeneratedResources::overwrite(&filename)?, 0)?;

    assert_eq!(bytes_written, 210);

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;

    assert_eq!(file.bytes_remaining(), 210 + 8);
    assert_eq!(
      Patrol::read(&mut ChunkReader::from_slice(file)?.read_child_by_index(0)?)?,
      original
    );

    Ok(())
  }

  // The engine looks both points of a link up to add its edge.
  #[test]
  fn refuses_to_write_a_link_to_a_point_it_does_not_hold() {
    let patrol: Patrol = Patrol {
      name: String::from("patrol-name"),
      points: vec![PatrolPoint {
        name: String::from("wp00"),
        position: Vector3d::new(0.0, 0.0, 0.0),
        flags: 0,
        level_vertex_id: 0,
        game_vertex_id: 0,
      }],
      links: vec![PatrolLink {
        index: 0,
        links: vec![(1, 1.0)],
      }],
    };

    let error: String = patrol
      .write(&mut ChunkWriter::new())
      .expect_err("a link to a second point")
      .to_string();

    assert!(
      error.contains("Patrol 'patrol-name' links point 1, it holds 1 points"),
      "{error}"
    );
  }

  #[test]
  fn test_read_write_list() -> XrfResult {
    let mut writer: ChunkWriter = ChunkWriter::new();
    let filename: String = GeneratedResources::sample_name(file!(), "read_write_list.chunk");

    let original: Vec<Patrol> = vec![
      Patrol {
        name: String::from("patrol-1"),
        points: vec![
          PatrolPoint {
            name: String::from("patrol-point-1"),
            position: Vector3d::new(10.5, -20.3, 10.0),
            flags: 33,
            level_vertex_id: 250,
            game_vertex_id: 555,
          },
          PatrolPoint {
            name: String::from("patrol-point-2"),
            position: Vector3d::new(20.5, -50.3, 30.0),
            flags: 64,
            level_vertex_id: 5500,
            game_vertex_id: 666,
          },
        ],
        links: vec![PatrolLink {
          index: 0,
          links: vec![(1, 50.5), (0, 60.25)],
        }],
      },
      Patrol {
        name: String::from("patrol-2"),
        points: vec![
          PatrolPoint {
            name: String::from("patrol-point-1"),
            position: Vector3d::new(70.5, -40.3, 30.0),
            flags: 1,
            level_vertex_id: 601,
            game_vertex_id: 541,
          },
          PatrolPoint {
            name: String::from("patrol-point-2"),
            position: Vector3d::new(20.5, -50.3, 30.0),
            flags: 0,
            level_vertex_id: 600,
            game_vertex_id: 542,
          },
        ],
        links: vec![PatrolLink {
          index: 0,
          links: vec![(1, 50.5), (0, 60.25)],
        }],
      },
    ];

    Patrol::write_list(&mut writer, &original)?;

    assert_eq!(writer.bytes_written(), 430);

    let bytes_written: usize = writer.flush_chunk_into(&mut GeneratedResources::overwrite(&filename)?, 0)?;

    assert_eq!(bytes_written, 430);

    let file: FileSlice = GeneratedResources::open_slice(&filename)?;

    assert_eq!(file.bytes_remaining(), 430 + 8);
    assert_eq!(
      Patrol::read_list(&mut ChunkReader::from_slice(file)?.read_child_by_index(0)?)?,
      original
    );

    Ok(())
  }

  // Anomaly ships point names with trailing whitespace, which ltx values trim: only the section name keeps it.
  #[test]
  fn test_import_export_preserves_padded_point_names() -> XrfResult {
    let original: Patrol = Patrol {
      name: String::from("depo_terrain_camper_2_walk"),
      points: vec![PatrolPoint {
        name: String::from("wp00 "),
        position: Vector3d::new(428.2036, 9.95521, -73.75238),
        flags: 1,
        level_vertex_id: 1393284,
        game_vertex_id: 4553,
      }],
      links: vec![],
    };

    let patrol_config_path: &Path = &GeneratedResources::sample_path(file!(), "padded_names.ltx");
    let points_config_path: &Path = &GeneratedResources::sample_path(file!(), "padded_names_points.ltx");
    let links_config_path: &Path = &GeneratedResources::sample_path(file!(), "padded_names_links.ltx");

    let mut patrol_ltx: Ltx = Ltx::new();
    let mut points_ltx: Ltx = Ltx::new();
    let mut links_ltx: Ltx = Ltx::new();

    original.export(&original.name, &mut patrol_ltx, &mut points_ltx, &mut links_ltx)?;

    patrol_ltx.write_to(&mut GeneratedResources::overwrite_path(patrol_config_path)?)?;
    points_ltx.write_to(&mut GeneratedResources::overwrite_path(points_config_path)?)?;
    links_ltx.write_to(&mut GeneratedResources::overwrite_path(links_config_path)?)?;

    let imported: Patrol = Patrol::import(
      &original.name,
      &Ltx::read_from_path(patrol_config_path)?,
      &Ltx::read_from_path(points_config_path)?,
      &Ltx::read_from_path(links_config_path)?,
    )?;

    assert_eq!(imported.points.first().unwrap().name, "wp00 ");
    assert_eq!(imported, original);

    Ok(())
  }

  // Clear Sky's `gar_smart_terrain_3_7_unique_searcher_3_look` names a point with flags and a condition in braces.
  #[test]
  fn keys_each_point_by_its_index_whatever_its_name_holds() -> XrfResult {
    let names: [&str; 5] = [
      "wp00|a={+gar_conc_camp_arbaiten_3}probe_way",
      "a;b",
      "c,d",
      "\"open",
      "wp00 ",
    ];
    let original: Patrol = Patrol {
      name: String::from("look"),
      points: names
        .iter()
        .zip(0u32..)
        .map(|(name, index)| PatrolPoint {
          name: String::from(*name),
          position: Vector3d::new(index as f32, 0.0, 0.0),
          flags: index,
          level_vertex_id: index,
          game_vertex_id: 1,
        })
        .collect(),
      links: vec![],
    };
    let mut patrols_ltx: Ltx = Ltx::new();
    let mut points_ltx: Ltx = Ltx::new();
    let mut links_ltx: Ltx = Ltx::new();

    original.export(&original.name, &mut patrols_ltx, &mut points_ltx, &mut links_ltx)?;

    let reread = |ltx: &Ltx| -> XrfResult<Ltx> {
      Ltx::read_from_str(&String::from_utf8(ltx.write_to_bytes()?).expect("ASCII text"))
    };
    let points_ltx: Ltx = reread(&points_ltx)?;

    assert_eq!(
      points_ltx.sections().collect::<Vec<&str>>(),
      ["look.0", "look.1", "look.2", "look.3", "look.4"]
    );
    assert_eq!(points_ltx.get_from("look.0", "name"), Some(names[0]));
    assert_eq!(points_ltx.get_from("look.2", "name"), Some(names[2]));
    assert!(
      ["look.1", "look.3", "look.4"]
        .iter()
        .all(|section| points_ltx.get_from(section, "name_bytes").is_some()),
      "a comment, an open quote and padding no value carries"
    );
    assert_eq!(
      Patrol::import(&original.name, &reread(&patrols_ltx)?, &points_ltx, &links_ltx)?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_import_export() -> XrfResult {
    let original: Patrol = Patrol {
      name: String::from("patrol-name-exp"),
      points: vec![
        PatrolPoint {
          name: String::from("patrol-point-1-exp"),
          position: Vector3d::new(7.5, -2.42, -4.0),
          flags: 53,
          level_vertex_id: 2533,
          game_vertex_id: 512,
        },
        PatrolPoint {
          name: String::from("patrol-point-2-exp"),
          position: Vector3d::new(4.5, -5.3, 4.5),
          flags: 12,
          level_vertex_id: 23421,
          game_vertex_id: 5233,
        },
        PatrolPoint {
          name: String::from("patrol-point-1-exp"),
          position: Vector3d::new(3.5, -7.3, 1.5),
          flags: 6,
          level_vertex_id: 23421,
          game_vertex_id: 5233,
        },
      ],
      links: vec![PatrolLink {
        index: 0,
        links: vec![(22, 34.5), (24, 553.25)],
      }],
    };

    let patrol_config_path: &Path = &GeneratedResources::sample_path(file!(), "import_export.ltx");
    let points_config_path: &Path = &GeneratedResources::sample_path(file!(), "import_export_points.ltx");
    let links_config_path: &Path = &GeneratedResources::sample_path(file!(), "import_export_links.ltx");

    let mut patrol_file: File = GeneratedResources::overwrite_path(patrol_config_path)?;
    let mut points_file: File = GeneratedResources::overwrite_path(points_config_path)?;
    let mut links_file: File = GeneratedResources::overwrite_path(links_config_path)?;

    let mut patrol_ltx: Ltx = Ltx::new();
    let mut links_ltx: Ltx = Ltx::new();
    let mut points_ltx: Ltx = Ltx::new();

    original.export(&original.name, &mut patrol_ltx, &mut points_ltx, &mut links_ltx)?;

    patrol_ltx.write_to(&mut patrol_file)?;
    points_ltx.write_to(&mut points_file)?;
    links_ltx.write_to(&mut links_file)?;

    assert_eq!(
      Patrol::import(
        &original.name,
        &Ltx::read_from_path(patrol_config_path)?,
        &Ltx::read_from_path(points_config_path)?,
        &Ltx::read_from_path(links_config_path)?,
      )?,
      original
    );

    Ok(())
  }

  #[test]
  fn test_serialize_deserialize() -> XrfResult {
    let original: Patrol = Patrol {
      name: String::from("patrol-name-serde"),
      points: vec![
        PatrolPoint {
          name: String::from("patrol-point-1-serde"),
          position: Vector3d::new(4.5, -5.42, -3.2),
          flags: 83,
          level_vertex_id: 4657,
          game_vertex_id: 457,
        },
        PatrolPoint {
          name: String::from("patrol-point-2-serde"),
          position: Vector3d::new(6.21, -5.34, 3.23),
          flags: 53,
          level_vertex_id: 6345,
          game_vertex_id: 15211,
        },
      ],
      links: vec![PatrolLink {
        index: 0,
        links: vec![(32, 34.5), (24, 53.25)],
      }],
    };

    let mut file: File =
      GeneratedResources::overwrite_path(GeneratedResources::sample_path(file!(), "serialize_deserialize.json"))?;

    file.write_all(to_string_pretty(&original).map_serialization_err()?.as_bytes())?;
    file.seek(SeekFrom::Start(0))?;

    let serialized: String = read_to_string(&mut file)?;

    assert_eq!(serialized.to_string(), serialized);
    assert_eq!(
      original,
      serde_json::from_str::<Patrol>(&serialized).map_serialization_err()?
    );

    Ok(())
  }

  #[test]
  fn rejects_a_link_count_larger_than_the_links_file_before_reserving_it() -> XrfResult {
    let original: Patrol = Patrol {
      name: String::from("hostile-count-patrol"),
      points: vec![PatrolPoint {
        name: String::from("wp00"),
        position: Vector3d::new(1.0, 2.0, 3.0),
        flags: 1,
        level_vertex_id: 12,
        game_vertex_id: 24,
      }],
      links: vec![],
    };

    let mut patrols_ltx: Ltx = Ltx::new();
    let mut points_ltx: Ltx = Ltx::new();
    let mut links_ltx: Ltx = Ltx::new();

    original.export(&original.name, &mut patrols_ltx, &mut points_ltx, &mut links_ltx)?;

    // The links file holds no sections at all, so no count above zero can be imported from it.
    patrols_ltx.with_section(&original.name).set("links_count", "1000");

    let error: String = Patrol::import(&original.name, &patrols_ltx, &points_ltx, &links_ltx)
      .expect_err("expect the declared link count to exceed the links file")
      .to_string();

    assert!(
      error.contains("patrol links declares 1000 entries"),
      "Unexpected error: {error}"
    );

    Ok(())
  }
}
