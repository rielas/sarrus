//! Where the strategy is simple and where it is not.
//!
//! `cargo run --release --example strategy`

use matrix::board::{Board, Digit, GameState, Move, Outcome, calculate_determinant};
use matrix::players::{Book, MinMax};
use matrix::symmetry::Symmetries;
use std::collections::{HashMap, HashSet};

fn winning_moves(board: &Board, solver: &MinMax) -> Vec<Move> {
    let state = GameState::new(*board);
    let want = if state.is_pos_player_turn() {
        Outcome::PositiveWins
    } else {
        Outcome::NegativeWins
    };

    state
        .get_possible_moves()
        .into_iter()
        .filter(|&(pos, num)| {
            let mut b = *board;
            b[pos] = num;
            solver.solve(&mut b) == want
        })
        .collect()
}

/// A key packs one digit per nibble, so the filled cells are the non-zero ones.
fn filled_from_key(mut key: u64) -> usize {
    let mut filled = 0;
    for _ in 0..9 {
        if key & 0xF != 0 {
            filled += 1;
        }
        key >>= 4;
    }
    filled
}

fn main() {
    let syms = Symmetries::new();
    let solver = MinMax::new();

    let probe: Board = [2, 7, 4, 9, 5, 1, 6, 3, 8];
    let det = calculate_determinant(&probe);
    assert!(
        syms.iter()
            .all(|p| calculate_determinant(&syms.apply(&probe, p)) == det)
    );
    println!("{} determinant-preserving symmetries\n", syms.len());

    // 5 is on the centre and Negative has replied. What now?
    println!("=== Positive's reply to each of Negative's 64 answers to 5 ===");
    let mut classes: HashMap<u64, (Move, Vec<Move>)> = HashMap::new();
    for pos in 0..9 {
        for num in 1..=9 {
            let mut board: Board = [0; 9];
            board[4] = 5;
            if board[pos] != 0 || num == 5 {
                continue;
            }
            board[pos] = num;
            classes
                .entry(syms.canonical(&board).0)
                .or_insert_with(|| ((pos, num), winning_moves(&board, &solver)));
        }
    }

    let mut rows: Vec<_> = classes.values().collect();
    rows.sort_by_key(|((pos, num), _)| (*num, *pos));
    for ((pos, num), wins) in &rows {
        let mut digits: Vec<Digit> = wins
            .iter()
            .map(|&(_, n)| n)
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        digits.sort();
        println!(
            "Negative plays {num} at cell {pos}: {:2} winning moves, digits {digits:?}",
            wins.len()
        );
    }
    println!("{} distinct positions up to symmetry\n", rows.len());

    // Does the answering digit depend on *where* Negative played, or only on
    // *what*? Intersect the winning digits over the cells.
    println!("=== Digits that win wherever Negative put that digit ===");
    for d in (1..=9).filter(|&d| d != 5) {
        let mut common: Option<HashSet<Digit>> = None;
        for (_, wins) in rows.iter().filter(|((_, n), _)| *n == d) {
            let here: HashSet<Digit> = wins.iter().map(|&(_, n)| n).collect();
            common = Some(match common {
                None => here,
                Some(acc) => acc.intersection(&here).copied().collect(),
            });
        }
        let mut common: Vec<Digit> = common.unwrap().into_iter().collect();
        common.sort();
        println!("Negative plays {d} anywhere -> Positive can always answer {common:?}");
    }

    // A digit alone is not a move. How much does the cell still matter?
    println!("\n=== Cells that win, once the digit is chosen ===");
    for ((pos, num), wins) in &rows {
        let answer = wins.iter().map(|&(_, n)| n).max().unwrap();
        let cells: Vec<usize> = wins
            .iter()
            .filter(|&&(_, n)| n == answer)
            .map(|&(p, _)| p)
            .collect();
        println!(
            "Negative {num} at {pos} -> play {answer} in {} of the 7 free cells {cells:?}",
            cells.len()
        );
    }

    // And the whole strategy, as shipped.
    let book = Book::embedded();
    let mut by_move: HashMap<usize, usize> = HashMap::new();
    for key in book.keys() {
        *by_move.entry(filled_from_key(key) + 1).or_default() += 1;
    }

    println!("\n=== Size of the shipped strategy ===");
    let mut moves: Vec<_> = by_move.into_iter().collect();
    moves.sort();
    for (ply, count) in &moves {
        println!("move {ply}: {count} positions to know");
    }
    println!("total: {} positions (move 9 is forced)", book.len());
}
