# Turbo Pascal 7 for Zed

Files: `extension.toml`, `Cargo.toml`, `src/lib.rs` (starts the server), `languages/turbo-pascal/config.toml`.
The tree-sitter grammar (Isopod/tree-sitter-pascal) is only used for brackets/indent; colours come from the
server's semantic tokens, so no `highlights.scm` is shipped.

## Install (dev)

1. `rustup target add wasm32-wasip1` (Rust installed through rustup, not a distro package).
2. Zed: command palette -> `zed: install dev extension` -> choose this folder.

## settings.json

```json
{
  "languages": {
    "Turbo Pascal": {
      "semantic_tokens": "full",
      "format_on_save": "on",
      "formatter": "language_server",
      "tab_size": 2
    }
  },
  "lsp": {
    "tp7ls": {
      "binary": { "path": "/path/to/tp7ls/build/fpls" },
      "initialization_options": { "toolchain": "/path/to/TP" }
    }
  },
  "global_lsp_settings": {
    "semantic_token_rules": [
      { "token_type": "label", "style": ["label", "constant"] },
      { "token_type": "macro", "style": ["preproc", "keyword"] }
    ]
  }
}
```

Run `make build/fpls` in the language server project. Set `binary.path` to the resulting executable, or omit `binary` if `fpls` is on PATH. No arguments are required.

For Turbo Pascal, set `toolchain` to the installation directory (for example, the folder containing `BIN/TURBO.TPL`) or to `TURBO.TPL` itself. Without this option, `fpls` only searches for Free Pascal.

## Encoding (cp866) - the one real caveat

Zed has no encoding setting. It detects the encoding when a file is opened (BOM, then valid UTF-8, then a
statistical guess) and writes the file back in the detected one. Russian cp866 text is easily guessed wrong
(KOI8-R / windows-1251): comments show as garbage, and saving then writes that guess back. Pure-ASCII files are
safe. The server itself always receives UTF-8 from Zed and reads units from disk as cp866, so analysis and
formatting are unaffected. If your sources have Cyrillic in cp866, check a file first; if it is garbled, keep
editing those files in Neovim.
