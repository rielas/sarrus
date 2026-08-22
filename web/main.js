// The game loop and the rendering. All the reasoning lives in the Rust crate;
// this file only asks the worker questions and lays out the answers.

// Sarrus' rule, as in src/players/sarrus.rs. Structural constants of the
// decomposition, kept here so the panel can redraw without a round trip.
const PLUS = [[0, 4, 8], [1, 5, 6], [2, 3, 7]];
const MINUS = [[2, 4, 6], [1, 3, 8], [0, 5, 7]];

const CELL_NAMES = "abcdefghi";
const MARKS = { win: "✓", draw: "=", loss: "✗" };

const worker = new Worker("worker.js", { type: "module" });
const pending = new Map();
let nextId = 0;

worker.onmessage = (event) => {
    const { type, id, result, error } = event.data;

    if (type === "ready") {
        state.ready = true;
        newGame();
        return;
    }

    const waiting = pending.get(id);
    if (!waiting) return;
    pending.delete(id);
    error ? waiting.reject(new Error(error)) : waiting.resolve(result);
};

function ask(request) {
    const id = nextId++;
    return new Promise((resolve, reject) => {
        pending.set(id, { resolve, reject });
        worker.postMessage({ ...request, id });
    });
}

const state = {
    ready: false,
    board: Array(9).fill(0),
    humanPositive: true,
    difficulty: "perfect",
    selected: null,
    analysis: null,
    review: null,
    history: [],
    showHeatmap: false,
    showHint: true,
    thinking: false,
    detail: null,
};

const el = (id) => document.getElementById(id);
const boardEl = el("board");
const trayEl = el("tray");

const filled = (board) => board.filter((digit) => digit !== 0).length;
const positiveToMove = (board) => filled(board) % 2 === 0;
const humanToMove = () => positiveToMove(state.board) === state.humanPositive;
const sideName = (positive) => (positive ? "Positive" : "Negative");

// --- the loop -------------------------------------------------------------

function newGame() {
    state.board = Array(9).fill(0);
    state.selected = null;
    state.analysis = null;
    state.review = null;
    state.detail = null;
    state.history = [];
    advance();
}

async function advance() {
    render();

    if (filled(state.board) === 9) {
        state.analysis = null;
        state.thinking = false;
        render();
        return;
    }

    state.thinking = true;
    render();

    try {
        if (humanToMove()) {
            state.analysis = await ask({ type: "analyse", board: state.board });
        } else {
            const move = await ask({
                type: "engineMove",
                board: state.board,
                difficulty: state.difficulty,
            });
            apply(move.cell, move.digit);
            state.thinking = false;
            await advance();
            return;
        }
    } catch (problem) {
        state.analysis = { error: String(problem.message) };
    }

    state.thinking = false;
    render();
}

function apply(cell, digit) {
    state.history.push({
        before: [...state.board],
        positive: positiveToMove(state.board),
        cell,
        digit,
    });
    state.board[cell] = digit;
}

function play(cell, digit) {
    // The analysis in hand is of the position being left, so the review has to
    // be taken before the move is made.
    state.review = reviewOf(cell, digit);
    state.detail = null;
    state.selected = null;
    apply(cell, digit);
    advance();
}

function reviewOf(cell, digit) {
    const analysis = state.analysis;
    if (!analysis || analysis.error || analysis.over) return null;

    const played = analysis.moves.find((m) => m.cell === cell && m.digit === digit);
    if (!played) return null;

    const order = { loss: 0, draw: 1, win: 2 };
    const best = analysis.best;

    if (order[played.verdict] < order[analysis.verdict]) {
        return {
            kind: "lost",
            text:
                `${digit} at ${CELL_NAMES[cell]} gives up the ${analysis.verdict}. ` +
                `${best.digit} at ${CELL_NAMES[best.cell]} still held it.`,
            board: [...state.board],
            move: best,
        };
    }

    if (analysis.moves.length === 1) return null;

    const sharing = analysis.counts[played.verdict];
    return {
        kind: "held",
        text:
            played.verdict === "loss"
                ? `Every move there lost, so nothing was given up.`
                : `That held the ${played.verdict} — ${sharing} of ${analysis.moves.length} moves did.`,
        board: [...state.board],
        move: played,
    };
}

// --- rendering ------------------------------------------------------------

function bestPerCell() {
    const best = new Map();
    if (!state.analysis || state.analysis.error || state.analysis.over) return best;

    // `moves` arrives ranked, so the first entry for a cell is that cell's best.
    for (const move of state.analysis.moves) {
        if (!best.has(move.cell)) best.set(move.cell, move);
    }
    return best;
}

function render() {
    renderBoard();
    renderTray();
    renderTurn();
    renderVerdict();
    renderReview();
    renderReasons();
    renderLines();
    renderLog();

    el("heatmap").setAttribute("aria-pressed", String(state.showHeatmap));
    el("hint").setAttribute("aria-pressed", String(state.showHint));
}

function renderBoard() {
    const analysis = state.analysis;
    const usable = analysis && !analysis.error && !analysis.over;
    const best = bestPerCell();
    const last = state.history[state.history.length - 1];
    boardEl.replaceChildren();

    for (let cell = 0; cell < 9; cell++) {
        const button = document.createElement("button");
        button.className = "cell";
        button.type = "button";

        const name = document.createElement("span");
        name.className = "name";
        name.textContent = CELL_NAMES[cell];
        button.append(name);

        if (state.board[cell] !== 0) {
            button.append(document.createTextNode(String(state.board[cell])));
            button.disabled = true;
        } else {
            button.classList.add("empty");
            button.disabled = !state.ready || !humanToMove() || state.thinking;
            button.onclick = () => onCell(cell);

            const suggestion = best.get(cell);
            if (state.showHeatmap && suggestion) {
                button.dataset.verdict = suggestion.verdict;

                const digit = document.createElement("span");
                digit.className = "hint-digit";
                digit.textContent = String(suggestion.digit);
                button.append(digit);

                const mark = document.createElement("span");
                mark.className = "verdict-mark";
                mark.textContent = MARKS[suggestion.verdict];
                button.append(mark);

                button.title =
                    `${suggestion.digit} at ${CELL_NAMES[cell]} — best here: ` +
                    `${suggestion.verdict}, ${suggestion.favourable} of ` +
                    `${suggestion.completions} boards favourable`;
            }

            if (state.showHint && usable && analysis.best.cell === cell) {
                button.classList.add("recommended");
                if (!state.showHeatmap) {
                    const digit = document.createElement("span");
                    digit.className = "hint-digit";
                    digit.textContent = String(analysis.best.digit);
                    button.append(digit);
                }
            }
        }

        if (last && last.cell === cell) button.classList.add("last-move");
        boardEl.append(button);
    }
}

function renderTray() {
    trayEl.replaceChildren();

    for (let digit = 1; digit <= 9; digit++) {
        const button = document.createElement("button");
        button.className = "digit";
        button.type = "button";
        button.textContent = String(digit);
        button.disabled =
            state.board.includes(digit) || !state.ready || !humanToMove() || state.thinking;
        button.setAttribute("aria-pressed", String(state.selected === digit));
        button.onclick = () => {
            state.selected = state.selected === digit ? null : digit;
            render();
        };
        trayEl.append(button);
    }
}

function onCell(cell) {
    if (state.selected === null) {
        // No digit chosen yet: take the recommendation's digit if there is one,
        // so a single click is enough to follow the coach.
        const suggestion = bestPerCell().get(cell);
        if (!suggestion) return;
        state.selected = suggestion.digit;
        render();
        return;
    }
    play(cell, state.selected);
}

function renderTurn() {
    const turn = el("turn");

    if (!state.ready) {
        turn.textContent = "Loading the engine…";
    } else if (filled(state.board) === 9) {
        turn.textContent = "The board is full.";
    } else if (state.thinking && !humanToMove()) {
        turn.textContent = `${sideName(!state.humanPositive)} is thinking…`;
    } else if (humanToMove()) {
        turn.textContent =
            state.selected === null
                ? `Your turn as ${sideName(state.humanPositive)} — pick a digit, then a cell.`
                : `Placing ${state.selected} — pick a cell.`;
    } else {
        turn.textContent = `${sideName(!state.humanPositive)} to play.`;
    }
}

function renderVerdict() {
    const strip = el("verdict");
    const text = el("verdict-text");
    const icon = strip.querySelector(".icon");
    const analysis = state.analysis;

    const set = (verdict, glyph, message) => {
        strip.dataset.verdict = verdict;
        icon.textContent = glyph;
        text.textContent = message;
    };

    if (!state.ready) return set("none", "·", "Loading the engine…");

    if (filled(state.board) === 9) {
        const det = determinant(state.board);
        const winner = det > 0 ? "Positive" : det < 0 ? "Negative" : null;
        const youWon = winner === sideName(state.humanPositive);
        return set(
            winner === null ? "draw" : youWon ? "win" : "loss",
            winner === null ? "=" : youWon ? "✓" : "✗",
            winner === null
                ? `Determinant ${det} — a draw.`
                : `Determinant ${det} — ${winner} wins. You ${youWon ? "won" : "lost"}.`,
        );
    }

    if (state.thinking) return set("thinking", "·", "Searching…");
    if (!analysis) return set("none", "·", "Waiting for the engine.");
    if (analysis.error) return set("none", "!", analysis.error);

    const you = sideName(state.humanPositive);
    const them = sideName(!state.humanPositive);
    const message = {
        win: `${you} wins with perfect play from here.`,
        draw: `A draw is the most ${you} can force from here.`,
        loss: `${them} wins with perfect play from here — you need a mistake.`,
    }[analysis.verdict];

    set(analysis.verdict, MARKS[analysis.verdict], message);
}

function renderReview() {
    const box = el("review");
    box.replaceChildren();

    const review = state.review;
    if (!review) return;

    const panel = document.createElement("div");
    panel.className = review.kind === "held" ? "review held" : "review";

    const heading = document.createElement("strong");
    heading.textContent = review.kind === "held" ? "Your last move held" : "Your last move";
    panel.append(heading, document.createTextNode(review.text));

    if (review.kind === "lost") {
        const why = document.createElement("button");
        why.type = "button";
        why.textContent = "Why?";
        why.style.marginTop = "0.5rem";
        why.onclick = () => showDetail(review.board, review.move);
        panel.append(document.createElement("br"), why);
    }

    box.append(panel);
}

function renderReasons() {
    const box = el("reasons");
    box.replaceChildren();

    if (state.detail) {
        box.append(paragraph(state.detail.heading, "lead"));
        for (const sentence of state.detail.sentences) box.append(paragraph(sentence));

        const back = document.createElement("button");
        back.type = "button";
        back.textContent = "Back to the position";
        back.onclick = () => {
            state.detail = null;
            render();
        };
        box.append(back);
        return;
    }

    const analysis = state.analysis;
    if (!state.showHint || !analysis || analysis.error || analysis.over) return;
    if (!humanToMove()) return;

    const best = analysis.best;
    box.append(paragraph(`Play ${best.digit} at ${CELL_NAMES[best.cell]}.`, "lead"));
    for (const sentence of analysis.sentences) box.append(paragraph(sentence));
}

function paragraph(text, className) {
    const p = document.createElement("p");
    if (className) p.className = className;
    p.textContent = text;
    return p;
}

async function showDetail(board, move) {
    state.detail = {
        heading: `${move.digit} at ${CELL_NAMES[move.cell]}`,
        sentences: ["Working it out…"],
    };
    render();

    try {
        const answer = await ask({
            type: "explain",
            board,
            cell: move.cell,
            digit: move.digit,
        });
        state.detail.sentences = answer.sentences;
    } catch (problem) {
        state.detail.sentences = [String(problem.message)];
    }
    render();
}

function determinant(board) {
    const product = (line) => line.reduce((total, cell) => total * board[cell], 1);
    return (
        PLUS.reduce((total, line) => total + product(line), 0) -
        MINUS.reduce((total, line) => total + product(line), 0)
    );
}

function renderLines() {
    const body = el("lines").querySelector("tbody");
    body.replaceChildren();

    const row = (sign, line) => {
        const complete = line.every((cell) => state.board[cell] !== 0);
        const tr = document.createElement("tr");

        const name = document.createElement("td");
        const signEl = document.createElement("span");
        signEl.className = "sign";
        signEl.textContent = sign;
        name.append(signEl, document.createTextNode(" " + line.map((c) => CELL_NAMES[c]).join("-")));

        const terms = document.createElement("td");
        terms.textContent = line
            .map((cell) => (state.board[cell] === 0 ? "_" : state.board[cell]))
            .join(" × ");

        const value = document.createElement("td");
        value.className = "value";
        value.textContent = complete
            ? String(line.reduce((total, cell) => total * state.board[cell], 1))
            : "—";

        tr.append(name, terms, value);
        return tr;
    };

    for (const line of PLUS) body.append(row("+", line));
    for (const line of MINUS) body.append(row("−", line));

    const total = document.createElement("tr");
    total.className = "total";
    const label = document.createElement("td");
    label.textContent = "Determinant";
    label.colSpan = 2;
    const value = document.createElement("td");
    value.className = "value";
    value.textContent = filled(state.board) === 9 ? String(determinant(state.board)) : "—";
    total.append(label, value);
    body.append(total);
}

function renderLog() {
    const list = el("log");
    list.replaceChildren();

    if (state.history.length === 0) {
        const empty = document.createElement("li");
        empty.textContent = "No moves yet.";
        list.append(empty);
        return;
    }

    state.history.forEach((entry, index) => {
        const item = document.createElement("li");

        const who = document.createElement("span");
        who.className = "who";
        who.textContent = `${index + 1}. ${sideName(entry.positive)}`;

        const what = document.createElement("button");
        what.type = "button";
        what.style.cssText = "border:0;background:none;padding:0;color:inherit;text-align:left";
        what.textContent = `${entry.digit} at ${CELL_NAMES[entry.cell]}`;
        what.title = "Why this move?";
        what.onclick = () =>
            showDetail(entry.before, { cell: entry.cell, digit: entry.digit });

        item.append(who, what);
        list.append(item);
    });
}

// --- controls -------------------------------------------------------------

el("side").onchange = (event) => {
    state.humanPositive = event.target.value === "positive";
    newGame();
};

el("difficulty").onchange = (event) => {
    state.difficulty = event.target.value;
};

el("restart").onclick = () => newGame();

el("heatmap").onclick = () => {
    state.showHeatmap = !state.showHeatmap;
    render();
};

el("hint").onclick = () => {
    state.showHint = !state.showHint;
    state.detail = null;
    render();
};

render();
