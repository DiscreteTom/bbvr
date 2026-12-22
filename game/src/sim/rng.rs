//! A tiny deterministic PRNG.
//!
//! The simulation owns its randomness so a run is reproducible from a seed,
//! which is what makes the headless tests meaningful.

/// xorshift64* — small, fast, and good enough for layer generation.
#[derive(Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_mul(2_685_821_657_736_338_717) | 1,
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// The generator's own state, which is what a save writes down: the
    /// sequence a run has already drawn from goes on from here rather than
    /// starting over at the seed.
    pub fn state(&self) -> u64 {
        self.state
    }

    /// A generator that goes on from `state`. Nothing is a state a generator
    /// cannot leave — xorshift stays at zero once it is there — so it starts a
    /// fresh sequence rather than being handed one that cannot draw.
    pub fn from_state(state: u64) -> Self {
        if state == 0 {
            Self::new(0)
        } else {
            Self { state }
        }
    }

    /// Uniform in `0.0..1.0`.
    pub fn unit(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    /// Uniform integer in `lo..=hi`. Returns `lo` when the range is empty.
    pub fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if hi <= lo {
            return lo;
        }
        let span = (hi - lo + 1) as u32;
        lo + (self.next_u64() % span as u64) as i32
    }

    pub fn bool_with(&mut self, chance: f32) -> bool {
        self.unit() < chance
    }
}

#[cfg(test)]
mod tests {
    use super::Rng;

    #[test]
    fn same_seed_gives_the_same_sequence() {
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        for _ in 0..32 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn unit_stays_in_range_and_varies() {
        let mut rng = Rng::new(3);
        let mut lo = f32::MAX;
        let mut hi = f32::MIN;
        for _ in 0..1000 {
            let v = rng.unit();
            assert!((0.0..1.0).contains(&v));
            lo = lo.min(v);
            hi = hi.max(v);
        }
        assert!(hi - lo > 0.5, "sequence looks degenerate: {lo}..{hi}");
    }

    #[test]
    fn range_is_inclusive() {
        let mut rng = Rng::new(11);
        let mut saw_lo = false;
        let mut saw_hi = false;
        for _ in 0..500 {
            let v = rng.range(1, 3);
            assert!((1..=3).contains(&v));
            saw_lo |= v == 1;
            saw_hi |= v == 3;
        }
        assert!(saw_lo && saw_hi);
    }
}
