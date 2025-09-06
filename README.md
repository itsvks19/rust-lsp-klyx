# Rust LSP

Rust Language support for Klyx

## Installation

Before installing this extension, install the [Rust Language Server](https://github.com/rust-lang/rust-analyzer) and ensure that it is on your `PATH`:

Install Rust (if not already installed)
```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Install Rust Analyzer
```
rustup component add rust-analyzer
```

All extensions to the `rust-analyzer` must be installed to the same virtualenv that you install the server into.

## Configuration

Use any of the [configuration settings](https://rust-analyzer.github.io/book/configuration.html) that rust-analyzer supports within your klyx config under `rust-analyzer`. Here's an example that disables the `clippy::needless_lifetimes` warning:

```jsonc
"rust-analyzer": {
  "settings": {
    "rust-analyzer": {
      "lints": {
        "clippy": {
          "enabled": true,
          "ignore": ["clippy::needless_lifetimes"]
        }
      }
    }
  }
}
```
