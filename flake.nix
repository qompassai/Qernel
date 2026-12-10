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
      kernelVersion = "7.3.8";
      kernelSrc = pkgs.fetchurl {
        url = "mirror://kernel/linux/kernel/v${nixpkgs.lib.versions.major kernelVersion}.x/linux-${kernelVersion}.tar.xz";
        sha256 = "92e118f37ec9971bb20f91144cc5907fac4af7899f60109681ce2462e0e22eec";
      };

      # Library directories of the packages the dev shell's host
      # tools link against (census of record at the 2026-12-10
      # gate: objtool, extract-cert, sign-file). Consumed by the
      # dev shell's HOSTLDFLAGS RUNPATH cure below.
      hostToolLibPath = nixpkgs.lib.makeLibraryPath (with pkgs; [
        glibc openssl elfutils xxhash zlib zstd binutils-unwrapped
      ]);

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
            # The Rust toolchain is present for every target: kconfig
            # evaluates CONFIG_RUST's availability check while merging
            # (scripts/rust_is_available.sh), so a rust-bearing
            # fragment set cannot audit green without it.
            nativeBuildInputs = with pkgs; [
              bash gnumake gcc flex bison perl python3
              rustc rust-bindgen llvmPackages_23.clang-unwrapped llvmPackages_23.libclang
            ];
            LIBCLANG_PATH = "${pkgs.llvmPackages_23.libclang.lib}/lib";
            RUST_LIB_SRC = "${pkgs.rustPlatform.rustLibSrc}";
          } ''
          cp -r ${kernelSrc} src.tar.xz
          mkdir src && tar -xf src.tar.xz -C src --strip-components=1
          chmod -R u+w src
          # Invoked through bash explicitly: the tool's
          # /usr/bin/env shebang has no interpreter to find
          # inside the build sandbox.
          ${pkgs.bash}/bin/bash ${self}/tools/qernel-config src $out \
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

      # The toolchain of record for Qernel work (Owner steering
      # 2026-12-09: bindgen and every other build tool come from this
      # flake, never from ad-hoc installs on a fleet host). Versions
      # are pinned by flake.lock's nixpkgs; the kernel's own floors
      # for 7.3.y (scripts/min-tool-version.sh: rustc >= 1.85.0,
      # bindgen >= 0.71.1, LLVM >= 17.0.1) are checked by
      # `make rustavailable` inside this shell.
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          # C / LLVM build path (dev target builds LLVM=1). The
          # compiler is the UNWRAPPED clang of the llvmPackages_23
          # set: nixpkgs' cc-wrapper clang cannot take the kernel's
          # --target / -Werror flags (proven at Lane 0's first build
          # attempt), and 23.1.5 is the set bindgen's libclang
          # already matches, so compiler and libclang stay aligned.
          llvmPackages_23.clang-unwrapped
          llvmPackages_23.lld
          llvmPackages_23.llvm
          gnumake
          gcc
          flex
          bison
          perl
          python3
          bc
          pahole
          openssl
          elfutils
          # Library packages host tools link against but the
          # shell did not ship (objtool: xxhash, zstd) — without
          # them the feature probes and links fell back to the
          # host's /usr/include and /usr/lib (diagnosis
          # 2026-12-10, RECORD.md host-tool library search path).
          xxhash
          zstd
          pkg-config
          xz
          cpio
          gawk
          diffutils
          gnugrep
          gnused
          findutils
          # Rust toolchain: rustc + bindgen (with libclang for bindgen).
          rustc
          rust-bindgen
          # Lane 1's build gates (PLAN.md Lane 1 gate 1) run
          # CLIPPY=1 and a rustfmt check on the module. Without
          # these packages the shell resolves clippy-driver and
          # rustfmt from the HOST's /usr/bin - a different rustc
          # vintage than the shell's pinned rustc, and clippy is
          # a rustc driver, so the pair must come from the same
          # nixpkgs pin as rustc itself (Owner steering
          # 2026-12-09: the flake provides anything else needed).
          clippy
          rustfmt
          llvmPackages_23.libclang
          # QEMU boot smoke.
          qemu
        ];

        # bindgen locates libclang through this variable.
        LIBCLANG_PATH = "${pkgs.llvmPackages_23.libclang.lib}/lib";

        # The kernel availability script
        # (scripts/rust_is_available.sh) looks for the Rust
        # library source under the rustc sysroot; nixpkgs
        # provides it as a separate derivation, pointed to here.
        RUST_LIB_SRC = "${pkgs.rustPlatform.rustLibSrc}";

        # The boot smoke's initramfs shell. Deliberately NOT a
        # shell package: busybox applets on PATH shadow the GNU
        # tools the kernel build expects (awk/diff), so the
        # binary is referenced by path only.
        QERNEL_BUSYBOX = "${pkgs.pkgsStatic.busybox}/bin/busybox";

        # Host-tool dynamic linker (diagnosis 2026-12-09, RECORD.md
        # "Lane 0 gate segfault - reproduction-first diagnosis").
        # This shell's clang is UNWRAPPED: nothing injects
        # --dynamic-linker into link lines (nixpkgs' cc-wrapper
        # normally does), and LLD - unlike GNU ld - supplies no
        # default, so every dynamically-linked host executable the
        # shell links with lld came out with no PT_INTERP segment
        # and segfaulted at its first GOT/PLT call (fixdep,
        # make Error 139 at the Lane 0 gate). Supply the shell's
        # glibc loader to HOST links only. The kernel Makefile
        # composes KBUILD_HOSTLDFLAGS from HOSTLDFLAGS
        # (KBUILD_HOSTLDFLAGS := $(HOST_LFS_LDFLAGS)
        # $(HOSTLDFLAGS); a makefile assignment overrides an
        # environment variable of the same name), so HOSTLDFLAGS
        # is the conduit; KBUILD_HOSTLDFLAGS is set as well for
        # any direct reader of the environment. Freestanding
        # target links (vmlinux, modules) take neither variable
        # and are untouched.
        #
        # The -Wl,-rpath half of the value below is the
        # library-search-path cure (diagnosis 2026-12-10,
        # RECORD.md "Diagnosis + cure - Qernel host-tool library
        # search path"). The PT_INTERP this cure supplies names
        # the nix glibc loader, and that loader - unlike the
        # host's - searches neither /usr/lib nor the host
        # ld.so.cache: only the binary's RUNPATH, LD_LIBRARY_PATH
        # (empty in this shell), and its own lib dir. Link-time
        # resolution succeeds regardless (pkg-config -L for the
        # libraries the shell ships; the linker's host fallback
        # paths for the rest), so host tools build cleanly and
        # then fail to START when kbuild runs them (make Error
        # 127): objtool (libxxhash.so.0, libsframe.so.3,
        # libz.so.1, libzstd.so.1), extract-cert and sign-file
        # (libcrypto.so.3) - every one present in the store.
        # Baking the store library directories of the full
        # host-tool library census (hostToolLibPath) into every
        # host link's RUNPATH closes the runtime side in the
        # binaries themselves; supplying the same directories
        # via LD_LIBRARY_PATH makes the failing tools run (the
        # diagnosis's predictive test), but an environment
        # variable is exactly what a build system is free to
        # scrub, so the durable form is the RUNPATH. Host links
        # only, same conduit as the dynamic linker above.
        HOSTLDFLAGS = "-Wl,--dynamic-linker=${pkgs.glibc}/lib/ld-linux-x86-64.so.2 -Wl,-rpath,${hostToolLibPath}";
        KBUILD_HOSTLDFLAGS = "-Wl,--dynamic-linker=${pkgs.glibc}/lib/ld-linux-x86-64.so.2 -Wl,-rpath,${hostToolLibPath}";

        # Bindgen unused-argument demotion (diagnosis 2026-12-09/10,
        # RECORD.md "Gate bindgen failure - reproduction-first
        # diagnosis"). rust/Makefile's CONFIG_CC_IS_CLANG branch
        # hands bindgen the full c_flags unfiltered, including
        # -nostdinc plus the -Werror and
        # -Werror=unused-command-line-argument the kernel itself
        # sets. bindgen drives libclang in a parse-only job; that
        # job reports -nostdinc's -nostdlibinc component as an
        # unused command-line argument (a warning-class
        # diagnostic, emitted even for a trivial header), the
        # -Werror flags promote it to an error, and bindgen
        # treats any error-severity diagnostic as fatal - all
        # three bindgen targets failed at the gate. A real compile
        # job consumes -nostdinc silently (proven in the
        # diagnosis), so the diagnostic is spurious for the parse
        # job only. KCFLAGS is kbuild's documented user-append
        # channel into KBUILD_CFLAGS, hence into c_flags and the
        # bindgen invocation; demoting this one diagnostic class
        # there lets the parse succeed, and the generated
        # bindings are byte-identical to the flag-removed control
        # (diagnosis E1==E3). The warning still prints wherever
        # the diagnostic genuinely fires in a compile job.
        KCFLAGS = "-Wno-unused-command-line-argument";
      };
    };
}
