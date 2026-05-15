{
  description = "KeePass dmenu-style credential picker for niri";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, rust-overlay }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      rustToolchain = pkgs.rust-bin.stable.latest.default.override {
        extensions = [ "rust-src" "rustfmt" "clippy" ];
      };
    in {
      devShells.${system}.default = pkgs.mkShell {
        nativeBuildInputs = [ pkgs.pkg-config ];
        buildInputs = [
          rustToolchain
          pkgs.wayland   # libwayland-client, needed by wl-clipboard-rs
          pkgs.fuzzel    # runtime UI dep, available in shell for testing
        ];

        RUST_BACKTRACE = "1";
      };

      packages.${system}.default = pkgs.rustPlatform.buildRustPackage {
        pname = "keepass-kzk-menu";
        version = "0.1.0";
        src = ./.;
        cargoLock.lockFile = ./Cargo.lock;
        nativeBuildInputs = [ pkgs.pkg-config pkgs.makeWrapper ];
        buildInputs = [ pkgs.wayland ];
        postInstall = ''
          wrapProgram $out/bin/keepass-kzk-menu \
            --prefix PATH : ${pkgs.lib.makeBinPath [ pkgs.fuzzel ]}
        '';
      };
    };
}
