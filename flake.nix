{
  description = "Qernel — custom Linux kernel for Qompass AI / NTRanch fleets and Linux laptop migrations";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };

      # Pinned upstream kernel (DESIGN.md §3). Bump = version + hash
      # together, followed by fragment re-merge + audit + QEMU smoke.
      kernelVersion = "7.3.7";
      kernelSrc = pkgs.fetchurl {
        url = "mirror://kernel/linux/kernel/v${nixpkgs.lib.versions.major kernelVersion}.x/linux-${kernelVersion}.tar.xz";
        sha256 = "c4cbb90c12f90d59e49320b9ab0b5e7b7de0c15dd56ede5bc0c81ba16b30e59d";
      };

      # Fragment sets per target (DESIGN.md §4). Order matters:
      # base first, rust last.
      targets = {
        fleet = [ "base" "cuda-compute" "fleet" ];
        laptop = [ "base" "laptop" ];
        laptop-gpu = [ "base" "laptop" "cuda-compute" ];
        dev = [ "base" "fleet" "rust" ];
      };

      # The audited .config for a target: unpack the pinned source,
      # merge fragments with the project's own tool, fail the build
      # if the audit fails. This derivation is the single config
      # artefact both the Nix kernel package and the Mint .deb path
      # consume (DESIGN.md §7).
      mergedConfig = target: fragments:
        pkgs.runCommand "qernel-${target}.config"
          {
            nativeBuildInputs = with pkgs; [ gnumake gcc flex bison perl python3 ];
          } ''
          cp -r ${kernelSrc} src.tar.xz
          mkdir src && tar -xf src.tar.xz -C src --strip-components=1
          chmod -R u+w src
          ${self}/tools/qernel-config src $out \
            ${nixpkgs.lib.concatMapStringsSep " " (f: "${self}/config/${f}.fragment") fragments}
        '';

      # The NixOS kernel package for a target, built from the audited
      # config. (The .deb path consumes the same .config via
      # `make bindeb-pkg`; see ROADMAP Phase 1.)
      kernelPackage = target: fragments:
        pkgs.linuxManualConfig {
          version = kernelVersion;
          src = kernelSrc;
          configfile = mergedConfig target fragments;
          allowImportFromDerivation = true;
        };
    in
    {
      packages.${system} =
        (nixpkgs.lib.mapAttrs'
          (target: fragments:
            nixpkgs.lib.nameValuePair "${target}-config" (mergedConfig target fragments))
          targets)
        // (nixpkgs.lib.mapAttrs'
          (target: fragments:
            nixpkgs.lib.nameValuePair target (kernelPackage target fragments))
          targets)
        // { default = kernelPackage "fleet" targets.fleet; };
    };
}
