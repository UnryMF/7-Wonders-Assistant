//! Seat-order and wonder randomizer.
//!
//! Uses a small SplitMix64 generator instead of the `rand` crate so the core
//! has no platform-specific entropy dependency (the UI seeds it).

use crate::model::{Side, SideMode};

/// SplitMix64 pseudo-random generator: tiny, fast, good enough for shuffling.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform integer in `0..n` (n > 0).
    pub fn below(&mut self, n: usize) -> usize {
        assert!(n > 0, "Rng::below(0)");
        ((self.next_u64() as u128 * n as u128) >> 64) as usize
    }

    pub fn coin(&mut self) -> bool {
        self.next_u64() & 1 == 1
    }

    /// Fisher–Yates shuffle.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below(i + 1);
            items.swap(i, j);
        }
    }
}

/// Not enough wonder boards in the pool for the requested players.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotEnoughWonders {
    pub needed: usize,
    pub available: usize,
}

/// A player's draw: wonder id and side.
pub type Draw = (String, Side);

fn draw_side(mode: SideMode, shared: Side, rng: &mut Rng) -> Side {
    match mode {
        SideMode::OnlyA => Side::A,
        SideMode::OnlyB => Side::B,
        SideMode::Random => {
            if rng.coin() {
                Side::A
            } else {
                Side::B
            }
        }
        SideMode::RandomSame => shared,
    }
}

fn random_side(rng: &mut Rng) -> Side {
    if rng.coin() {
        Side::A
    } else {
        Side::B
    }
}

/// Deal a distinct wonder to each of `players` seats from `pool`.
pub fn assign(players: usize, pool: &[&str], mode: SideMode, rng: &mut Rng) -> Result<Vec<Draw>, NotEnoughWonders> {
    if pool.len() < players {
        return Err(NotEnoughWonders { needed: players, available: pool.len() });
    }
    let mut ids: Vec<&str> = pool.to_vec();
    rng.shuffle(&mut ids);
    let shared = random_side(rng);
    Ok(ids
        .into_iter()
        .take(players)
        .map(|id| (id.to_string(), draw_side(mode, shared, rng)))
        .collect())
}

/// Draw again for the `selected` seats only. Other seats keep their wonders,
/// which are therefore not in the pool. Re-drawn seats get a different wonder
/// than before whenever the pool is large enough.
pub fn reroll(current: &mut [Draw], selected: &[usize], pool: &[&str], mode: SideMode, rng: &mut Rng) -> Result<(), NotEnoughWonders> {
    let selected: Vec<usize> = {
        let mut s: Vec<usize> = selected.iter().copied().filter(|&i| i < current.len()).collect();
        s.sort_unstable();
        s.dedup();
        s
    };
    if selected.is_empty() {
        return Ok(());
    }
    let kept: Vec<&str> = current
        .iter()
        .enumerate()
        .filter(|(i, _)| !selected.contains(i))
        .map(|(_, d)| d.0.as_str())
        .collect();
    let free: Vec<&str> = pool.iter().copied().filter(|id| !kept.contains(id)).collect();
    if free.len() < selected.len() {
        return Err(NotEnoughWonders { needed: selected.len() + kept.len(), available: pool.len() });
    }
    let previous: Vec<String> = selected.iter().map(|&i| current[i].0.clone()).collect();
    let fresh: Vec<&str> = free.iter().copied().filter(|id| !previous.iter().any(|p| p == id)).collect();
    let mut candidates = if fresh.len() >= selected.len() { fresh } else { free };
    rng.shuffle(&mut candidates);

    // With "same side for everyone", re-drawn seats keep the table's side.
    let shared = current
        .iter()
        .enumerate()
        .find(|(i, _)| !selected.contains(i))
        .map(|(_, d)| d.1)
        .unwrap_or_else(|| random_side(rng));
    for (slot, id) in selected.iter().zip(candidates) {
        current[*slot] = (id.to_string(), draw_side(mode, shared, rng));
    }
    Ok(())
}

/// Random seating order.
pub fn shuffle_order<T: Clone>(items: &[T], rng: &mut Rng) -> Vec<T> {
    let mut v = items.to_vec();
    rng.shuffle(&mut v);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    const POOL: [&str; 7] = ["a", "b", "c", "d", "e", "f", "g"];

    #[test]
    fn assign_gives_distinct_wonders() {
        for seed in 0..200 {
            let mut rng = Rng::new(seed);
            let d = assign(7, &POOL, SideMode::Random, &mut rng).unwrap();
            let mut ids: Vec<_> = d.iter().map(|x| x.0.clone()).collect();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), 7);
        }
    }

    #[test]
    fn assign_fails_when_pool_too_small() {
        let mut rng = Rng::new(1);
        let err = assign(8, &POOL, SideMode::OnlyA, &mut rng).unwrap_err();
        assert_eq!(err, NotEnoughWonders { needed: 8, available: 7 });
    }

    #[test]
    fn side_modes() {
        let mut rng = Rng::new(5);
        assert!(assign(5, &POOL, SideMode::OnlyB, &mut rng).unwrap().iter().all(|d| d.1 == Side::B));
        for seed in 0..50 {
            let mut rng = Rng::new(seed);
            let d = assign(6, &POOL, SideMode::RandomSame, &mut rng).unwrap();
            assert!(d.iter().all(|x| x.1 == d[0].1));
        }
    }

    #[test]
    fn reroll_keeps_unselected_and_changes_selected() {
        for seed in 0..200 {
            let mut rng = Rng::new(seed);
            let mut d = assign(4, &POOL, SideMode::OnlyA, &mut rng).unwrap();
            let before = d.clone();
            reroll(&mut d, &[1, 3], &POOL, SideMode::OnlyA, &mut rng).unwrap();
            assert_eq!(d[0], before[0]);
            assert_eq!(d[2], before[2]);
            assert_ne!(d[1].0, before[1].0);
            assert_ne!(d[3].0, before[3].0);
            let mut ids: Vec<_> = d.iter().map(|x| x.0.clone()).collect();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), 4);
        }
    }

    #[test]
    fn reroll_with_full_pool_still_valid() {
        // 7 players, 7 wonders: a re-draw can only permute the selected ones.
        let mut rng = Rng::new(9);
        let mut d = assign(7, &POOL, SideMode::Random, &mut rng).unwrap();
        reroll(&mut d, &[0, 1], &POOL, SideMode::Random, &mut rng).unwrap();
        let mut ids: Vec<_> = d.iter().map(|x| x.0.clone()).collect();
        ids.sort();
        assert_eq!(ids, POOL.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    }

    #[test]
    fn reroll_same_side_matches_table() {
        let mut rng = Rng::new(3);
        let mut d = assign(5, &POOL, SideMode::RandomSame, &mut rng).unwrap();
        let side = d[0].1;
        reroll(&mut d, &[2, 4], &POOL, SideMode::RandomSame, &mut rng).unwrap();
        assert!(d.iter().all(|x| x.1 == side));
    }

    #[test]
    fn below_is_in_range_and_covers() {
        let mut rng = Rng::new(42);
        let mut seen = [false; 5];
        for _ in 0..1000 {
            let x = rng.below(5);
            seen[x] = true;
        }
        assert!(seen.iter().all(|s| *s));
    }
}
