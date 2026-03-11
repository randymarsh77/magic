{
  description = "magic — zero-conf dynamic direnv using auto-detect voodoo";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "clippy" "rustfmt" "rust-analyzer" ];
        };

        nativeBuildInputs = [ rustToolchain pkgs.pkg-config ];
        buildInputs = [ ];

      in {
        # Development shell with all tooling for working on magic itself
        devShells.default = pkgs.mkShell {
          inherit nativeBuildInputs buildInputs;
          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";
        };

        # Build the magic binary
        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "magic";
          version = "0.1.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          inherit nativeBuildInputs buildInputs;
          meta = {
            description = "Zero-conf dynamic direnv using auto-detect voodoo";
            homepage = "https://github.com/randymarsh77/magic";
            license = pkgs.lib.licenses.mit;
            mainProgram = "magic";
          };
        };

        # Expose the magic binary as an app
        apps.default = flake-utils.lib.mkApp {
          drv = self.packages.${system}.default;
        };
      });
}
