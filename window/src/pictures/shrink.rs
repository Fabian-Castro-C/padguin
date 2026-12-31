//! Makes a picture smaller by averaging, which keeps thin lines smooth.

const CHANNELS: usize = 4;

/// The largest size with the same shape that fits, but not larger than before.
pub fn fit(from: (u32, u32), room: (u32, u32)) -> (u32, u32) {
    let scale = |side: u32, room: u32| f64::from(room) / f64::from(side);
    let scale = scale(from.0, room.0).min(scale(from.1, room.1)).min(1.0);
    let side = |v: u32| ((f64::from(v) * scale).round() as u32).max(1);
    (side(from.0), side(from.1))
}

/// Takes rows of straight RGBA and makes a smaller picture of premultiplied RGBA.
pub struct Shrinker {
    from: (usize, usize),
    to: (usize, usize),
    /// The row that came last, already as narrow as it has to be.
    line: Vec<f32>,
    /// The row that is not complete yet.
    sums: Vec<f32>,
    rows: usize,
    pixels: Vec<u8>,
}

impl Shrinker {
    /// The new size must not be larger.
    pub fn new(from: (u32, u32), to: (u32, u32)) -> Self {
        let to = (to.0 as usize, to.1 as usize);
        Self {
            from: (from.0 as usize, from.1 as usize),
            to,
            line: vec![0.0; to.0 * CHANNELS],
            sums: vec![0.0; to.0 * CHANNELS],
            rows: 0,
            pixels: Vec::with_capacity(to.0 * to.1 * CHANNELS),
        }
    }

    pub fn size(&self) -> (u32, u32) {
        (self.to.0 as u32, self.to.1 as u32)
    }

    pub fn push(&mut self, row: &[u8]) {
        self.narrow(row);
        let (first, share, rest) = spread(self.rows, self.from.1, self.to.1);
        self.rows += 1;
        add(&mut self.sums, &self.line, share);
        let is_complete = rest > 0.0 || self.rows == self.from.1 || {
            let (next, _, _) = spread(self.rows, self.from.1, self.to.1);
            next > first
        };
        if is_complete {
            // The sums are positive and at most 255, give or take a rounding error.
            let bytes = self.sums.iter().map(|v| (v + 0.5) as u8);
            self.pixels.extend(bytes);
            self.sums.fill(0.0);
            add(&mut self.sums, &self.line, rest);
        }
    }

    /// The pixels, once every row is in.
    pub fn finish(mut self) -> Vec<u8> {
        self.pixels.resize(self.to.0 * self.to.1 * CHANNELS, 0);
        self.pixels
    }

    fn narrow(&mut self, row: &[u8]) {
        self.line.fill(0.0);
        for (x, pixel) in row.as_chunks::<CHANNELS>().0.iter().enumerate() {
            if pixel[3] == 0 {
                continue;
            }
            let alpha = f32::from(pixel[3]);
            let color = |i: usize| f32::from(pixel[i]) * alpha / 255.0;
            let pixel = [color(0), color(1), color(2), alpha];
            let (first, share, rest) = spread(x, self.from.0, self.to.0);
            add(&mut self.line[first * CHANNELS..], &pixel, share);
            if rest > 0.0 {
                add(&mut self.line[(first + 1) * CHANNELS..], &pixel, rest);
            }
        }
    }
}

/// Where a row or a column ends up: the first new one it touches, how much of that one
/// it covers, and how much of the next.
fn spread(index: usize, from: usize, to: usize) -> (usize, f32, f32) {
    // In units of 1 / from, so that the sums are exact.
    let (start, end) = (index * to, (index + 1) * to);
    let first = start / from;
    let border = (first + 1) * from;
    let part = |v: usize| v as f32 / from as f32;
    (
        first,
        part(end.min(border) - start),
        part(end.saturating_sub(border)),
    )
}

fn add(sums: &mut [f32], values: &[f32], share: f32) {
    for (sum, value) in sums.iter_mut().zip(values) {
        *sum += value * share;
    }
}

#[cfg(test)]
#[path = "../../tests/pictures/shrink.rs"]
mod tests;
