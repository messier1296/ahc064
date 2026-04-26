# Repository Guidelines

## Project Structure & Module Organization
The solver lives in [`src/main.rs`](/home/hayato/heuristic/ahc064/src/main.rs). The repository root is a single Rust binary crate defined by [`Cargo.toml`](/home/hayato/heuristic/ahc064/Cargo.toml). Supporting AtCoder tooling is isolated in [`tools/`](/home/hayato/heuristic/ahc064/tools), which contains a separate Cargo project with generators and visualizers under `tools/src/bin/`. Sample inputs are stored in `tools/in/`, and seed lists live in `tools/seeds.txt`.

## Build, Test, and Development Commands
Use Cargo from the repository root for solver work:

- `cargo check` validates `src/main.rs` quickly without producing a release binary.
- `cargo run --release < input.txt` runs the solver on a case.

Use Cargo from `tools/` for local evaluation:

- `cd tools && cargo run -r --bin gen seeds.txt` generates additional inputs into `tools/in/`.
- `cd tools && cargo run -r --bin vis in/0000.txt out.txt` scores and visualizes an output, writing `vis.html`.

## Coding Style & Naming Conventions
Follow standard Rust style: 4-space indentation, `snake_case` for functions and variables, `CamelCase` for structs/enums, and `SCREAMING_SNAKE_CASE` for constants. Run `cargo fmt` before submitting changes. Keep solver state and heuristics in small structs or helper functions instead of expanding `main()` further. Prefer `Vec<T>`-based data structures and explicit integer types when score logic depends on bounds.

## Testing Guidelines
Do not add Rust unit tests for this repository unless explicitly requested. Use `cargo check` for compile validation and the `tools` visualizer for behavioral validation on sample inputs. For heuristic changes, compare scores on multiple seeds rather than relying on a single case.

## Commit & Pull Request Guidelines
This repository currently has no commit history, so use short imperative commit messages such as `Implement greedy state transition`. Keep each commit scoped to one idea. Pull requests should include:

- A brief summary of the heuristic or refactor.
- The commands used for verification, for example `cargo check` and a few `tools` visualizer runs.
- Before/after score notes when behavior changes materially.

## Repository Hygiene
Do not commit generated artifacts from ad hoc runs unless they are intentionally curated inputs. Ignore Windows `:Zone.Identifier` sidecar files when editing or reviewing `tools/in/`.
