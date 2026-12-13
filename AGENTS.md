# AGENTS.md

## What this repo is

Qernel is a custom Linux kernel configuration-and-build project for
Qompass AI: one source of truth for kernel configuration, serving GPU
compute fleets and laptops migrated to Linux (NixOS or Linux Mint).

It is not a patch-carrying kernel fork. It is a thin, auditable layer
over the upstream kernel:

- Composable config fragments in `config/` — small, commented deltas
  from the architecture defconfig, merged per target.
- A merge-and-audit tool, `tools/qernel-config`, which builds a target
  `.config` and fails by name if any requested symbol did not take.
  Qernel fails closed rather than silently producing a different
  config than the one requested.
- Two artefact paths from one config: a Nix flake (the build of
  record, for NixOS targets) and upstream `.deb` packaging
  (`make bindeb-pkg`, for Mint targets).
- An NVIDIA strategy: open kernel modules by default on Turing and
  newer, config suited to CUDA/PTX workloads, and a Secure Boot
  signing design that keeps Secure Boot on for migrated work laptops.

## Layout

- `config/` — config fragments.
- `tools/` — `tools/qernel-config`, the merge-and-audit tool.
- `DESIGN.md` — architecture and reasoning.
- `PLAN.md`, `ROADMAP.md` — plan and phased roadmap.
- `flake.nix` — pins the upstream kernel (version + hash) and defines
  the fragment sets per target; fragment order matters (base first,
  rust last, per the flake's comments).

## Targets

| Target | Fragments | For |
|---|---|---|
| `fleet` | base + cuda-compute + fleet | GPU compute hosts |
| `laptop` | base + laptop | migrated work laptops |
| `laptop-gpu` | base + laptop + cuda-compute | GPU laptops |
| `dev` | base + fleet + rust | module development |

## Build / verify (from README.md)

Fetch the pinned upstream kernel (version + hash in `flake.nix`;
README example uses linux-7.3.7), then build the audited config:

```sh
tools/qernel-config linux-7.3.7 out/fleet.config \
    config/base.fragment config/cuda-compute.fragment config/fleet.fragment
make -C linux-7.3.7 O=out/build KCONFIG_CONFIG=$PWD/out/fleet.config -j"$(nproc)"
```

- Never install a test build on the machine you built it on.
- Every build is smoke-tested in QEMU before it is a candidate for
  any real machine.

## Conventions

- A pinned-kernel bump changes version and hash together, followed by
  fragment re-merge, audit, and a QEMU smoke test (per `flake.nix`).
- See `ROADMAP.md` for what is built and what is next, and
  `.agents/memory/` if present for current work state; no memory or
  skills directory is shown in this repo's root listing, so check
  before assuming one exists.
