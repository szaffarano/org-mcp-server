{
  description = "OrgMode MCP Server";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    openspec-nixpkgs.url = "github:nixos/nixpkgs/23bf3288d87fd6d46b0f2ef6e7050b770839f5d6";
    flake-parts.url = "github:hercules-ci/flake-parts";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    git-hooks-nix = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = inputs @ {
    flake-parts,
    nixpkgs,
    rust-overlay,
    git-hooks-nix,
    treefmt-nix,
    ...
  }:
    flake-parts.lib.mkFlake {inherit inputs;} {
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];

      imports = [
        git-hooks-nix.flakeModule
        treefmt-nix.flakeModule
      ];

      perSystem = {
        self',
        config,
        pkgs,
        system,
        ...
      }: let
        overlays = [(import rust-overlay)];
        pkgsWithOverlay = import nixpkgs {
          inherit system overlays;
        };

        inherit (builtins.fromTOML (builtins.readFile ./rust-toolchain.toml)) toolchain;
        rustToolchain = pkgsWithOverlay.rust-bin.fromRustupToolchain (toolchain
          // {
            components =
              toolchain.components
              ++ [
                "rust-src"
                "rust-analyzer"
                "llvm-tools-preview"
              ];
          });

        rustPlatform = pkgsWithOverlay.makeRustPlatform {
          cargo = rustToolchain;
          rustc = rustToolchain;
        };
      in {
        packages = {
          default = self'.packages.org-mcp;
          org-mcp = rustPlatform.buildRustPackage rec {
            pname = "org-mcp-server";
            version = let
              cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
            in
              cargoToml.workspace.package.version;

            src = pkgs.lib.cleanSource ./.;
            cargoLock = {
              lockFile = ./Cargo.lock;
            };

            nativeBuildInputs = [];
            buildInputs = [];
            env.TZDIR = "${pkgs.tzdata}/share/zoneinfo";
            meta = with pkgs.lib; {
              description = "OrgMode MCP Server Full";
              homepage = "https://github.com/szaffarano/org-mcp-server";
              license = licenses.mit;
              maintainers = [];
            };
          };
        };
        pre-commit = {
          check.enable = true;
          settings = {
            hooks = {
              alejandra.enable = true;
              rustfmt = {
                enable = true;
                packageOverrides = {
                  cargo = rustToolchain;
                  rustfmt = rustToolchain;
                };
              };
              deadnix.enable = true;
              statix.enable = true;
            };
          };
        };
        treefmt = {
          projectRootFile = "flake.nix";
          programs = {
            alejandra.enable = true;
            deadnix.enable = true;
            rustfmt = {
              enable = true;
              package = rustToolchain;
            };
            statix.enable = true;
            jsonfmt.enable = true;
            mdformat.enable = true;
            shfmt.enable = true;
            toml-sort.enable = true;
            yamlfmt.enable = true;
          };
          settings = {
            on-unmatched = "info";
            excludes = [
              "Cargo.toml"
              "*.conf"
              "*.css"
              "flake.lock"
              "*.ini"
              "*.pub"
            ];
          };
          settings.formatter.shfmt = {
            includes = [
              "*.sh"
            ];
          };
        };

        devShells = {
          default = pkgsWithOverlay.mkShell {
            shellHook = ''
              ${config.pre-commit.installationScript}
            '';
            inherit (self'.checks) pre-commit;
            packages = with pkgsWithOverlay; [
              cargo-bloat
              cargo-deny
              cargo-edit
              cargo-llvm-cov
              cargo-machete
              cargo-nextest
              cargo-outdated
              cargo-semver-checks
              cargo-udeps
              cargo-watch
              curl
              git
              jq
              just
              inputs.openspec-nixpkgs.legacyPackages.${system}.openspec
              pkgs.alejandra
              pkgs.deadnix
              pkgs.statix
              release-plz
              rustToolchain
            ];

            env = {
              RUST_BACKTRACE = "1";
            };
          };
        };
      };
    };
}
