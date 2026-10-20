# keepass-kzk-menu

A dmenu-style KeePass credential picker for niri (Wayland).

## User Flow

```
launch binary
    → fuzzel --password prompt     (master password, input hidden)
    → unlock KeePass DB
    → fuzzel flat entry list       (last-used at top, rest alphabetical)
        "★ [USER] GitHub alice"
        "★ [PASS] GitHub alice"
        "  [PASS] Email"
        "  [TOTP] Email"
        ...
    → wl-clipboard-rs copies selected value to clipboard
    → forked child serves + clears clipboard after 30s
    → update last-used list
```

Two fuzzel windows total. No intermediate action menu.

## Architecture

Single Rust binary, runs once per use. Spawns `fuzzel --dmenu` twice
sequentially (password prompt, then entry list). All Wayland clipboard
handling done in pure Rust via `wl-clipboard-rs`.

### Modules

| File | Responsibility |
|------|---------------|
| `main.rs` | top-level flow |
| `config.rs` | load `~/.config/keepass-kzk-menu/config` |
| `db.rs` | open + unlock KeePass file, flatten to `Vec<Entry>` |
| `fuzzel.rs` | spawn fuzzel, pipe lines in, read selection out |
| `clipboard.rs` | copy via `wl-clipboard-rs` with background clear |
| `state.rs` | last-used list in `~/.local/share/keepass-kzk-menu/state` |
| `totp.rs` | parse `otpauth://` URI, generate current 6-digit code |

### Entry model

```rust
struct Entry {
    uuid:     String,          // hex, stable key for state file
    title:    String,
    username: String,
    password: String,
    totp_uri: Option<String>,  // otpauth:// from the otp field, if present
    group:    String,
}
```

### Flat list items

Each `Entry` expands to 1–3 display lines sent to fuzzel, in `[USER]`,
`[PASS]`, `[TOTP]` order:

```
{prefix}[USER] {title} {username}       ← only if entry has a username
{prefix}[PASS] {title} {username}
{prefix}[TOTP] {title} {username}       ← only if entry has a TOTP URI
```

`prefix` is `★ ` for last-used entries, `  ` otherwise.
If the username is empty, omit it and its preceding space.

After fuzzel returns the selected line, parse it back:
- strip the star/spacing prefix and action label to get `(display label, action)`
- match the full title-and-username display label, resolve the value for `action`

## Config (`~/.config/keepass-kzk-menu/config`)

Simple `key = value` format, parsed with `str::split_once('=')`. No crate.

```
database_path     = /home/user/passwords.kdbx
clipboard_timeout = 30
max_last_used     = 10
```

Defaults compiled in; file is optional. `database_path` can also be set via
`KEEPASS_DB` env var (env takes precedence).

## State (`~/.local/share/keepass-kzk-menu/state`)

One line per entry: `uuid|title|unix_timestamp`. Parsed manually.
Capped at `max_last_used` lines. On each successful copy the used entry
moves to the top.

```
a1b2c3d4|GitHub|1747300000
e5f6a7b8|Email|1747299000
```

## fuzzel Integration

**Window 1 — password prompt**
```
fuzzel --dmenu --password --prompt "Master password: "
```
stdin: empty. stdout: the typed password.

**Window 2 — flat entry list**
```
fuzzel --dmenu --prompt "KeePass> "
```
stdin: all flat lines (last-used first, then alphabetical).
stdout: the selected line e.g. `★ [PASS] GitHub alice`.

## Clipboard

`wl-clipboard-rs` with `ServeRequests::Until(now + timeout)`.
The library forks a background child to own the Wayland selection and serve
paste requests; the main binary exits immediately after the fork. The child
exits (clearing the clipboard) once the timeout elapses.

## TOTP

`totp-rs` parses the `otpauth://totp/...` URI via `TOTP::from_url()` and
`totp.generate_current()` returns the current code as a string. Algorithm,
digits, and period come from the URI.

## Paths (stdlib only)

```rust
fn config_dir() -> PathBuf {
    env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join(".config"))
        .join("keepass-kzk-menu")
}

fn data_dir() -> PathBuf {
    env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home().join(".local/share"))
        .join("keepass-kzk-menu")
}

fn home() -> PathBuf {
    PathBuf::from(env::var("HOME").expect("HOME not set"))
}
```

## Error Handling

`Box<dyn std::error::Error>` throughout. User-visible errors (wrong password,
DB not found, fuzzel not in PATH) printed to stderr, exit code 1.

## Dependencies

```toml
[dependencies]
keepass         = "0.6"   # KeePass 3.x / 4.x database parsing
wl-clipboard-rs = "0.9"   # Wayland clipboard, pure Rust, forks background child
totp-rs         = "5"     # TOTP generation from otpauth:// URIs
```

## flake.nix

```nix
inputs:
  nixpkgs       → nixos-unstable
  rust-overlay  → oxalica/rust-overlay

devShell packages:
  rust-bin.stable.latest.default  (with rust-src, rustfmt, clippy)
  pkg-config
  fuzzel          # runtime dep, in shell for testing
```

`packages.default` builds the binary via `rustPlatform.buildRustPackage`
for `nix profile install` or NixOS module use.

## Implementation Order

1. `flake.nix` + `Cargo.toml` — `nix develop` works, `cargo check` passes
2. `config.rs` — parse config file, env var override, defaults
3. `db.rs` — unlock KeePass DB, return `Vec<Entry>`
4. `state.rs` — read/write last-used file
5. `totp.rs` — generate code from stored URI
6. `fuzzel.rs` — `fn prompt_password() -> String` and `fn pick(lines) -> Option<String>`
7. `main.rs` — wire full flow
8. `clipboard.rs` — copy with wl-clipboard-rs + timeout

## Security Notes

- Master password zeroed (overwritten with zeros) immediately after DB unlock
- Decrypted passwords live in memory only for the duration of the copy call
- `--password` flag suppresses echo and omits input from fuzzel history
- Nothing sensitive written to disk, `/tmp`, or logs
