//! Numbering text labels with a hash lookup, so that grouping rows by a
//! label costs one lookup per row rather than a scan of every level.

use std::collections::HashMap;

/// Labels numbered in order of first appearance.
#[derive(Debug, Clone, Default)]
pub(crate) struct LevelIndex {
    names: Vec<String>,
    index: HashMap<String, usize>,
}

impl LevelIndex {
    /// An empty index.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// The number of `label`, giving it the next number when it is new.
    pub(crate) fn number(&mut self, label: &str) -> usize {
        if let Some(&k) = self.index.get(label) {
            return k;
        }
        self.names.push(label.to_owned());
        self.index.insert(label.to_owned(), self.names.len() - 1);
        self.names.len() - 1
    }

    /// The number of `label` and whether it was new (just numbered).
    pub(crate) fn numbered(&mut self, label: &str) -> (usize, bool) {
        let before = self.names.len();
        let k = self.number(label);
        (k, self.names.len() > before)
    }

    /// The number of `label`, if it has one.
    pub(crate) fn get(&self, label: &str) -> Option<usize> {
        self.index.get(label).copied()
    }

    /// The labels by number.
    pub(crate) fn into_names(self) -> Vec<String> {
        self.names
    }
}

/// The position of each name in `names` (the first, when one repeats).
pub(crate) fn positions(names: &[String]) -> HashMap<&str, usize> {
    let mut map = HashMap::with_capacity(names.len());
    for (k, n) in names.iter().enumerate() {
        map.entry(n.as_str()).or_insert(k);
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_follow_first_appearance() {
        let mut ix = LevelIndex::new();
        let got: Vec<usize> = ["b", "a", "b", "c", "a"].iter().map(|l| ix.number(l)).collect();
        assert_eq!(got, [0, 1, 0, 2, 1]);
        assert_eq!((ix.numbered("a"), ix.numbered("d")), ((1, false), (3, true)));
        assert_eq!((ix.get("c"), ix.get("e")), (Some(2), None));
        assert_eq!(ix.into_names(), ["b", "a", "c", "d"]);
        let names = ["x".to_owned(), "y".to_owned(), "x".to_owned()];
        let p = positions(&names);
        assert_eq!((p["x"], p["y"]), (0, 1));
    }
}
