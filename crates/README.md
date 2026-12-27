# crates/ — companion.claude.ai Rust workspace

The Rust workspace behind the Claude companion — shared logic consumed by the
CLI and desktop clients.

Members of the root Cargo workspace. Clients (CLI, desktop, extensions, landing)
never reimplement shared logic — they consume these crates.

| Crate                                             | Kind                        | Purpose                                                                                                  |
| ------------------------------------------------- | --------------------------- | -------------------------------------------------------------------------------------------------------- |
| [`claude-companion-cli`](claude-companion-cli/)   | binary (`claude-companion`) | claude-companion CLI — local OpenAI-compatible proxy for free LLM providers                              |
| [`claude-companion-core`](claude-companion-core/) | library                     | Core library for claude-companion — free LLM provider registry, key store, and OpenAI-compatible routing |

## Layering

```
claude-companion-cli ──▶ claude-companion-core
```

`claude-companion-core` owns the shared logic; consumers stay thin shells over
it.

## Commands

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run -p claude-companion-cli# run the CLI
```
