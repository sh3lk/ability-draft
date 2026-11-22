use std::time::{SystemTime, UNIX_EPOCH};

/// A generator of random numbers, which whoever draws them holds.
pub struct Rng {
    state: u32,
}

/// Seeded from the clock.
impl Default for Rng {
    fn default() -> Self {
        let milliseconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis());
        Rng::seeded(milliseconds as u32)
    }
}

impl Rng {
    /// The same seed draws the same numbers.
    pub fn seeded(seed: u32) -> Rng {
        Rng {
            state: seed ^ 0x9e37_79b9,
        }
    }

    /// A number from 0 up to, and not including, 1.
    pub fn fraction(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let mut t = self.state;
        t = (t ^ t >> 15).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ t >> 7).wrapping_mul(t | 61));
        f64::from(t ^ t >> 14) / 4_294_967_296.0
    }

    /// A random index into a list of count items; 0 for an empty one.
    pub fn index(&mut self, count: usize) -> usize {
        (self.fraction() * count as f64) as usize
    }

    /// The items in a random order.
    pub fn shuffled<T>(&mut self, items: impl IntoIterator<Item = T>) -> Vec<T> {
        let mut copy: Vec<T> = items.into_iter().collect();
        for i in (1..copy.len()).rev() {
            copy.swap(i, self.index(i + 1));
        }
        copy
    }
}
