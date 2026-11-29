use std::io::{self, BufRead};

use crate::read::log_record::LogRecord;
use crate::read::log_record_head::LogRecordHead;

/// The records of a log file read from a place in it, in order, each its first line and every further line: a reader of
/// a log keeps or drops a record whole. It holds one record at a time, a line held to [`Self::LONGEST_LINE`], so a log
/// of any size is read in bounded memory. Lines before the first record's first line, as where a read starts within a
/// record, are skipped; a last line not yet ended is left for a later read.
pub struct LogRecords<R: BufRead> {
  reader: R,
  /// Where the next byte read lies in the file.
  offset: u64,
  /// Where the line after the last whole line read starts.
  end: u64,
  /// The record read last, until a line shows it ended.
  pending: Option<LogRecord>,
  line: Vec<u8>,
}

impl<R: BufRead> LogRecords<R> {
  /// How much of a line is kept: a record's first line and its further lines are rarely past a few hundred bytes, and
  /// a line past this is a dump nobody reads whole.
  pub const LONGEST_LINE: usize = 16 * 1024;

  /// The records `reader` reads, its first byte lying at `offset` in the file.
  pub fn new(reader: R, offset: u64) -> Self {
    Self {
      reader,
      offset,
      end: offset,
      pending: None,
      line: Vec::new(),
    }
  }

  /// Where the line after the last whole line read starts: past every record answered once the records are read out,
  /// so a later read from it answers only records logged after.
  pub fn get_end(&self) -> u64 {
    self.end
  }

  /// The next whole line with where it starts, its line ending left off and its text past [`Self::LONGEST_LINE`] cut;
  /// none at the end of the file, or where the last line is not yet ended.
  ///
  /// # Errors
  ///
  /// Returns why the file could not be read.
  fn read_line(&mut self) -> io::Result<Option<(u64, String)>> {
    let start: u64 = self.offset;
    let mut length: usize = 0;

    self.line.clear();

    loop {
      let available: &[u8] = self.reader.fill_buf()?;

      if available.is_empty() {
        return Ok(None);
      }

      let ended: Option<usize> = available.iter().position(|byte| *byte == b'\n');
      let taken: usize = ended.map_or(available.len(), |index| index + 1);
      let room: usize = Self::LONGEST_LINE.saturating_sub(self.line.len());

      self.line.extend_from_slice(&available[..taken.min(room)]);
      self.reader.consume(taken);
      length += taken;
      self.offset += taken as u64;

      if ended.is_some() {
        break;
      }
    }

    self.end = self.offset;

    let is_cut: bool = length > self.line.len();
    let mut text: String = String::from_utf8_lossy(&self.line).into_owned();

    if is_cut {
      text.push_str(&format!(" [line cut at {} of its {length} bytes]", Self::LONGEST_LINE));
    } else {
      text.truncate(text.trim_end_matches(['\n', '\r']).len());
    }

    Ok(Some((start, text)))
  }
}

impl<R: BufRead> Iterator for LogRecords<R> {
  type Item = LogRecord;

  /// The next record; a file that fails to read ends the records there.
  fn next(&mut self) -> Option<LogRecord> {
    loop {
      let Ok(Some((start, line))) = self.read_line() else {
        return self.pending.take();
      };

      match LogRecordHead::parse(&line) {
        Some(head) => {
          let record: LogRecord = LogRecord::new(&head, start, self.end, &line);

          if let Some(done) = self.pending.replace(record) {
            return Some(done);
          }
        }
        None => {
          if let Some(record) = &mut self.pending {
            record.push_line(&line, self.end);
          }
        }
      }
    }
  }
}
