use chrono::{Datelike, NaiveDate};

const FILE_MARK: u32 = 0x0403_4b50;
const ROW_MARK: u32 = 0x0201_4b50;
const END_MARK: u32 = 0x0605_4b50;
const VERSION: u16 = 20;
const TEXT_NAMES: u16 = 0x0800;
const PLAIN_COPY: u16 = 0;
const FIRST_YEAR: i32 = 1980;
const FILE_LENGTH: u64 = 30;
const ROW_LENGTH: u64 = 46;
const END_LENGTH: u64 = 22;

struct ZipRow {
    name: String,
    day: u16,
    crc: u32,
    size: u32,
    place: u32,
}

#[derive(Default)]
pub struct ZipWriter {
    rows: Vec<ZipRow>,
    length: u32,
}

fn add_short(bytes: &mut Vec<u8>, values: &[u16]) {
    bytes.extend(values.iter().flat_map(|value| value.to_le_bytes()));
}

fn add_long(bytes: &mut Vec<u8>, values: &[u32]) {
    bytes.extend(values.iter().flat_map(|value| value.to_le_bytes()));
}

fn format_day(day: NaiveDate) -> u16 {
    let years = u16::try_from(day.year() - FIRST_YEAR).unwrap_or(0).min(127);
    (years << 9) | ((day.month() as u16) << 5) | day.day() as u16
}

fn validate_size(size: u64) -> anyhow::Result<u32> {
    u32::try_from(size).map_err(|_| anyhow::anyhow!("A zip file cannot be larger than 4 GB."))
}

pub fn count_zip_bytes<'a>(files: impl Iterator<Item = (&'a str, u64)>) -> anyhow::Result<u64> {
    let mut count = 0_usize;
    let mut total = END_LENGTH;
    for (name, size) in files {
        count += 1;
        total += FILE_LENGTH + ROW_LENGTH + 2 * name.len() as u64 + size;
    }
    anyhow::ensure!(
        count < usize::from(u16::MAX),
        "A zip file cannot have more than 65,534 files."
    );
    validate_size(total).map(u64::from)
}

impl ZipRow {
    fn add_facts(&self, bytes: &mut Vec<u8>) {
        add_short(bytes, &[VERSION, TEXT_NAMES, PLAIN_COPY, 0, self.day]);
        add_long(bytes, &[self.crc, self.size, self.size]);
        add_short(bytes, &[self.name.len() as u16, 0]);
    }
}

impl ZipWriter {
    pub fn write_file(
        &mut self,
        (name, day): (&str, NaiveDate),
        content: &[u8],
    ) -> anyhow::Result<Vec<u8>> {
        let row = ZipRow {
            name: name.to_string(),
            day: format_day(day),
            crc: crc32fast::hash(content),
            size: validate_size(content.len() as u64)?,
            place: self.length,
        };
        let mut bytes = Vec::with_capacity(content.len() + name.len() + FILE_LENGTH as usize);
        add_long(&mut bytes, &[FILE_MARK]);
        row.add_facts(&mut bytes);
        bytes.extend(name.as_bytes());
        bytes.extend(content);
        self.length = validate_size(u64::from(self.length) + bytes.len() as u64)?;
        self.rows.push(row);
        Ok(bytes)
    }

    pub fn write_end(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for row in &self.rows {
            add_long(&mut bytes, &[ROW_MARK]);
            add_short(&mut bytes, &[VERSION]);
            row.add_facts(&mut bytes);
            add_short(&mut bytes, &[0, 0, 0]);
            add_long(&mut bytes, &[0, row.place]);
            bytes.extend(row.name.as_bytes());
        }
        let (count, length) = (self.rows.len() as u16, bytes.len() as u32);
        add_long(&mut bytes, &[END_MARK]);
        add_short(&mut bytes, &[0, 0, count, count]);
        add_long(&mut bytes, &[length, self.length]);
        add_short(&mut bytes, &[0]);
        bytes
    }
}

#[cfg(test)]
#[path = "work_zip_tests.rs"]
mod tests;
