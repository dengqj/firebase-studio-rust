# flake.nix
{
  description = "A flake for a robust Rust development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    crane.url = "github:ipetkov/crane";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, crane, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        craneLib = (crane.mkLib pkgs).overrideToolchain (
          pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml
        );

        cargoArtifacts = craneLib.buildDepsOnly {
          src = ./.;
          nativeBuildInputs = with pkgs; [ pkg-config ];
          buildInputs = with pkgs; [ openssl ];
        };

        my-app = craneLib.buildPackage {
          src = ./.;
          nativeBuildInputs = with pkgs; [ pkg-config ];
          buildInputs = with pkgs; [ openssl cargoArtifacts ];
        };

      in
      {
        packages.default = my-app;

        devShells.default = pkgs.mkShell {
          inputsFrom = [ my-app ];

          nativeBuildInputs = with pkgs; [
            craneLib.cargo
            craneLib.rustc
            rust-analyzer

            cargo-watch

            openssl
            pkg-config
          ];

          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";

          shellHook = "unset PROMPT_COMMAND";
        };
      }
    );
}
