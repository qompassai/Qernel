# Qernel — Roadmap

## Phase 0 — Founding (2026-12-03, this repository)

- [x] Landscape census and base determination (upstream stable +
  fragments) — `DESIGN.md`
- [x] Fragment architecture with merge + audit tooling
- [x] Base fragment populated; first build smoke in QEMU
- [x] NVIDIA strategy: open modules default, per-target pinning

## Phase 1 — Targets become real

- [ ] **Laptop hardware matrix**: enumerate the actual migration
  laptops (vendor, model, Wi-Fi/BT, GPU, TPM, Secure Boot state) and
  grow `laptop.fragment` only from that evidence.
- [ ] **Per-target fragment completion**: `cuda-compute`, `laptop`,
  and `fleet` fragments validated per target (merge + audit + QEMU
  boot each), not just in the founding smoke combination.
- [ ] **Mint .deb packaging lane**: `bindeb-pkg` artefacts built in a
  pinned builder, installed in a disposable Mint VM, NVIDIA DKMS +
  MOK flow exercised end to end.
- [ ] **NixOS validation**: flake kernel package built and booted in
  a NixOS VM; `hardware.nvidia` closure against the Qernel kernel
  verified.
- [ ] **Longterm track decision**: 6.18 longterm vs 7.3 stable as
  the work-laptop default, decided from the hardware matrix.

## Phase 2 — Estate modules

- [ ] **Rust proving module**: `qernel-telemetry` character device
  per `DESIGN.md` §6 — build gates, admission battery, fleet trial.
- [ ] **kTLS module enablement**: `CONFIG_TLS=m` per `DESIGN.md`
  §11 — gated on the pinned kernel reaching the CVE-2026-145930
  fixed point release for its series (7.3.9 on the 7.3 track; the
  founding pin 7.3.7 is inside the affected range). The fragment
  line and its two audit expectations land with that pin bump.
- [ ] Rust fragment promoted from `dev` to a fleet option once the
  proving module has run a full release cycle.
- [ ] Module signing in force mode evaluated per deployment class
  (`DESIGN.md` §8).
- [ ] **Lane 2 — GPU kernels crate**: cuda-oxide kernels in-repo
  per `PLAN.md` Lane 2 — rig + first kernel, then the finishing-op
  set; PTX manifest + content gates + launch validation; parity
  vs the incumbent ffmpeg finishing ops.
- [ ] **Lane 3 — sched_ext evaluation**: evidence production
  against the pre-registered adoption bar (`PLAN.md` Lane 3); the
  fragment change lands only on that evidence.
- [ ] **Lane 4 — Mojo device-code set**: the Mojo workload set as
  user-space device code per `PLAN.md` Lane 4.
- [ ] **Lane 5 — rose kernels**: evidence-gated placeholder per
  `PLAN.md` Lane 5; no work commissioned until its evidence gate
  opens.

## Phase 3 — Operations

- [ ] MOK rotation and revocation procedures (required before the
  first work-laptop deployment).
- [ ] Driver-battery findings intake: the estate's NVIDIA driver
  use-case battery (separate commission) reports into `DESIGN.md`
  §5 as a dated amendment.
- [ ] Nova driver watch: per-release note in the cadence review;
  CUDA-on-Nova re-evaluated each stable series.
- [ ] Update automation: point-release detection, fragment re-merge,
  audit, QEMU smoke — proposed as a scheduled job, human-approved
  landings only.
