# Lean proof of the determinant game

    lake build

Takes about 85 seconds and 6GB of memory. Lean 4.34.1, no dependencies.

| theorem | says |
|---|---|
| `positive_wins` | Positive, moving first on an empty board, can force a determinant above zero |
| `opening_wins_iff` | an opening wins for Positive exactly when its digit is 4 to 8, in any cell |
| `opening_loses_iff` | after a 1, 2, 3 or 9 in any cell, Negative can force a determinant below zero |

To trust the result, read `DetGame/Game.lean` (the rules and `CanForce`) and the
statements in `DetGame/Theorems.lean`. Everything else is checked by the kernel.
No `sorry`, no `native_decide`; only Lean's three standard axioms.

- `Checker.lean`: a small checker for winning strategies, and its soundness proof.
- `Symmetry.lean`: why the opening cell does not matter.
- `Cert/`: generated strategies. `D4` is the move `Book` plays from
  `assets/book.bin` in each of the 39,233 positions it can be asked about, last
  forced moves aside. The rest come from `MinMax`.

Not covered: the Rust code itself, and the five rules of thumb, which are not a
perfect strategy.
