{
  description = "no_std ADS-B (Mode S DF17) message parser and encoder";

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

        src = craneLib.cleanCargoSource ./.;

        commonArgs = {
          inherit src;
          strictDeps = true;
          pname = "adsb-workspace";
          version = "0.1.0";
        };

        cargoArtifacts = craneLib.buildDepsOnly commonArgs;

        adsb-cli = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
            pname = "adsb-cli";
            cargoExtraArgs = "-p adsb-cli";
          }
        );

        adsb-core = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
            pname = "adsb-core";
            cargoExtraArgs = "-p adsb-core";
            doCheck = false;
          }
        );
      in
      {
        packages = {
          default = adsb-cli;
          inherit adsb-cli adsb-core;
        };

        checks = {
          inherit adsb-cli adsb-core;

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
              buildPhaseCargoCommand = "cargo build -p adsb-core --target thumbv7em-none-eabi";
              installPhaseCommand = "mkdir -p $out";
            }
          );
        };

        devShells.default = pkgs.mkShell {
          inputsFrom = [ adsb-cli ];
          packages = [
            rustToolchain
            pkgs.rust-analyzer
            pkgs.cargo-outdated
            pkgs.cargo-machete
          ];
        };
      }
    );
}
