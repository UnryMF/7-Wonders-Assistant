//! Point calculations.

use crate::data::{Category, InputKind};

/// Points for a raw score-pad value.
pub fn points(cat: Category, raw: i32) -> i32 {
    match cat.input() {
        InputKind::Points => raw,
        InputKind::Coins => raw.max(0) / 3,
        InputKind::Debt => -raw.abs(),
    }
}

/// Science points for a set of symbols: each symbol type scores its count
/// squared, and every complete set of the three symbols scores 7.
pub fn science(tablets: u32, compasses: u32, gears: u32) -> u32 {
    let sets = tablets.min(compasses).min(gears);
    tablets * tablets + compasses * compasses + gears * gears + 7 * sets
}

/// Best science score when `wild` symbols (e.g. the Scientists' Guild,
/// Babylon) can each count as any symbol. Returns the points and the final
/// symbol counts (tablets, compasses, gears).
pub fn science_best(tablets: u32, compasses: u32, gears: u32, wild: u32) -> (u32, (u32, u32, u32)) {
    let mut best = (science(tablets, compasses, gears), (tablets, compasses, gears));
    for a in 0..=wild {
        for b in 0..=(wild - a) {
            let c = wild - a - b;
            let counts = (tablets + a, compasses + b, gears + c);
            let p = science(counts.0, counts.1, counts.2);
            if p > best.0 {
                best = (p, counts);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coins_and_debt() {
        assert_eq!(points(Category::Treasury, 8), 2);
        assert_eq!(points(Category::Treasury, 9), 3);
        assert_eq!(points(Category::Debt, 4), -4);
        assert_eq!(points(Category::Military, -3), -3);
    }

    #[test]
    fn science_examples_from_rulebook() {
        // 3 identical symbols = 9; one full set = 1+1+1+7 = 10
        assert_eq!(science(3, 0, 0), 9);
        assert_eq!(science(1, 1, 1), 10);
        // 2,2,1 = 4+4+1+7 = 16
        assert_eq!(science(2, 2, 1), 16);
    }

    #[test]
    fn wild_symbols_pick_best() {
        // 2,2,1 + 1 wild: complete the 2nd set -> 2,2,2 = 12+14 = 26
        assert_eq!(science_best(2, 2, 1, 1).0, 26);
        // 4,0,0 + 1 wild: 5,0,0 = 25 beats 4,1,0 = 17
        assert_eq!(science_best(4, 0, 0, 1), (25, (5, 0, 0)));
        assert_eq!(science_best(0, 0, 0, 0).0, 0);
    }
}
