# keepass-kzk-menu

A dmenu-style KeePass credential picker for niri (Wayland). Type your master
password, search your entries, and copy a password, username, or TOTP code to
the clipboard. Recently used entries appear at the top.

## Dependencies

- **[fuzzel](https://codeberg.org/dnkl/fuzzel)** — Wayland application launcher used as the UI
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

## Configuration

Create `~/.config/keepass-kzk-menu/config`:

```
database_path     = /home/you/passwords.kdbx
clipboard_timeout = 30
max_last_used     = 10
```

| Key | Default | Description |
|-----|---------|-------------|
| `database_path` | — | Path to your `.kdbx` file. **Required.** Can also be set via `KEEPASS_DB` env var (env takes precedence). |
| `clipboard_timeout` | `30` | Seconds before the clipboard is cleared. Set to `0` to disable. |
| `max_last_used` | `10` | How many recently used entries to pin at the top of the list. |

## Usage

Run `keepass-kzk-menu` (bind it to a key in your niri config for quick access).

1. A fuzzel prompt asks for your master password.
2. A second fuzzel window lists all entries — recently used ones are starred at
   the top. Entries with a username show a `[USER]` line; entries with TOTP
   show a `[TOTP]` line.
3. Select a line and the value is copied to your clipboard.
4. The clipboard clears automatically after `clipboard_timeout` seconds.

### TOTP

TOTP is supported for entries that store the secret as an `otpauth://` URI in
the `otp` field (the default format used by KeePassXC).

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

`fuzzel` must also be installed — it is not bundled with this package.
