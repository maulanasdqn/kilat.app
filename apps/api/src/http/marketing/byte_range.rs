const UNIT: &str = "bytes=";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteRange {
    Full,
    Part(usize, usize),
    Wrong,
}

impl ByteRange {
    pub fn parse(header: Option<&str>, length: usize) -> Self {
        let Some(range) = header.and_then(|text| text.strip_prefix(UNIT)) else {
            return Self::Full;
        };
        if range.contains(',') {
            return Self::Full;
        }
        let Some((start, end)) = range.split_once('-') else {
            return Self::Full;
        };
        let last = length.saturating_sub(1);
        let (start, end) = match (start.parse::<usize>(), end.parse::<usize>()) {
            (Ok(start), Ok(end)) => (start, end.min(last)),
            (Ok(start), Err(_)) if end.is_empty() => (start, last),
            (Err(_), Ok(count)) if start.is_empty() && count > 0 => {
                (length.saturating_sub(count), last)
            }
            _ => return Self::Full,
        };
        if start >= length || start > end {
            return Self::Wrong;
        }
        Self::Part(start, end)
    }
}

#[cfg(test)]
#[path = "byte_range_tests.rs"]
mod tests;
