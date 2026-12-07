# nerv-fetch

Minimal terminal system info box written in Rust (edition 2024, no external dependencies).

## Usage

~~~fish
cargo run --release
~~~

## Build

~~~fish
git clone https://github.com/XcrusoX/nerv-fetch.git
cd nerv-fetch
cargo build --release
~~~

## Behavior

- Reads \`model name\` from \`/proc/cpuinfo\` (falling back to a default string if unavailable).
- Prints a fixed ANSI box showing OS, shell, a slice of the CPU model string, and status.
