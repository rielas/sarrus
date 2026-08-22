// Owns the engine. Analysis can take seconds the first time it has to search a
// real position, and the transposition table it fills is what makes every later
// call cheap — so the engine is built once here and never moves off this thread.

import init, { Engine } from "./pkg/matrix.js";

let engine = null;
let wasm = null;

const ready = init().then((exports) => {
    wasm = exports;
    engine = new Engine();
    postMessage({ type: "ready" });
});

const handlers = {
    analyse: (request) => engine.analyse(Int32Array.from(request.board)),
    engineMove: (request) =>
        engine.engine_move(Int32Array.from(request.board), request.difficulty),
    explain: (request) =>
        engine.explain_move(Int32Array.from(request.board), request.cell, request.digit),
    // What the search is costing: the table it has filled, and the linear
    // memory that table lives in.
    stats: () =>
        JSON.stringify({
            cached: engine.cached_positions(),
            bytes: wasm.memory.buffer.byteLength,
        }),
};

onmessage = async (event) => {
    const request = event.data;
    await ready;

    const handler = handlers[request.type];
    if (!handler) {
        postMessage({ id: request.id, error: `unknown request ${request.type}` });
        return;
    }

    try {
        postMessage({ id: request.id, result: JSON.parse(handler(request)) });
    } catch (problem) {
        postMessage({ id: request.id, error: String(problem) });
    }
};
