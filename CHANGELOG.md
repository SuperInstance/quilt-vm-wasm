# Changelog

## 0.2.0

- The `wasm` feature is on by default. Before, `wasm-pack build` exported nothing.
- `stats()` and object values reach JavaScript as plain objects, not `Map`s.
- `tick` returns `bool` and refuses a negative or non-finite step. `bind` refuses NaN from JavaScript.
- Cells are no longer marked immutable. `reachable` from an unknown name is empty.
- README: `effect` records names only; it does not run or undo anything.
