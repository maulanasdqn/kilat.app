const SMALL_VALUE: i64 = 20;

pub struct ChartBox {
    pub width: f64,
    pub height: f64,
    pub padding: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChartScale {
    lowest: i64,
    step: i64,
}

impl ChartScale {
    pub fn build(values: &[i64]) -> Self {
        let lowest = values.iter().copied().min().unwrap_or(0);
        let highest = values.iter().copied().max().unwrap_or(0);
        let lowest = match lowest {
            _ if highest <= SMALL_VALUE => 0,
            lowest if lowest == highest => lowest - 1,
            lowest => lowest,
        };
        let span = highest - lowest;
        Self {
            lowest,
            step: (span / 2 + span % 2).max(1),
        }
    }

    pub fn list_lines(self) -> [i64; 3] {
        [
            self.lowest + self.step * 2,
            self.lowest + self.step,
            self.lowest,
        ]
    }

    fn find_share(self, value: i64) -> f64 {
        (value - self.lowest) as f64 / (self.step * 2) as f64
    }
}

pub fn build_line_values(values: &[i64]) -> Vec<i64> {
    match values {
        [single] => vec![*single, *single],
        _ => values.to_vec(),
    }
}

pub fn list_chart_points(values: &[i64], chart: &ChartBox) -> Vec<(f64, f64)> {
    let inner_width = chart.width - chart.padding * 2.0;
    let inner_height = chart.height - chart.padding * 2.0;
    let scale = ChartScale::build(values);
    let step = inner_width / (values.len().max(2) - 1) as f64;
    let place = |(position, value): (usize, &i64)| {
        let x = chart.padding + step * position as f64;
        let y = chart.padding + inner_height * (1.0 - scale.find_share(*value));
        (x, y)
    };
    values.iter().enumerate().map(place).collect()
}

#[cfg(test)]
#[path = "line_chart_tests.rs"]
mod tests;
