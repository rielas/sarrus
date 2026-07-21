# matrix

The determinant game. Two players fill a 3x3 matrix by alternately placing the
digits 1 to 9, each used exactly once. **Positive** wants the determinant of the
finished matrix to be greater than zero, **Negative** wants it less than zero.
A determinant of exactly zero is a draw.

Positive moves first, and on every turn a player chooses both which empty cell
to fill and which unused digit to put in it — so the opening has 81 legal moves.

## The answer

**Positive wins with perfect play**, from an empty board and from a lone 7 in
the centre alike. `MinMax` proves it in about 0.3s:

```
cargo test --release
```

Two results worth knowing:

- Every one of the 81 opening moves leaves exactly 20008 favourable completions,
  so no first move is better than any other by that measure. The position only
  becomes interesting once a digit is down.
- The game has 17,209,234 reachable non-terminal positions, which is small
  enough to hold the whole solved game in memory.

## Engines

Both implement the `Player` trait.

| | approach | cost | plays |
|---|---|---|---|
| `MinMax` | searches to the end, caching each board's outcome in a transposition table | ~0.3s for the full game, then instant | perfectly |
| `BruteForce` | counts how many of the 9! full boards still reachable from a move end in the mover's favour | ~10ms table build, ~50ms per opening move | well, not perfectly — it assumes the opponent plays uniformly at random |

`MinMax` stops expanding a node the moment it reaches the best result its side
could possibly get. Because it only ever cuts off at that extreme, every cached
outcome is exact, unlike the bounds an alpha-beta window would store.

## Running

```
cargo run --release
```

Analyses one position, then plays 10000 games of `Random` (as Positive) against
`BruteForce` (as Negative). `BruteForce` wins around 99.8% of them.

## Layout

```
src/board.rs             Digit, Board, Outcome, GameState, the determinant
src/players/mod.rs       the Player trait and play_out
src/players/minmax.rs    perfect play
src/players/brute_force.rs
src/players/random.rs
src/main.rs              the simulation
```
