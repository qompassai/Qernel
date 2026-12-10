# qernel-telemetry

Read-only Rust kernel module (PLAN Lane 1, the estate's Rust
proving case). Registers `/dev/qernel-telemetry` (misc device,
mode 0444); reading it returns a versioned text snapshot
(`qernel-telemetry/1`) of host health counters (uptime, load
averages, per-CPU idle/iowait, memory) and PCI-level NVIDIA GPU
inventory. It implements read and nothing else: its
file-operations table contains only open/read/llseek/release.

## Licence note (PLAN amendment A-2, ruled 2026-12-09)

The module declares `MODULE_LICENSE("GPL")`. That declaration is
kernel-forced: a Rust kernel module builds on the kernel's
GPL-2.0 Rust abstractions and GPL-only exports, and any other
declaration would taint the module and lose symbol access. The
Qernel project's Apache-2.0 licence governs this work outside
the kernel symbol rules; the declaration records the kernel's
constraint, not a relicensing of the project.

## Scope notes (PLAN amendment A-3, ruled 2026-12-09)

- GPU *health* counters (utilisation, VRAM, GPU temperature,
  clocks) are out of scope: they are visible only through the
  NVIDIA driver's user-space interface (NVML). The module
  carries host health counters + PCI GPU inventory.
- Thermal zones are reported as `thermal_zones unavailable`:
  the 7.3.8 tree exports no thermal-zone enumeration API to
  loadable modules (`thermal_zone_get_by_id` is not exported),
  so the snapshot states the limitation instead of inventing a
  number.

## Build

Against the Lane-0 dev tree, inside the project flake shell:

    make -C <dev-tree> M=$PWD LLVM=1 modules

Admission is the seven-gate battery in PLAN.md Lane 1, run in
QEMU on the dev target. The module is not installed or loaded
on any real host under this lane.
