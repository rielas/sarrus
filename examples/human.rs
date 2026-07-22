//! A strategy a person can actually hold in their head, and how well it does.
//!
//! `cargo run --release --example human`

use matrix::board::{Board, Digit, GameState, Move, Outcome, calculate_determinant};
use matrix::players::{Player, Random, play_out};

/// Sarrus' rule: the determinant is the sum of three products running one way
/// through the grid minus the sum of three running the other. Every cell sits on
/// exactly one line of each kind.
const PLUS: [[usize; 3]; 3] = [[0, 4, 8], [1, 5, 6], [2, 3, 7]];
const MINUS: [[usize; 3]; 3] = [[2, 4, 6], [1, 3, 8], [0, 5, 7]];

fn product(board: &Board, line: &[usize; 3], fill: Digit) -> Digit {
    line.iter()
        .map(|&c| if board[c] == 0 { fill } else { board[c] })
        .product()
}

/// The determinant a player would guess at if every gap were an average digit.
fn estimate(board: &Board) -> Digit {
    let left: Vec<Digit> = (1..=9).filter(|n| !board.contains(n)).collect();
    let fill = if left.is_empty() {
        0
    } else {
        left.iter().sum::<Digit>() / left.len() as Digit
    };

    PLUS.iter().map(|l| product(board, l, fill)).sum::<Digit>()
        - MINUS.iter().map(|l| product(board, l, fill)).sum::<Digit>()
}

/// Opens with a safe digit, then just follows the Sarrus estimate. With
/// `use_reply_rule`, move three also uses the proven answering digit.
struct Sarrus {
    use_reply_rule: bool,
}

impl Player for Sarrus {
    fn get_move(&self, state: &GameState) -> Option<Move> {
        if state.board.iter().all(|&x| x == 0) {
            return Some((4, 5));
        }

        let positive = state.is_pos_player_turn();
        let filled = state.board.iter().filter(|&&x| x != 0).count();

        // After 5 in the centre, the digit to answer with depends only on what
        // Negative played, never on where. The cell is left to the estimate.
        if self.use_reply_rule && positive && filled == 2 {
            let theirs = state.board.iter().find(|&&x| x != 0 && x != 5).copied()?;
            let answer = match theirs {
                7 | 9 => 8,
                8 => 7,
                _ => 9,
            };
            return state
                .get_possible_moves()
                .into_iter()
                .filter(|&(_, num)| num == answer)
                .max_by_key(|&(pos, num)| {
                    let mut b = state.board;
                    b[pos] = num;
                    estimate(&b)
                });
        }

        state
            .get_possible_moves()
            .into_iter()
            .max_by_key(|&(pos, num)| {
                let mut b = state.board;
                b[pos] = num;
                let score = estimate(&b);
                if positive { score } else { -score }
            })
    }
}

fn rate(label: &str, pos: &dyn Player, neg: &dyn Player, games: usize) {
    let (mut p, mut n, mut d) = (0, 0, 0);
    for _ in 0..games {
        let state = play_out(GameState::new([0; 9]), pos, neg);
        match Outcome::from_determinant(state.get_determinant().unwrap()) {
            Outcome::PositiveWins => p += 1,
            Outcome::NegativeWins => n += 1,
            Outcome::Draw => d += 1,
        }
    }
    let pct = |x: usize| 100.0 * x as f64 / games as f64;
    println!(
        "{label:34} win {:5.1}%  lose {:5.1}%  draw {:4.1}%",
        pct(p),
        pct(n),
        pct(d)
    );
}

fn main() {
    // Sarrus' rule really does decompose the determinant this way.
    for board in [
        [2, 7, 4, 9, 5, 1, 6, 3, 8],
        [1, 2, 3, 4, 5, 6, 7, 8, 9],
        [9, 1, 8, 2, 7, 3, 6, 4, 5],
    ] {
        let plus: Digit = PLUS.iter().map(|l| product(&board, l, 0)).sum();
        let minus: Digit = MINUS.iter().map(|l| product(&board, l, 0)).sum();
        assert_eq!(plus - minus, calculate_determinant(&board));
    }
    println!("Sarrus decomposition verified: + lines {PLUS:?}, - lines {MINUS:?}\n");

    // Every cell is on exactly one line of each kind.
    for cell in 0..9 {
        assert_eq!(PLUS.iter().filter(|l| l.contains(&cell)).count(), 1);
        assert_eq!(MINUS.iter().filter(|l| l.contains(&cell)).count(), 1);
    }
    // And any + line meets any - line in exactly one cell.
    for p in &PLUS {
        for m in &MINUS {
            assert_eq!(p.iter().filter(|c| m.contains(c)).count(), 1);
        }
    }
    println!("Each cell lies on one + line and one - line;");
    println!("each + line meets each - line in exactly one cell.\n");

    // What does the very best board look like?
    let mut best = ([0; 9], Digit::MIN);
    let mut perm: Board = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    permute(&mut perm, 0, &mut best);
    println!("Highest determinant reachable: {}", best.1);
    for row in best.0.chunks(3) {
        println!("  {row:?}");
    }
    let top: Vec<usize> = (0..9).filter(|&c| best.0[c] >= 7).collect();
    println!("  7, 8 and 9 sit at cells {top:?}");
    println!(
        "  all on one + line: {}\n",
        PLUS.iter().any(|l| top.iter().all(|c| l.contains(c)))
    );

    for use_reply_rule in [false, true] {
        let player = Sarrus { use_reply_rule };
        let name = if use_reply_rule {
            "Sarrus + reply rule"
        } else {
            "Sarrus"
        };
        println!("=== {name} ===");
        rate("  vs Random (2000 games)", &player, &Random {}, 2000);
        rate("  as Negative vs Random", &Random {}, &player, 2000);

        let mut losses = Vec::new();
        let mut total = 0;
        exhaustive(&mut [0; 9], &player, &mut losses, &mut total);
        println!(
            "  against every defence: {} of {total} lines lost ({:.2}%)",
            losses.len(),
            100.0 * losses.len() as f64 / total as f64
        );
        for board in losses.iter().take(3) {
            println!("    e.g. {board:?} -> {}", calculate_determinant(board));
        }
        println!();
    }
}

/// Positive follows the heuristic; Negative branches on everything.
fn exhaustive(board: &mut Board, player: &Sarrus, losses: &mut Vec<Board>, total: &mut usize) {
    let filled = board.iter().filter(|&&x| x != 0).count();

    if filled == 9 {
        *total += 1;
        if calculate_determinant(board) <= 0 {
            losses.push(*board);
        }
        return;
    }

    if filled % 2 == 0 {
        let (pos, num) = player
            .get_move(&GameState::new(*board))
            .expect("the board is not full");
        board[pos] = num;
        exhaustive(board, player, losses, total);
        board[pos] = 0;
    } else {
        for (pos, num) in GameState::new(*board).get_possible_moves() {
            board[pos] = num;
            exhaustive(board, player, losses, total);
            board[pos] = 0;
        }
    }
}

fn permute(board: &mut Board, i: usize, best: &mut (Board, Digit)) {
    if i == 9 {
        let det = calculate_determinant(board);
        if det > best.1 {
            *best = (*board, det);
        }
        return;
    }
    for j in i..9 {
        board.swap(i, j);
        permute(board, i + 1, best);
        board.swap(i, j);
    }
}
