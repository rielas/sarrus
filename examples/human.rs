//! A strategy a person can actually hold in their head, and how well it does.
//!
//! `cargo run --release --example human`

use matrix::board::{Board, Digit, GameState, Outcome, calculate_determinant};
use matrix::players::sarrus::{MINUS, PLUS, Sarrus, line_product};
use matrix::players::{Player, Random, play_out};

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
        let plus: Digit = PLUS.iter().map(|l| line_product(&board, l, 0)).sum();
        let minus: Digit = MINUS.iter().map(|l| line_product(&board, l, 0)).sum();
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
