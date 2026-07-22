//! The transformations that leave a determinant alone.
//!
//! Permuting rows multiplies the determinant by the sign of the permutation,
//! and so does permuting columns; transposing leaves it untouched. So a row
//! permutation paired with a column permutation of the *same* sign preserves
//! the determinant exactly, and there are 36 such maps counting transposition.
//!
//! That makes the game 36 times smaller than it looks, which is what lets a
//! complete winning strategy fit in a table.

use crate::board::Board;

const PERMS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

fn is_even(p: &[usize; 3]) -> bool {
    let mut inversions = 0;
    for i in 0..3 {
        for j in i + 1..3 {
            if p[i] > p[j] {
                inversions += 1;
            }
        }
    }
    inversions % 2 == 0
}

/// The 36 cell permutations that preserve the determinant.
///
/// Each is stored as `perm`, where the transformed board holds `board[perm[i]]`
/// at cell `i`. Written that way, a move at cell `i` of the transformed board is
/// a move at cell `perm[i]` of the original, so mapping a move back out of
/// canonical form is a single index rather than an inverse.
pub struct Symmetries {
    perms: Vec<[usize; 9]>,
}

impl Symmetries {
    pub fn new() -> Self {
        let mut perms = Vec::with_capacity(36);

        for rp in PERMS {
            for cp in PERMS {
                if is_even(&rp) != is_even(&cp) {
                    continue;
                }
                for transpose in [false, true] {
                    let mut perm = [0usize; 9];
                    for (r, &row) in rp.iter().enumerate() {
                        for (c, &col) in cp.iter().enumerate() {
                            let to = if transpose { c * 3 + r } else { r * 3 + c };
                            perm[to] = row * 3 + col;
                        }
                    }
                    perms.push(perm);
                }
            }
        }

        Self { perms }
    }

    pub fn len(&self) -> usize {
        self.perms.len()
    }

    pub fn is_empty(&self) -> bool {
        self.perms.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &[usize; 9]> {
        self.perms.iter()
    }

    pub fn apply(&self, board: &Board, perm: &[usize; 9]) -> Board {
        let mut out = [0; 9];
        for (cell, &from) in perm.iter().enumerate() {
            out[cell] = board[from];
        }
        out
    }

    /// The smallest key any symmetry can turn `board` into, and the permutation
    /// that gets there. Boards equivalent under symmetry share a key.
    pub fn canonical(&self, board: &Board) -> (u64, [usize; 9]) {
        let mut best_key = u64::MAX;
        let mut best_perm = self.perms[0];

        for perm in &self.perms {
            let mut key = 0u64;
            for &cell in perm.iter() {
                key = (key << 4) | board[cell] as u64;
            }
            if key < best_key {
                best_key = key;
                best_perm = *perm;
            }
        }

        (best_key, best_perm)
    }
}

impl Default for Symmetries {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{board_key, calculate_determinant};
    use std::collections::HashSet;

    #[test]
    fn test_there_are_thirty_six_distinct_symmetries() {
        let syms = Symmetries::new();
        assert_eq!(syms.len(), 36);
        assert_eq!(syms.iter().collect::<HashSet<_>>().len(), 36);
    }

    #[test]
    fn test_every_symmetry_preserves_the_determinant() {
        let syms = Symmetries::new();

        for board in [
            [2, 7, 4, 9, 5, 1, 6, 3, 8],
            [1, 2, 3, 4, 5, 6, 7, 8, 9],
            [9, 1, 8, 2, 7, 3, 6, 4, 5],
        ] {
            let det = calculate_determinant(&board);
            for perm in syms.iter() {
                assert_eq!(calculate_determinant(&syms.apply(&board, perm)), det);
            }
        }
    }

    /// The permutation handed back really is the one that produced the key.
    #[test]
    fn test_canonical_perm_reproduces_the_key() {
        let syms = Symmetries::new();
        let board = [2, 0, 9, 6, 5, 0, 0, 0, 7];
        let (key, perm) = syms.canonical(&board);
        assert_eq!(board_key(&syms.apply(&board, &perm)), key);
    }

    #[test]
    fn test_equivalent_boards_share_a_key() {
        let syms = Symmetries::new();
        let board = [1, 0, 4, 0, 6, 2, 0, 0, 7];
        let (key, _) = syms.canonical(&board);

        for perm in syms.iter() {
            let moved = syms.apply(&board, perm);
            assert_eq!(syms.canonical(&moved).0, key);
        }
    }

    /// A single digit is worth the same wherever it sits, which is why the
    /// opening cell does not matter.
    #[test]
    fn test_one_digit_is_the_same_everywhere() {
        let syms = Symmetries::new();
        let keys: HashSet<u64> = (0..9)
            .map(|pos| {
                let mut board = [0; 9];
                board[pos] = 7;
                syms.canonical(&board).0
            })
            .collect();
        assert_eq!(keys.len(), 1);
    }
}
