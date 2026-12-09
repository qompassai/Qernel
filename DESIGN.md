# Qernel — Design

*Founding design, 2026-12-03. Status: adopted as the project's starting
architecture by the founding commission; individual determinations are
revisable by later, evidence-backed amendments recorded in this file's
own history.*

## 1. Purpose

Qernel is a custom Linux kernel configuration-and-build project: one
source of truth for kernel configuration that serves three consumers:

1. **Qompass AI / NTRanch fleet hosts** — GPU compute machines running
   CUDA/PTX workloads, Rust tooling, and Mojo/MAX workloads.
2. **Work laptop migrations** — laptops migrated to Linux (NixOS or
   Linux Mint) for professional use, where the kernel must be boring in
   the best sense: hardware just works, Secure Boot stays on, updates
   are routine.
3. **Estate-authored kernel modules** — a home for modules the estate
   writes for its own use cases, starting with one Rust proving module.

Qernel is **not** a kernel fork in the patch-carrying sense. It is a
thin, auditable layer — composable configuration fragments, a merge
and audit tool, packaging for two distribution families, and (later)
a small set of estate modules — over the upstream kernel.

## 2. Landscape census (2026-12-03, primary sources)

### 2.1 Upstream kernel

From kernel.org `releases.json`, 2026-12-03:

| Stream | Version |
|---|---|
| Mainline | 7.4-rc5 (2026-11-29) |
| Stable | **7.3.7** (2026-11-30) |
| Longterm | 6.18.66, 6.12.120, 6.6.163, 6.1.193, 5.15.227, 5.10.276 |

### 2.2 Rust for Linux

- Rust entered mainline in 6.1 (2022) as an experiment. At the
  December 2025 Kernel Maintainers Summit the experiment was declared
  concluded; the "experimental" label came off with Linux 7.0
  (April 2026). Rust is a permanent second core language.
- In-tree Rust users of record include: the Android Binder driver
  (Rust rewrite merged alongside the C original in 6.18; in production
  on Android 16 devices), the `rnull` null-block driver, network PHY
  drivers (AMCC QT2025, ASIX), the DRM panic QR-code generator, the
  **Nova** driver (Rust, GSP-based, for newer NVIDIA GPUs — under
  active construction, not yet a general-user replacement for the
  NVIDIA driver), and **Tyr** (Arm Mali). The abstraction surface
  (page tables, GPUVM, shared memory, NVMe, cpufreq, PWM) grows each
  release.
- Rust remains opt-in: `CONFIG_RUST=y` plus a version-matched `rustc`
  and `bindgen`. Kernel documentation pins acceptable toolchain
  versions per release; mixed-toolchain configurations are still
  maturing. Rust is **not** built by default.

### 2.3 NVIDIA driver strategy

- Since the 515 series NVIDIA ships two kernel-module flavours:
  **proprietary** (the historical modules) and **open** (source
  published at `NVIDIA/open-gpu-kernel-modules`, dual MIT/GPLv2).
  Since the **560 series the open flavour is the default and NVIDIA's
  recommended installation** for supported GPUs. Latest open-module
  release at census time: **620.85.02** (2026-12-02); the estate fleet
  host currently runs the 620 series.
- Architecture support: open modules require **Turing or newer**
  (they depend on the GPU System Processor). **Blackwell and newer
  are open-only.** Maxwell/Pascal/Volta require the proprietary
  modules (580 is the last branch line supporting them).
- The user-space stack (CUDA libraries, `libcuda`, PTX JIT) is
  **identical for both flavours** — only the kernel modules differ.
  CUDA does not work on the in-tree `nouveau` driver; a CUDA target
  needs NVIDIA's modules, one flavour or the other, never both.
- Features such as HMM and DMABUF-based CUDA paths require the open
  flavour.
- Both flavours are out-of-tree relative to mainline: on a custom
  kernel they are built per-kernel (DKMS or Nix) and, under Secure
  Boot, must be signed by a key the firmware trusts (see §8).
- The in-tree Rust **Nova** driver is the long-term open future for
  NVIDIA GPUs but is explicitly not ready for general use and does
  not serve CUDA today. Qernel tracks it; Qernel does not depend on
  it.

### 2.4 Mojo / MAX platform needs

Stated plainly: **Mojo and MAX need almost nothing from the kernel.**
Mojo compiles ahead-of-time; MAX GPU execution goes through the
vendor user-space stack — for NVIDIA targets that means `libcuda`
and the driver's PTX JIT, i.e. exactly the NVIDIA user-space stack of
§2.3. Kernel-level relevance is limited to: a working NVIDIA driver
(open flavour preferred, per §2.3), transparent huge pages available
for large tensor allocations, and an IOMMU configuration that does
not block GPUDirect-style paths on fleet hosts. There is no Mojo
kernel patch, and Qernel will not invent one. Mojo appears in this
design as a *workload the configuration must not break*, verified by
the compute fragment's choices, not as a kernel feature.

### 2.5 Distribution packaging

- **NixOS**: kernels are first-class. A custom kernel is a package:
  `linuxPackages` built from a kernel derivation whose configuration
  comes from a config file or structured extra config
  (`boot.kernelPackages`, `kernelPatches` with
  `extraStructuredConfig`, or `manualConfig` with a merged config
  file). Out-of-tree modules that NixOS packages — including
  NVIDIA's, via `hardware.nvidia` and
  `config.boot.kernelPackages.nvidiaPackages` — are built *against
  the configured kernel automatically*. This makes NixOS the natural
  reproducible-build target: the flake *is* the kernel definition.
  Secure Boot on NixOS is served by lanzaboote with a machine-owner
  key.
- **Mint / Ubuntu (.deb)**: upstream `make bindeb-pkg` produces
  `linux-image` / `linux-headers` .deb packages from any kernel tree
  — the supported route for a custom kernel on a .deb system.
  Ubuntu's own pre-signed NVIDIA module packages
  (`linux-modules-nvidia-*`) are bound to Ubuntu's kernels and do
  **not** apply to a custom kernel; on Mint the NVIDIA modules come
  from DKMS (`nvidia-open` / driver packages), which rebuilds per
  kernel and signs with the DKMS MOK key when one is configured
  (§8).

## 3. Base determination

**Determination: upstream kernel.org stable + estate config
fragments. Not a fork of a distribution kernel tree.**

| | Upstream + fragments (adopted) | Distro-tree fork (rejected) |
|---|---|---|
| What we carry | Config fragments + tooling only; zero patches at founding | The distro's full patch queue plus our deltas |
| Update mechanics | Point-release bumps are a tarball swap + fragment re-merge; drift surfaces as merge-audit warnings | Every upstream point release must be reconciled against the distro patch queue — the distro already does this work, and we would duplicate it badly |
| Serves NixOS | Yes — NixOS consumes upstream kernels natively | No — NixOS would need the patches re-expressed anyway |
| Serves Mint | Yes — `bindeb-pkg` from the same tree | Partially — Ubuntu's tree is closest to Mint, but its flavour system (generic/hwe/lowlatency) is machinery we don't need |
| Auditability | The entire estate delta fits in a code review | The delta is buried in thousands of distro commits |
| Cost | We own config drift and the (small) risk that a needed laptop quirk fix lives only in a distro queue | Permanent rebase labour; two distro trees (NixOS consumes neither) |

The one real loss is distribution quirk patches. Mitigation: if a
concrete laptop quirk is ever traced to a distro patch, that patch is
adopted individually, by name, in a `patches/` directory with its
provenance recorded — patches are admitted one at a time, never by
wholesale tree adoption.

**Base version at founding: linux 7.3.7 (stable).**

*Point-release note (2026-12-09, ruling A-1): the pin moves to
linux **7.3.8** (stable, 2026-12-06) per the section 7 cadence;
flake.nix carries the version and hash together.* The work-laptop
track may pin the 6.18 longterm series instead once the laptop
hardware matrix exists (see ROADMAP); the fragment architecture is
identical for both, and the choice is per-target, not per-project.

## 4. Config-fragment architecture

One source of truth: `config/` in this repository. A target kernel
config is produced by merging fragments, in a fixed order, onto the
architecture defconfig with the kernel's own
`scripts/kconfig/merge_config.sh`, then auditing the result
(§4.2). Fragments compose; no fragment edits another's file.

```
config/
  base.fragment          identity + estate-wide defaults (all targets)
  laptop.fragment        power, input, wireless, TPM — migration laptops
  cuda-compute.fragment  NVIDIA-serving kernel side — fleet + GPU laptops
  rust.fragment          CONFIG_RUST + Rust samples (toolchains permitting)
  fleet.fragment         virtualisation, filesystems, consoles — fleet hosts
```

Merge order: `base` → target fragment(s) → `rust` (when enabled).
Targets of record:

| Target | Fragments | Consumers |
|---|---|---|
| `fleet` | base + cuda-compute + fleet | Qompass/NTRanch GPU hosts |
| `laptop` | base + laptop | Mint/NixOS migration laptops |
| `laptop-gpu` | base + laptop + cuda-compute | GPU laptops, both fleets |
| `dev` | base + fleet + rust | module development, CI |

### 4.1 Fragment discipline

- A fragment line exists only with a reason, stated in a comment in
  the fragment file.
- Fragments express *deltas from defconfig*, not full configs. A
  symbol defconfig already sets correctly is not restated.
- No fragment may set a symbol another fragment sets differently;
  conflicts are design errors, resolved in this document, not by
  merge order.

### 4.2 Merge + audit tooling

`tools/qernel-config` merges fragments and then **audits**: every
symbol a fragment requests is checked against the final `.config`,
and any symbol that did not take (unknown symbol, unmet dependency,
value overridden) fails the run by name. A config that silently
isn't the config you asked for is the classic custom-kernel failure
mode; the audit exists so Qernel fails closed instead. The tool is
usable two ways, per estate practice: directly from the command line
by a human, and from the Nix flake / CI with identical semantics.

## 5. NVIDIA strategy determination

1. **Open kernel modules are the Qernel default** (Turing+), pinned
   per target to a driver branch, never floating. Proprietary modules
   are a named per-target exception for pre-Turing hardware only.
2. Qernel itself ships **no NVIDIA code**. The kernel config's job is
   to be a good host: modules enabled, `nouveau` excluded on CUDA
   targets (config + modprobe blacklist in the target's deployment
   layer, not in this repo's kernel), MMU notifier and IOMMU defaults
   that the open modules and CUDA expect, transparent huge pages
   available.
3. Module delivery is per-distribution: Nix builds the modules
   against the Qernel kernel as part of the system closure; Mint
   uses DKMS with MOK signing (§8).
4. A separate estate commission (fork + use-case battery of an
   NVIDIA-driver-related tool, in flight at founding) may produce
   findings that change how the estate *tests* driver behaviour
   across the fleet. Its results are **pending** and are not
   prejudged here; if they land, they enter this design as a dated
   amendment, not as a silent edit.
5. Nova (in-tree, Rust) is tracked per release in the cadence review
   (§7). The day Nova serves CUDA on fleet hardware, this section is
   rewritten; until then it is a watch item, not a dependency.

## 6. Rust story

- `rust.fragment` enables `CONFIG_RUST` and the in-tree Rust sample
  drivers as modules on the `dev` target, giving the estate a
  known-good Rust kernel build before any estate code exists.
- **The proving case (scoped here, built by a later lane):** one
  estate-authored Rust module — a character device exposing fleet
  telemetry the estate already collects in user space (host/GPU
  inventory and health counters) as a read-only `/dev/qernel-telemetry`
  — chosen because it is small, read-only (a bug cannot corrupt
  anything), useful on every fleet host, and exercises the real
  Rust-for-Linux abstractions (registration, file operations, error
  types) end to end. Success criteria, build gates, and the
  admission battery are that lane's to define against this scope.
- Toolchain discipline: the Rust toolchain version is pinned per
  kernel release in the flake (kernel documentation states the
  supported `rustc`/`bindgen` window); a toolchain outside the window
  is a build refusal, not a warning.

## 7. Build system and cadence

- **The Nix flake is the build of record.** It pins the kernel
  tarball by hash, merges fragments via `tools/qernel-config`, and
  produces the NixOS kernel package set. The same merged `.config`
  feeds the **Mint path**: `make bindeb-pkg` in a pinned container /
  VM builder, producing versioned .deb artefacts. One config source,
  two artefacts, no drift between them by construction.
- Artefacts are never built on the machine they will run on first;
  every build is smoke-tested in QEMU (boots to userspace on the
  serial console) before it is a candidate for any real machine.
- **Cadence:** stable point releases are adopted as they land
  (fragment re-merge + audit + QEMU smoke is the whole cost — that
  cheapness is the point of §3). New stable series are evaluated at
  .2. Longterm-track targets (work laptops, once pinned) follow
  longterm point releases on the same mechanics. Security releases
  jump the queue.

## 8. Signing and Secure Boot (design level)

Migrated work laptops keep Secure Boot **on**. The design:

- The estate holds one **machine-owner key (MOK)** per deployment
  class (work laptops; fleet hosts), generated and stored under the
  estate's existing secret-handling rules — private keys never enter
  this repository.
- Kernel modules built for a Qernel kernel (including NVIDIA's, via
  DKMS on Mint or the Nix closure on NixOS) are signed with the
  class MOK; the kernel is built with module-signature verification
  in warn-not-force mode during migration (`CONFIG_MODULE_SIG=y`
  without `FORCE`), so an unsigned module is a loud log event, not a
  bricked laptop. Force mode is a later, per-class decision.
- The kernel image itself is signed for Secure Boot with the same
  MOK (sbsign / lanzaboote on NixOS; shim + `mokutil --import`
  enrolment on Mint, performed by the human doing the migration —
  MOK enrolment requires physical presence at first boot by design,
  and that is a feature).
- Key rotation and revocation procedures are a named remainder
  (ROADMAP), to be written before the first work-laptop deployment,
  not after.

## 9. What Qernel is not

- Not a patch-carrying fork; not a new distribution.
- Not a home for NVIDIA code, Mojo code, or any third-party driver
  source. Qernel configures and (later) authors its own modules; it
  does not redistribute vendor trees.
- Not a laptop deployment tool: imaging, enrolment, and user-data
  migration are separate concerns that *consume* Qernel artefacts.

## 10. Mesa expectation checklist — standing audit expectations

Adopted from the Mesa study (§3.2, candidate #6 in §5) by the
Owner 2026-12-03 12:28 PT (class (a) adopt as-is, configuration not
code — no Mesa artefact enters Qernel's tree); the fourth line was
added by the Owner's ruling 2026-12-03 12:36 PT. The merge-audit
(§4.2) carries these lines as standing expectations; a Qernel
configuration that violates one fails the audit on that line.

1. **The DRM/dma-buf/userspace contract stays in.** DRM/KMS core,
   dma-buf, and sync_file are required by every Mesa driver and by
   GBM/EGL/Wayland compositors. No Qernel fragment trims DRM on
   "compute-only" grounds: doing so breaks the desktop on the same
   host and every Mesa path with it.
2. **The nouveau-blacklist audit line.** Enabling nouveau on a
   fleet GPU host is a conflict, not an option: a nouveau bind
   silently removes the GPU from CUDA and from nvdriver's test
   surface. Module-blacklisting discipline is an audit item — a
   nouveau bind on a fleet GPU host fails the audit by name.
3. **The Nova toolchain note — do not pin the Rust toolchain window
   shut.** Nova, the in-kernel Rust NVIDIA driver (DESIGN.md §2.2),
   is being built as nouveau's successor; whether a Qernel kernel
   could carry Nova later is decided by Qernel's Rust toolchain
   pinning (`CONFIG_RUST`, the per-release rustc/bindgen window).
   No action now; the window is not to be accidentally pinned shut.
4. **The non-NVIDIA host graphics stack of record.** On a future
   non-NVIDIA fleet host (the named case: an Intel-iGPU work
   laptop), ANV + iris + Mesa EGL/GBM is the graphics stack of
   record, and Qernel's laptop fragment should say so explicitly.
   (STUDY.md §3.2's fourth bullet; added to this checklist by the
   Owner's ruling 2026-12-03 12:36 PT, completing candidate #6
   against its source.)
