use std::io::{self, BufRead};

use crate::read::log_line_read::LogLineRead;
use crate::read::log_record::LogRecord;
use crate::read::log_record_head::LogRecordHead;

/// The records of a log file read from a place in it, in order, each its first line and every further line: a reader of
/// a log keeps or drops a record whole. It holds one record at a time, a line held to [`Self::LONGEST_LINE`], so a log
/// of any size is read in bounded memory. Lines before the first record's first line, as where a read starts within a
/// record, are skipped. A last line not yet ended is shown, marked so, as the last of its record, and that record left
/// for a later read, which shows it again with whatever was written since: a game that died mid-write still shows what
/// it wrote.
pub struct LogRecords<R: BufRead> {
  reader: R,
  /// Where the next byte read lies in the file.
  offset: u64,
  /// Where a later read starts: the line after the last whole line read, or the start of a record whose last line is
  /// not ended.
  end: u64,
  /// The record read last, until a line shows it ended.
  pending: Option<LogRecord>,
  line: Vec<u8>,
}

impl<R: BufRead> LogRecords<R> {
  /// How much of a line is kept: a record's first line and its further lines are rarely past a few hundred bytes, and
  /// a line past this is a dump nobody reads whole.
  pub const LONGEST_LINE: usize = 16 * 1024;

  /// What a line the file ends within is shown with.
  pub const NOT_ENDED: &'static str = " [line not ended yet]";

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

  /// Where a later read starts: past every record answered once the records are read out, so it answers only records
  /// logged after, but before a record whose last line was not ended, so it answers that one again whole.
  pub fn get_end(&self) -> u64 {
    self.end
  }

  /// The next line, its line ending left off and its text past [`Self::LONGEST_LINE`] cut; one the file ends within
  /// marked [`Self::NOT_ENDED`]; none at the end of the file.
  ///
  /// # Errors
  ///
  /// Returns why the file could not be read.
  fn read_line(&mut self) -> io::Result<Option<LogLineRead>> {
    let start: u64 = self.offset;
    let mut length: usize = 0;
    let mut is_ended: bool = false;

    self.line.clear();

    while !is_ended {
      let available: &[u8] = self.reader.fill_buf()?;

      if available.is_empty() {
        break;
      }

      let ended: Option<usize> = available.iter().position(|byte| *byte == b'\n');
      let taken: usize = ended.map_or(available.len(), |index| index + 1);
      let room: usize = Self::LONGEST_LINE.saturating_sub(self.line.len());

      self.line.extend_from_slice(&available[..taken.min(room)]);
      self.reader.consume(taken);
      length += taken;
      self.offset += taken as u64;
      is_ended = ended.is_some();
    }

    if length == 0 {
      return Ok(None);
    }

    let mut text: String = String::from_utf8_lossy(&self.line).into_owned();

    text.truncate(text.trim_end_matches(['\n', '\r']).len());

    if length > self.line.len() {
      text.push_str(&format!(" [line cut at {} of its {length} bytes]", Self::LONGEST_LINE));
    }

    if is_ended {
      self.end = self.offset;
    } else {
      text.push_str(Self::NOT_ENDED);
    }

    Ok(Some(LogLineRead { start, text, is_ended }))
  }
}

impl<R: BufRead> Iterator for LogRecords<R> {
  type Item = LogRecord;

  /// The next record; a file that fails to read ends the records there.
  fn next(&mut self) -> Option<LogRecord> {
    loop {
      let Ok(Some(line)) = self.read_line() else {
        return self.pending.take();
      };

      match LogRecordHead::parse(&line.text) {
        Some(head) => {
          let record: LogRecord = LogRecord::new(&head, line.start, self.offset, &line.text);

          if let Some(done) = self.pending.replace(record) {
            return Some(done);
          }
        }
        None => {
          if let Some(record) = &mut self.pending {
            record.push_line(&line.text, self.offset);

            if !line.is_ended {
              self.end = record.get_start();
            }
          }
        }
      }
    }
  }
}
