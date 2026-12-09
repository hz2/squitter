{
  description = "no_std 1090ES/DF17 (ADS-B extended squitter) message parser and encoder";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      crane,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };

        rustToolchain = pkgs.rust-bin.stable."1.98.0".default.override {
          extensions = [
            "rust-src"
            "clippy"
            "rustfmt"
          ];
          targets = [ "thumbv7em-none-eabi" ];
        };

        craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;

        # Keep in sync with `rust-version` in the workspace Cargo.toml.
        msrvToolchain = pkgs.rust-bin.stable."1.87.0".default;
        craneLibMsrv = (crane.mkLib pkgs).overrideToolchain msrvToolchain;

        # cleanCargoSource only keeps Rust/Cargo-relevant files; the
        # real-world-corpus test also needs its checked-in fixture data.
        src = pkgs.lib.fileset.toSource {
          root = ./.;
          fileset = pkgs.lib.fileset.unions [
            (craneLib.fileset.commonCargoSources ./.)
            ./crates/squitter/tests/fixtures
          ];
        };

        commonArgs = {
          inherit src;
          strictDeps = true;
          pname = "squitter-workspace";
          version = "0.1.1";
        };

        cargoArtifacts = craneLib.buildDepsOnly commonArgs;

        squitter-cli = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
            pname = "squitter-cli";
            cargoExtraArgs = "-p squitter-cli";
          }
        );

        squitter = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
            pname = "squitter";
            cargoExtraArgs = "-p squitter";
            doCheck = false;
          }
        );
      in
      {
        packages = {
          default = squitter-cli;
          inherit squitter-cli squitter;
        };

        checks = {
          inherit squitter-cli squitter;

          tests = craneLib.cargoTest (commonArgs // { inherit cargoArtifacts; });

          clippy = craneLib.cargoClippy (
            commonArgs
            // {
              inherit cargoArtifacts;
              cargoClippyExtraArgs = "--workspace --all-targets -- -D warnings";
            }
          );

          fmt = craneLib.cargoFmt { inherit src; };

          docs = craneLib.mkCargoDerivation (
            commonArgs
            // {
              inherit cargoArtifacts;
              pnameSuffix = "-docs";
              buildPhaseCargoCommand = "RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --all-features";
              installPhaseCommand = "mkdir -p $out";
            }
          );

          msrv = craneLibMsrv.cargoTest (
            commonArgs // { cargoArtifacts = craneLibMsrv.buildDepsOnly commonArgs; }
          );

          no-std-verify = craneLib.mkCargoDerivation (
            commonArgs
            // {
              inherit cargoArtifacts;
              pnameSuffix = "-nostd-verify";
              buildPhaseCargoCommand = "cargo build -p squitter --target thumbv7em-none-eabi";
              installPhaseCommand = "mkdir -p $out";
            }
          );
        };

        devShells.default = pkgs.mkShell {
          inputsFrom = [ squitter-cli ];
          packages = [
            rustToolchain
            pkgs.rust-analyzer
            pkgs.cargo-outdated
            pkgs.cargo-machete
          ];
        };

        # builds the browser demo (demo/build.sh)
        devShells.demo = pkgs.mkShell {
          packages = [
            (pkgs.rust-bin.stable."1.98.0".default.override { targets = [ "wasm32-unknown-unknown" ]; })
          ];
        };

        # cargo fuzz needs nightly for sanitizer flags
        devShells.fuzz = pkgs.mkShell {
          packages = [
            (pkgs.rust-bin.nightly.latest.default.override { extensions = [ "rust-src" ]; })
            pkgs.cargo-fuzz
          ];
        };
      }
    );
}
