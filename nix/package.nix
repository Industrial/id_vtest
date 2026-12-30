# The vtest binary, built from Cargo.lock alone: no generated Cargo.nix,
# so a dependency bump (equilibrium's, or anyone's) needs no regeneration step.
{
  lib,
  rustPlatform,
  git,
}: let
  manifest = (lib.importTOML ../Cargo.toml).package;
in
  rustPlatform.buildRustPackage {
    pname = manifest.name;
    inherit (manifest) version;
    src = lib.fileset.toSource {
      root = ../.;
      fileset = lib.fileset.unions [../Cargo.toml ../Cargo.lock ../build.rs ../src ../tests];
    };
    cargoLock.lockFile = ../Cargo.lock;
    # The tests are the Voltaic `test` blocks and the binary itself (tests/vlt/cli.vlt).
    doCheck = true;
    # tests/vlt/cli.vlt builds a cargo workspace in a fresh git repository.
    nativeCheckInputs = [git];
    meta = {
      inherit (manifest) description;
      homepage = manifest.repository;
      license = lib.licenses.mit;
      platforms = lib.platforms.unix;
      mainProgram = "vtest";
    };
  }
