use std::collections::{HashMap, HashSet};

use crate::board::{Board, Digit, GameState, Move, Outcome};
use crate::players::{MinMax, Player};
use crate::symmetry::Symmetries;

const MAGIC: &[u8; 8] = b"MTXBOOK1";
const ENTRY: usize = 10;

/// A complete winning strategy for Positive, as a lookup table.
///
/// Every position Positive can be faced with while following the strategy is
/// stored once, keyed by its canonical form under the 36 determinant-preserving
/// [`Symmetries`], together with the move to play. Building it needs a solver;
/// using it does not, so play costs one canonicalisation and one hash lookup
/// rather than a search.
///
/// The strategy covers Positive from an empty board. Negative is free to play
/// anything at every turn and the table still has an answer, because it was
/// built by branching on all of Negative's moves. Off that line — playing as
/// Negative, or from a position Positive should already have lost — there is
/// nothing to look up and [`Book::get_move`] falls back to the first legal move.
pub struct Book {
    moves: HashMap<u64, (u8, Digit)>,
    syms: Symmetries,
}

impl Book {
    /// The shipped strategy, with no solving at all. Regenerate the file it
    /// reads with `cargo run --release --example gen_book`.
    pub fn embedded() -> Self {
        Self::from_bytes(include_bytes!("../../assets/book.bin"))
            .expect("the shipped table is written by gen_book and should always load")
    }

    /// Solves the game and records the strategy, which is what
    /// [`Book::embedded`] avoids.
    pub fn generate() -> Self {
        let syms = Symmetries::new();
        let solver = MinMax::new();
        let mut moves = HashMap::new();
        let mut seen = HashSet::new();

        walk(&mut [0; 9], &solver, &syms, &mut moves, &mut seen);

        Self { moves, syms }
    }

    pub fn len(&self) -> usize {
        self.moves.len()
    }

    pub fn is_empty(&self) -> bool {
        self.moves.is_empty()
    }

    /// The canonical key of every position in the table.
    pub fn keys(&self) -> impl Iterator<Item = u64> + '_ {
        self.moves.keys().copied()
    }

    /// The move to play, or `None` when the position is not in the table.
    pub fn lookup(&self, board: &Board) -> Option<Move> {
        let (key, perm) = self.syms.canonical(board);
        let &(cell, digit) = self.moves.get(&key)?;
        Some((perm[cell as usize], digit))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(MAGIC.len() + 4 + self.moves.len() * ENTRY);
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&(self.moves.len() as u32).to_le_bytes());

        // Sorted so the same strategy always serialises to the same bytes.
        let mut entries: Vec<_> = self.moves.iter().collect();
        entries.sort_by_key(|(key, _)| **key);

        for (key, (cell, digit)) in entries {
            out.extend_from_slice(&key.to_le_bytes());
            out.push(*cell);
            out.push(*digit as u8);
        }

        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let rest = bytes.strip_prefix(MAGIC.as_slice())?;
        let (count, rest) = rest.split_first_chunk::<4>()?;
        let count = u32::from_le_bytes(*count) as usize;

        if rest.len() != count * ENTRY {
            return None;
        }

        let mut moves = HashMap::with_capacity(count);
        for entry in rest.chunks_exact(ENTRY) {
            let key = u64::from_le_bytes(entry[..8].try_into().ok()?);
            moves.insert(key, (entry[8], entry[9] as Digit));
        }

        Some(Self {
            moves,
            syms: Symmetries::new(),
        })
    }
}

/// Positive commits to one winning move per position; Negative tries everything.
/// That covers exactly the positions Positive can be shown while following it.
fn walk(
    board: &mut Board,
    solver: &MinMax,
    syms: &Symmetries,
    moves: &mut HashMap<u64, (u8, Digit)>,
    seen: &mut HashSet<u64>,
) {
    let filled = board.iter().filter(|&&x| x != 0).count();
    if filled == 9 {
        return;
    }

    let (key, perm) = syms.canonical(board);

    if filled % 2 == 0 {
        if moves.contains_key(&key) {
            return;
        }

        let state = GameState::new(*board);
        let (pos, num) = state
            .get_possible_moves()
            .into_iter()
            .find(|&(pos, num)| {
                let mut probe = *board;
                probe[pos] = num;
                solver.solve(&mut probe) == Outcome::PositiveWins
            })
            .expect("Positive is following a won line, so a winning move exists");

        // The last move is forced, so it is not worth a table entry. Everything
        // else is stored in canonical form: `perm[cell] == pos`.
        if filled < 8 {
            let cell = perm
                .iter()
                .position(|&p| p == pos)
                .expect("perm covers every cell");
            moves.insert(key, (cell as u8, num));
        }

        board[pos] = num;
        walk(board, solver, syms, moves, seen);
        board[pos] = 0;
    } else {
        if !seen.insert(key) {
            return;
        }

        for (pos, num) in GameState::new(*board).get_possible_moves() {
            board[pos] = num;
            walk(board, solver, syms, moves, seen);
            board[pos] = 0;
        }
    }
}

impl Player for Book {
    fn get_move(&self, state: &GameState) -> Option<Move> {
        // The final move is forced and deliberately left out of the table, so
        // falling through to the first legal move is exact there. Anywhere else
        // a miss means the position is off the strategy, and the move is
        // arbitrary.
        self.lookup(&state.board)
            .or_else(|| state.get_possible_moves().first().copied())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Outcome;
    use crate::players::{BruteForce, Random, play_out};

    /// The tests run against the table that actually ships, not a fresh solve.
    fn book() -> Book {
        Book::embedded()
    }

    #[test]
    fn test_the_strategy_is_small() {
        let book = book();
        assert_eq!(book.len(), 9593);
    }

    /// Guards against `assets/book.bin` going stale. `to_bytes` sorts, so a
    /// matching serialisation means a matching strategy.
    #[test]
    fn test_shipped_table_matches_a_fresh_solve() {
        assert_eq!(Book::embedded().to_bytes(), Book::generate().to_bytes());
    }

    #[test]
    fn test_bytes_round_trip() {
        let book = book();
        let bytes = book.to_bytes();
        let loaded = Book::from_bytes(&bytes).expect("its own output should load");

        assert_eq!(loaded.len(), book.len());
        assert_eq!(loaded.to_bytes(), bytes);
    }

    #[test]
    fn test_rejects_rubbish() {
        assert!(Book::from_bytes(b"").is_none());
        assert!(Book::from_bytes(b"NOTABOOK").is_none());

        let mut truncated = book().to_bytes();
        truncated.pop();
        assert!(Book::from_bytes(&truncated).is_none());
    }

    /// The opening the book plays is the one the analysis picked out.
    #[test]
    fn test_opens_with_a_winning_digit() {
        let (_, num) = book().get_move(&GameState::new([0; 9])).unwrap();
        assert!(crate::players::WINNING_OPENINGS.contains(&num));
    }

    /// A move looked up through one symmetry must be the same move looked up
    /// through any other, once mapped back.
    #[test]
    fn test_lookup_survives_a_symmetry() {
        let book = book();
        let syms = Symmetries::new();

        // Take a position off the book's own line rather than guessing one:
        // its opening, then a reply from Negative.
        let mut board: Board = [0; 9];
        let (pos, num) = book.lookup(&board).expect("the opening is in the book");
        board[pos] = num;
        let (pos, num) = GameState::new(board).get_possible_moves()[3];
        board[pos] = num;

        let (pos, num) = book.lookup(&board).expect("on the winning line");
        let mut expected = board;
        expected[pos] = num;
        let key = syms.canonical(&expected).0;

        for perm in syms.iter() {
            let moved = syms.apply(&board, perm);
            let (pos, num) = book.lookup(&moved).expect("still on the winning line");
            let mut after = moved;
            after[pos] = num;
            assert_eq!(syms.canonical(&after).0, key, "differs under {perm:?}");
        }
    }

    #[test]
    fn test_beats_perfect_defence() {
        let book = book();
        let state = play_out(GameState::new([0; 9]), &book, &MinMax::new());
        assert_eq!(
            Outcome::from_determinant(state.get_determinant().unwrap()),
            Outcome::PositiveWins
        );
    }

    #[test]
    fn test_beats_the_other_engines() {
        let book = book();

        for opponent in [
            &BruteForce::new() as &dyn Player,
            &Random {} as &dyn Player,
        ] {
            for _ in 0..50 {
                let state = play_out(GameState::new([0; 9]), &book, opponent);
                assert_eq!(
                    Outcome::from_determinant(state.get_determinant().unwrap()),
                    Outcome::PositiveWins
                );
            }
        }
    }

    /// The real claim: against *every* line Negative can choose, not a sample.
    #[test]
    fn test_never_loses_to_any_defence() {
        let book = book();

        fn descend(board: &mut Board, book: &Book) {
            let filled = board.iter().filter(|&&x| x != 0).count();

            if filled == 9 {
                let det = crate::board::calculate_determinant(board);
                assert!(det > 0, "{board:?} finished at {det}");
                return;
            }

            if filled % 2 == 0 {
                let (pos, num) = book
                    .get_move(&GameState::new(*board))
                    .expect("the board is not full");
                board[pos] = num;
                descend(board, book);
                board[pos] = 0;
            } else {
                for (pos, num) in GameState::new(*board).get_possible_moves() {
                    board[pos] = num;
                    descend(board, book);
                    board[pos] = 0;
                }
            }
        }

        descend(&mut [0; 9], &book);
    }
}
