//! Pool layouts: how many tokens a pool is set up with and their weights.

/// A pool layout. Weights are relative; each adapter scales them to its own
/// units.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Layout {
    /// Two tokens at equal weight.
    #[default]
    Even2,
    /// Two tokens, the first at 80% of the weight.
    Weighted80_20,
    /// Three tokens at equal weight.
    Even3,
}

impl Layout {
    pub const ALL: [Layout; 3] = [Layout::Even2, Layout::Weighted80_20, Layout::Even3];

    pub fn name(self) -> &'static str {
        match self {
            Layout::Even2 => "50/50",
            Layout::Weighted80_20 => "80/20",
            Layout::Even3 => "3x33",
        }
    }

    pub fn from_name(name: &str) -> Option<Layout> {
        Self::ALL.into_iter().find(|layout| layout.name() == name)
    }

    /// Relative weight of each token, in pool order. The smallest integers
    /// with the layout's ratio, so invariants can raise balances to them.
    pub fn weights(self) -> &'static [i128] {
        match self {
            Layout::Even2 => &[1, 1],
            Layout::Weighted80_20 => &[4, 1],
            Layout::Even3 => &[1, 1, 1],
        }
    }

    pub fn tokens(self) -> usize {
        self.weights().len()
    }
}

/// Whether every weight is the same.
pub fn equal_weights(weights: &[i128]) -> bool {
    weights.windows(2).all(|pair| pair[0] == pair[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for layout in Layout::ALL {
            assert_eq!(Layout::from_name(layout.name()), Some(layout));
        }
        assert_eq!(Layout::from_name("60/40"), None);
    }
}
