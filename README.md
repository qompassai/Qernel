# Qernel

A custom Linux kernel configuration-and-build project for Qompass AI:
one source of truth for kernel configuration, serving GPU compute
fleets and laptops migrated to Linux (NixOS or Linux Mint).

Qernel is not a patch-carrying kernel fork. It is a thin, auditable
layer over the upstream kernel:

- **Composable config fragments** (`config/`) — small, commented
  deltas from the architecture defconfig, merged per target.
- **A merge-and-audit tool** (`tools/qernel-config`) — builds a
  target `.config` and *fails by name* if any requested symbol did
  not take. A config that silently isn't the config you asked for is
  the classic custom-kernel failure mode; Qernel fails closed.
- **Two artefact paths from one config** — a Nix flake (the build of
  record, for NixOS targets) and upstream `.deb` packaging
  (`make bindeb-pkg`, for Mint targets).
- **An NVIDIA strategy** — open kernel modules by default on Turing
  and newer, config that is a good host for CUDA/PTX workloads, and a
  Secure Boot signing design that keeps Secure Boot on for migrated
  work laptops.

## Targets

| Target | Fragments | For |
|---|---|---|
| `fleet` | base + cuda-compute + fleet | GPU compute hosts |
| `lapto`` | base + laptop | migrated work laptops |
| `laptop-gpu` | base + laptop + cuda-compute | GPU laptops |
| `dev` | base + fleet + rust | module development |

## Quick start

```sh
# Fetch the pinned upstream kernel (version + hash in flake.nix)
curl -O https://cdn.kernel.org/pub/linux/kernel/v7.x/linux-7.3.7.tar.xz
tar -xf linux-7.3.7.tar.xz

# Build the audited .config for a target
tools/qernel-config linux-7.3.7 out/fleet.config \
    config/base.fragment config/cuda-compute.fragment config/fleet.fragment

# Build it (never install a test build on the machine you built it on)
make -C linux-7.3.7 O=out/build KCONFIG_CONFIG=$PWD/out/fleet.config -j"$(nproc)"
```

Every build is smoke-tested in QEMU before it is a candidate for any
real machine. See `DESIGN.md` for the architecture and the reasoning
behind it, and `ROADMAP.md` for what is built and what is next.

## Repository layout

```
config/    config fragments — the source of truth
tools/     qernel-config (merge + audit)
DESIGN.md  architecture, determinations, landscape census
ROADMAP.md phases and named remainders
flake.nix  Nix build of record (kernel packages per target)
```

## License

Apache-2.0. See `LICENSE`. Kernel configuration fragments and build
tooling in this repository are original work released under those
terms. This relicensing (from GPL-2.0-only, 2026-12-05) is
prospective: it governs the code from that commit forward and does
not change the terms under which earlier versions were distributed.
