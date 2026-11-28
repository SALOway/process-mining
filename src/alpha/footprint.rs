//! Footprint: log-based ordering relations derived from directly-follows (>).
//!
//! - a → b (causal):   a > b and not b > a
//! - a ‖ b (parallel): a > b and b > a
//! - a # b (choice):   neither a > b nor b > a

use crate::projection::{ActivityId, Variant};

pub struct Footprint {
    n: usize,
    directly_follows: Vec<bool>, // n × n matrix, row = from, column = to
}

impl Footprint {
    pub fn new(activity_count: usize, variants: &[Variant]) -> Self {
        let n = activity_count;
        let mut directly_follows = vec![false; n * n];
        for variant in variants {
            for pair in variant.activities.windows(2) {
                directly_follows[pair[0].0 as usize * n + pair[1].0 as usize] = true;
            }
        }
        Self {
            n,
            directly_follows,
        }
    }

    fn df(&self, a: ActivityId, b: ActivityId) -> bool {
        self.directly_follows[a.0 as usize * self.n + b.0 as usize]
    }

    pub fn causal(&self, a: ActivityId, b: ActivityId) -> bool {
        self.df(a, b) && !self.df(b, a)
    }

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
