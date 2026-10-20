# keepass-kzk-menu

A dmenu-style KeePass credential picker for niri (Wayland). Type your master
password, search your entries, and copy a password, username, or TOTP code to
the clipboard. Recently used entries appear at the top.

## Dependencies

- A `.kdbx` KeePass database (created with KeePassXC or compatible)
- A Wayland compositor (niri, sway, etc.)

## Build

Requires [Nix](https://nixos.org) with flakes enabled.

```bash
git clone <repo>
cd keepass-kzk-menu
nix develop
cargo build --release
```

The binary ends up at `target/release/keepass-kzk-menu`. Copy it somewhere on
your `PATH`, or install it directly:

```bash
nix profile install .#keepass-kzk-menu
```

## Daemon

The first invocation prompts for the master password and starts a background
daemon that holds the decrypted entries in memory over a Unix socket
(`$XDG_RUNTIME_DIR/keepass-kzk-menu.sock`, mode `0600`). Subsequent
invocations connect to the running daemon and skip the password prompt entirely.

The daemon auto-locks after `daemon_timeout` seconds of inactivity. You can
also lock it immediately:

```bash
keepass-kzk-menu --lock
```

## Configuration

Create `~/.config/keepass-kzk-menu/config`:

```
database_path     = /home/you/passwords.kdbx
clipboard_timeout = 30
max_last_used     = 10
daemon_timeout    = 300
copy_to_clipboard = true
type_to_window    = false
unsecure_totp     = false
```

| Key | Default | Description |
|-----|---------|-------------|
| `database_path` | — | Path to your `.kdbx` file. **Required.** Can also be set via `KEEPASS_DB` env var (env takes precedence). |
| `clipboard_timeout` | `30` | Seconds before the clipboard is cleared. Set to `0` to disable. |
| `max_last_used` | `10` | How many recently used entries to pin at the top of the list. |
| `daemon_timeout` | `300` | Seconds of inactivity before the daemon auto-locks. Set to `-1` to disable. |
| `copy_to_clipboard` | `true` | Copy the selected value to the clipboard. |
| `type_to_window` | `false` | Type the selected value into the currently focused Wayland window via `wtype`. Both options can be enabled simultaneously. Requires `wtype` on `PATH`. |
| `unsecure_totp` | `false` | Allow TOTP secrets shorter than 128 bits (needed for some KeePassXC entries). |

## Usage

Run `keepass-kzk-menu` (bind it to a key in your niri config for quick access).

1. On the first call a fuzzel prompt asks for your master password; subsequent
   calls skip this step (daemon is already running).
2. A fuzzel window lists all entries — recently used ones are starred at the
  top. Each entry shows its available actions in `[USER]`, `[PASS]`, `[TOTP]`
  order; `[USER]` appears only when a username exists, and `[TOTP]` appears
  only when configured. Each row includes the title followed by the login
  (for example, `[PASS] site.example alice`), so accounts for the same site
  can be distinguished. Entries without a login show only the title.
  Use fuzzel's `custom-1` action on a selected starred
  entry to remove it from the recent list.
3. Select a line and the value is copied to the clipboard and/or typed into the
   focused window depending on your config.
4. The clipboard clears automatically after `clipboard_timeout` seconds.

To bind fuzzel's `custom-1` action to `Control+u`, add this to
`~/.config/fuzzel/fuzzel.ini`:

```ini
[key-bindings]
custom-1=Control+u
```

### TOTP

TOTP is supported for entries that store the secret as an `otpauth://` URI in
the `otp` field (the default format used by KeePassXC). If your entry uses a
secret shorter than 128 bits, set `unsecure_totp = true`.

### niri key binding

```kdl
bindings {
    Mod+P { spawn "keepass-kzk-menu"; }
}
```

## NixOS Integration

Add the flake as an input in your NixOS config's `flake.nix`:

```nix
inputs = {
  keepass-kzk-menu = {
    url = "github:kozko2001/keepass-kzk-menu";
    inputs.nixpkgs.follows = "nixpkgs";
  };
};
```

Then add the package to your system or home-manager config:

```nix
# system-wide (configuration.nix / a module)
environment.systemPackages = [
  inputs.keepass-kzk-menu.packages.${pkgs.system}.default
];

# or via home-manager
home.packages = [
  inputs.keepass-kzk-menu.packages.${pkgs.system}.default
];
```

`fuzzel` is bundled as a dependency — no separate install needed.
