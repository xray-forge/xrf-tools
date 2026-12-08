//! What exporting typed records to a record file and importing them back costs, beside the same export into a config.

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use xrf_error::{XrfError, XrfResult};
use xrf_ltx::{
  Ltx, LtxImportExport, LtxRead, LtxRecordReader, LtxRecordWriter, LtxSectionRead, LtxSectionWrite, LtxWrite,
};

/// Records to write, about a spawn's graph points file.
const RECORD_COUNT: usize = 4096;

/// A record shaped like a spawn's graph point: a few numbers, a vector and two names.
#[derive(Debug, PartialEq)]
struct Point {
  level_vertex_id: u32,
  game_vertex_id: u16,
  position: String,
  location: [u8; 4],
  name: String,
  connection_level: String,
}

impl Point {
  fn new(index: usize) -> Self {
    Self {
      level_vertex_id: index as u32 * 7,
      game_vertex_id: (index % 3000) as u16,
      position: format!("{}.25,-{}.5,{}.125", index % 900, index % 40, index % 700),
      location: [(index % 4) as u8, (index % 8) as u8, 0, 1],
      name: format!("graph_point_{index:05}"),
      connection_level: String::from("l01_escape"),
    }
  }
}

impl LtxImportExport for Point {
  fn import<L: LtxRead>(section_name: &str, ltx: &L) -> XrfResult<Self> {
    let section: &L::Section = ltx
      .section(section_name)
      .ok_or_else(|| XrfError::invalid(format!("Point section '{section_name}' should be defined")))?;
    let location: Vec<u8> = section
      .get("location")
      .unwrap_or_default()
      .split(',')
      .map(|part| {
        part
          .trim()
          .parse()
          .map_err(|_| XrfError::invalid("A location part is a byte"))
      })
      .collect::<XrfResult<Vec<u8>>>()?;

    Ok(Self {
      level_vertex_id: section.read_field("level_vertex_id")?,
      game_vertex_id: section.read_field("game_vertex_id")?,
      position: section.read_field("position")?,
      location: location
        .try_into()
        .map_err(|_| XrfError::invalid("A location holds four numbers"))?,
      name: section.read_field("name")?,
      connection_level: section.read_field("connection_level")?,
    })
  }

  fn export(&self, section_name: &str, ltx: &mut impl LtxWrite) -> XrfResult {
    let [first, second, third, fourth] = self.location;

    ltx
      .with_section(section_name)
      .set("level_vertex_id", self.level_vertex_id)
      .set("game_vertex_id", self.game_vertex_id)
      .set("position", &self.position)
      .set("location", format_args!("{first},{second},{third},{fourth}"))
      .set("name", &self.name)
      .set("connection_level", &self.connection_level);

    Ok(())
  }
}

fn bench_binding(criterion: &mut Criterion) {
  let mut group = criterion.benchmark_group("binding");
  let points: Vec<Point> = (0..RECORD_COUNT).map(Point::new).collect();
  let names: Vec<String> = (0..RECORD_COUNT).map(|index| index.to_string()).collect();
  let write_records = || -> XrfResult<Vec<u8>> {
    let mut writer: LtxRecordWriter = LtxRecordWriter::new();

    for (point, name) in points.iter().zip(&names) {
      point.export(name, &mut writer)?;
    }

    writer.into_bytes()
  };
  let bytes: Vec<u8> = write_records().expect("the records to write");
  let text: String = String::from_utf8(bytes.clone()).expect("ASCII records");
  let read_records = |text: &str| -> XrfResult<Vec<Point>> {
    let mut read: Vec<Point> = Vec::with_capacity(RECORD_COUNT);

    LtxRecordReader::read_str(text, |record| {
      read.push(Point::import(record.get_name(), record)?);

      Ok(())
    })?;

    Ok(read)
  };

  assert_eq!(read_records(&text).expect("the records to read back"), points);

  group.throughput(Throughput::Elements(RECORD_COUNT as u64));
  group.bench_function(BenchmarkId::new("record_writer", RECORD_COUNT), |bencher| {
    bencher.iter(|| black_box(write_records()));
  });
  group.bench_function(BenchmarkId::new("record_reader", RECORD_COUNT), |bencher| {
    bencher.iter(|| black_box(read_records(black_box(&text))));
  });

  // The same export into a config, which a caller can still read and change before writing it.
  let export_config = || -> XrfResult<Vec<u8>> {
    let mut ltx: Ltx = Ltx::new();

    for (point, name) in points.iter().zip(&names) {
      point.export(name, &mut ltx)?;
    }

    ltx.write_to_bytes()
  };

  assert_eq!(export_config().expect("the records to write as a config"), bytes);

  group.bench_function(BenchmarkId::new("config_export", RECORD_COUNT), |bencher| {
    bencher.iter(|| black_box(export_config()));
  });

  group.finish();
}

criterion_group!(benches, bench_binding);
criterion_main!(benches);
