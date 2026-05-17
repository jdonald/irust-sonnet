# irust

A tree-walking Rust interpreter written in Rust. `irust` lets you run `.rs` files directly and explore Rust code interactively through a REPL — no compilation step required.

## Features

- **Variable binding** — `let` and `let mut`
- **Arithmetic** — `+`, `-`, `*`, `/`, `%`, with compound assignment (`+=`, `-=`, `*=`, `/=`)
- **Logic & comparison** — `&&`, `||`, `!`, `==`, `!=`, `<`, `>`, `<=`, `>=`
- **Control flow** — `if / else if / else`, `while`, `break`, `continue`
- **For loops** — range iteration (`0..n`, `1..=n`) and vector iteration
- **`match`** — integer, string, boolean, wildcard (`_`), and range patterns
- **Functions** — `fn` with typed parameters and return types, recursive calls
- **Comments** — `//` line comments
- **Vectors** — `vec![]`, `.push()`, `.pop()`, `.len()`, `.contains()`, indexing
- **Structs** — `struct` definitions with named fields and field access
- **String methods** — `.len()`, `.to_uppercase()`, `.to_lowercase()`, `.contains()`
- **`println!`** — `{}` and `{:?}` format specifiers
- **`format!`** — string formatting macro

## Build

```bash
cargo build --release
```

The binary is placed at `target/release/irust`.

## Usage

### Run a file

```bash
irust script.rs
```

`irust` parses and executes the file, calling `main()` automatically when it is defined — matching compiled Rust semantics.

### REPL

```bash
irust
```

```
irust REPL - type ':quit' or ':q' to exit
irust> let x = 6 * 7;
irust> println!("{}", x);
42
irust> :quit
Goodbye!
```

Multi-line constructs (functions, if blocks, etc.) are detected by brace depth — keep typing until all `{` are closed.

## Sample programs

The `samples/` directory contains 12 example programs:

| File | Description |
|---|---|
| `hello.rs` | Hello, world! |
| `factorial.rs` | Factorials of 1–10 |
| `fibonacci.rs` | First 15 Fibonacci numbers |
| `fizzbuzz.rs` | FizzBuzz 1–20 |
| `variables.rs` | Variable binding and arithmetic |
| `control_flow.rs` | `if/else` and `while` loop |
| `match_demo.rs` | `match`-style dispatch via `if/else if` |
| `vectors.rs` | Vec creation, push, indexing, iteration |
| `structs.rs` | Struct definition and field access |
| `functions.rs` | Multiple functions calling each other |
| `loops.rs` | `for` loops with ranges |
| `strings.rs` | String methods |

Run all samples with irust:

```bash
for f in samples/*.rs; do echo "=== $f ==="; irust "$f"; done
```

Verify they match compiled Rust output:

```bash
for f in samples/*.rs; do
  diff <(irust "$f") <(rustc "$f" -o /tmp/s && /tmp/s) && echo "OK: $f" || echo "DIFF: $f"
done
```

## Tests

```bash
cargo test
```

- **35 unit tests** — cover every language feature in isolation
- **23 rustc-comparison tests** — run each code snippet through both irust and `rustc`, asserting identical output

## Known limitations

- No generics, traits, lifetimes, or borrow checking
- No closures or anonymous functions
- No `HashMap`, `HashSet`, or other standard collections (only `Vec`)
- No `use` / `mod` / external crates
- No pattern destructuring in `match` (only simple wildcard and literal patterns)
- Integer literals only; no `u8`/`i32` type suffixes
- Error messages are descriptive but do not include source locations
- The subset of Rust supported is intentionally small — `irust` is an educational interpreter, not a complete Rust implementation
