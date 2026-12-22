//! The footprint of a log: the ordering relations between its activities.
//!
//! All relations are derived from directly-follows: a > b if in some trace b
//! comes right after a.
//!
//! - a → b (causality): a > b and not b > a;
//! - a ‖ b (parallel): a > b and b > a;
//! - a # b (choice): neither a > b nor b > a.

use crate::projection::{ActivityId, Variant};

/// The directly-follows relation of a log, from which the other relations are
/// derived.
pub struct Footprint {
    /// The number of activities.
    n: usize,
    /// An n × n matrix, row by row: entry (a, b) is `true` if a > b.
    directly_follows: Vec<bool>,
}

impl Footprint {
    /// Computes the footprint of the variants of a simple log with
    /// `activity_count` activities.
    pub fn new(activity_count: usize, variants: &[Variant]) -> Self {
        let n = activity_count;
        let mut directly_follows = vec![false; n * n];
        for variant in variants {
            for pair in variant.activities.windows(2) {
                directly_follows[pair[0].0 * n + pair[1].0] = true;
            }
        }
        Self {
            n,
            directly_follows,
        }
    }

    /// Returns whether a > b.
    fn df(&self, a: ActivityId, b: ActivityId) -> bool {
        self.directly_follows[a.0 * self.n + b.0]
    }

    /// Returns whether a → b.
    pub fn causal(&self, a: ActivityId, b: ActivityId) -> bool {
        self.df(a, b) && !self.df(b, a)
    }

    /// Returns whether a # b.
    pub fn choice(&self, a: ActivityId, b: ActivityId) -> bool {
        !self.df(a, b) && !self.df(b, a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::{ActivityKey, ProjectionParams, SimpleLog};
    use crate::test_util;

    fn footprint(traces: &[(&str, usize)]) -> (SimpleLog, Footprint) {
        let simple = SimpleLog::build(
            &test_util::log(traces),
            ProjectionParams::new(ActivityKey::new(["concept:name"])),
        )
        .unwrap();
        let fp = Footprint::new(simple.dictionary.len(), &simple.variants);
        (simple, fp)
    }

    /// Relation between two activities as the symbol of the footprint matrix.
    fn relation(simple: &SimpleLog, fp: &Footprint, x: char, y: char) -> &'static str {
        let id = |c: char| {
            simple
                .dictionary
                .ids()
                .find(|&i| simple.dictionary.label(i) == c.to_string())
                .unwrap()
        };
        let (x, y) = (id(x), id(y));
        match (fp.causal(x, y), fp.causal(y, x), fp.choice(x, y)) {
            (true, _, _) => "→",
            (_, true, _) => "←",
            (_, _, true) => "#",
            _ => "‖",
        }
    }

    #[test]
    fn l1_matches_table_6_1_of_the_book() {
        let (simple, fp) = footprint(&[("abcd", 3), ("acbd", 2), ("aed", 1)]);
        // Rows and columns a..e, exactly as printed in the book.
        let table = [
            "# → → # →",
            "← # ‖ → #",
            "← ‖ # → #",
            "# ← ← # ←",
            "← # # → #",
        ];
        for (x, row) in "abcde".chars().zip(table) {
            for (y, expected) in "abcde".chars().zip(row.split(' ')) {
                assert_eq!(relation(&simple, &fp, x, y), expected, "{x} vs {y}");
            }
        }
    }

    #[test]
    fn self_loop_breaks_self_choice() {
        let (simple, fp) = footprint(&[("abbc", 1)]);
        assert_eq!(relation(&simple, &fp, 'b', 'b'), "‖");
        assert_eq!(relation(&simple, &fp, 'a', 'a'), "#");
    }
}
