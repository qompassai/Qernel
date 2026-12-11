# Qernel — kernel-module build-out PLAN

*Commissioned by the Owner 2026-12-09 10:43 PT ("commission that
build out" → confirmed: the plan). This plan prices five build lanes
against the founding design; it builds nothing. Sources of record:
`DESIGN.md` (founding design, this workspace), `RECORD.md` (founding
record, incl. §10 repo-DESIGN fold-in), the repo's `ROADMAP.md`, and
the estate's cuda-oxide tooling study + build tranche
(`~/workspace/sam3rs-tooling-study-20261208/STUDY.md`,
`~/workspace/sam3rs-tooling-build-20261208/RECORD.md`). Every
load-bearing fact below was verified firsthand on 2026-12-09; the
verification notes are §1.*

*Proposed repo copy: this file is written to land as `PLAN.md` at
the root of qompassai/Qernel, beside `DESIGN.md` and `ROADMAP.md`.
Landing it (and every repo change this plan implies) is a separate
Owner-approved act — this lane made no repo changes and no pushes.*

---

## 1. Verified state of the world (2026-12-09)

1. **Repo.** Primo mirror `~/.GH/Qompass/Qernel` is clean and its
   HEAD is **`512d366`** — one commit past the founding record's
   last entry: `512d3662` *"licence: relicense Qernel from
   GPL-2.0-only to Apache-2.0"* (2026-12-05, Owner ruling, decision
   walk item 86; LICENSE + README only, prospective). Chain:
   `b1f6013` → `ed1855c` (founding) → `c71f5fc` (DESIGN §10 Mesa
   checklist) → `512d366` (relicense). The relicense is a plan
   input for Lane 1 — see amendment **A-2**.
2. **Kernel version delta.** kernel.org `releases.json`, fetched
   2026-12-09: **stable is now 7.3.8** (released 2026-12-06),
   mainline 7.4-rc6, longterm 6.18.67. The design's base pin
   (DESIGN §3, flake.nix) is **7.3.7** — exactly one point release
   behind. Per DESIGN §7's cadence (point releases adopted as they
   land; cost = re-merge + audit + QEMU smoke) this is a routine
   bump, **not** a design change and not a silent rebase: the plan
   names it as input **A-1** and Lane 0 executes it as its first
   step. All lanes below are priced against **7.3.8**.
3. **Kernel 7.3.y Rust toolchain window** (from the linux-7.3.y
   tree, `scripts/min-tool-version.sh` + `Documentation/rust/
   quick-start.rst`, fetched 2026-12-09): **rustc ≥ 1.85.0**
   (x86_64), **bindgen ≥ 0.71.1**, libclang required (bindgen),
   rust-src component required; `make rustavailable` is the tree's
   own availability gate. Floors are verified; whether a given
   newer rustc passes the tree's full availability check is an
   empirical question Lane 0 answers with that gate, not an
   assumption this plan makes.
4. **Primo toolchain reality.** `bindgen` is **still not installed**
   on primo (checked 2026-12-09) — the same gap the founding record
   named; it is Lane 0's first purchase-free fix. rustup toolchains
   present include **1.100.1** (the estate's kernel-era toolchain)
   and **1.99.1** (the cuda-oxide pin, with the rust-analyzer
   component the Dec 8 lane added). Primo C side: GCC 16.2.1 /
   Clang 23.1.5 (founding record). CUDA toolkit 13 at `/opt/cuda`.
   GPUs: RTX A6000 (sm_86) + RTX 4070 Laptop (sm_89), driver 620
   series.
5. **Founding seat was cleaned.** `~/.local/share/pax/
   qernel-founding-20261203/` no longer exists on primo (pax-dir
   cleanup habit). The staged 7.3.7 tarball and §8 artefacts are
   gone; lanes re-stage what they need (tarball re-fetch is
   hash-pinned in flake.nix, so re-staging is exact).
6. **Fragments read firsthand** (all five, scaffold copies
   blob-identical to the landed tree per `landing-manifest.json`):
   - `rust.fragment` requests exactly `CONFIG_RUST=y`,
     `CONFIG_SAMPLES=y`, `CONFIG_SAMPLE_RUST_MINIMAL=m`,
     `CONFIG_SAMPLE_RUST_PRINT=m` — Lane 1's starting config is
     already written.
   - `cuda-compute.fragment` **already carries** the two choices
     DESIGN §2.4 asks of the kernel side for Mojo/MAX:
     `CONFIG_TRANSPARENT_HUGEPAGE_ALWAYS=y` (THP available,
     always-on on compute targets) and
     `CONFIG_IOMMU_DEFAULT_DMA_LAZY=y` (IOMMU present with the
     throughput invalidation mode; nothing in any fragment
     disables the IOMMU or forces strict DMA). Lane 4's Qernel-side
     check is therefore **complete in this plan: no fragment
     amendment is needed** (see Lane 4).
   - **No fragment mentions `CONFIG_SCHED_CLASS_EXT`** — Lane 3's
     adoption, if evidence ever supports it, is a fragment
     amendment (A-4), not a configuration that already exists.
7. **cuda-oxide artefacts already exist.** The Dec 8 build tranche
   completed all five of its items: a two-workspace scaffold
   template (`cuda-oxide-scaffold/`), a working `check-ptx` gate
   script with fixture and tampered-PTX positive control PASS
   (`check-ptx/`), a PTX-param launch-validation pattern note +
   compiling, test-passing module sketch (`ptx-launch-validation/`),
   and a firsthand rust-analyzer probe verdict (works, under three
   named conditions). Lane 2 is priced as *instantiating and
   extending* these, not inventing them.

---

## 2. Lane 0 — shared prerequisites (do first; gates Lanes 1 + 3)

Not one of the five commissioned items, but Lanes 1 and 3 both
stand on it, so the plan prices it explicitly instead of letting
each lane rediscover it.

**Scope.**
1. Bump the kernel pin 7.3.7 → **7.3.8** in flake.nix (version +
   sha256 together, per the flake's own comment) — input A-1.
2. Install and pin **bindgen ≥ 0.71.1** on primo (Arch
   `rust-bindgen` package or `cargo install --locked bindgen-cli`;
   the lane picks one, records the exact version, and pins it in
   the lane record — bindgen output feeds the build, so its version
   is part of the toolchain of record).
3. Validate the **`dev` target** end to end with Rust on: merge +
   audit (base + fleet + rust), `make rustavailable` under the
   chosen rustc pin, full build, QEMU boot smoke — the founding
   §8 battery re-run on the Rust-bearing target the founding smoke
   explicitly did not attempt (RECORD §8.6).
4. Choose the kernel-Rust rustc pin empirically: candidates in
   order **1.100.1**, then **1.99.1**; the first that passes
   `rustavailable` *and* builds the in-tree Rust samples clean is
   the pin of record for Lanes 1/3. (Fallback if neither passes:
   kernel.org's prebuilt LLVM+Rust tarball named in the tree's
   quick-start — named here so the lane never improvises.)

**Build-host determination (named, not silent).** The founding
smoke built with GCC. The 7.3.y quick-start calls an LLVM build
(`make LLVM=1`) "the best supported setup" for Rust and GCC+Rust
"very experimental". Lane 0 therefore builds the **`dev` target
with LLVM=1** (primo Clang 23.1.5). The `fleet` target's compiler
is untouched by this plan; whether fleet ever builds LLVM is a
separate question this plan does not open.

**Gates.** qernel-config audit PASS on the dev target (every rust
fragment symbol takes); the founding adversarial control re-run
(poison symbol refused by name); `rustavailable` PASS;
`sample_rust_minimal` + `sample_rust_print` build as modules;
QEMU boot PASS with the samples' load markers in the serial log.
Any gate not run is reported NOT RUN, never waived.

**Effort.** **S** — one lane, one session expected; the founding
smoke is the direct precedent (full build ≈ 9 min on primo) and
the only genuinely new work is the bindgen install and the Rust
build path.

---

## 3. Lane 1 — Rust telemetry module (FIRST build lane)

DESIGN §6's proving case, ROADMAP Phase 2's first item. The design
scopes it and leaves the admission battery to the lane; this plan
defines both the counter set and the battery.

**Scope.** An estate-authored Rust kernel module,
`qernel-telemetry`, built out-of-tree (`make M=`) against the
Lane-0 dev-target build, source living in the Qernel repo under
`modules/qernel-telemetry/` (new directory; landing is an
Owner-approved act like every repo change here). It registers a
read-only character device `/dev/qernel-telemetry` (mode 0444)
whose read returns a versioned, stable text snapshot:

- **Host health counters** (kernel-owned, user-space source of
  record in parentheses): uptime + load averages (`/proc/loadavg`),
  CPU time counters (`/proc/stat`), memory totals/free/available
  (`/proc/meminfo`), thermal zone temperatures (thermal sysfs),
  cpufreq current frequencies (cpufreq sysfs).
- **GPU inventory** (kernel-owned): NVIDIA GPUs enumerated from
  the PCI core — slot, vendor/device ID, PCI class, bound driver
  name — the inventory facts the kernel itself knows.
- **GPU health counters are explicitly out of the module** —
  utilisation, VRAM, GPU temperature, and clocks live behind the
  NVIDIA driver's user-space interface (NVML / `nvidia-smi`); no
  kernel module can read them without driver cooperation, and
  pretending otherwise would make the device a liar. The design's
  §6 phrase "host/GPU inventory and health counters" is honoured
  as: host health counters + GPU inventory in the module; GPU
  health counters stay in user space where the estate already
  collects them. This narrowing is listed for the Owner's ruling
  as amendment **A-3** rather than decided silently here.

The module implements **read and nothing else**: no write, no
ioctl mutators, no parameters that change behaviour. A bug in it
can produce a wrong number; it cannot corrupt anything (DESIGN
§6's stated reason for choosing this proving case).

**Prerequisites.** Lane 0 complete (dev target + pin + bindgen).
Module licence determination A-2 ruled or explicitly accepted as
a lane input (below).

**Toolchain pins.** Kernel 7.3.8 tree; Lane 0's rustc pin +
bindgen pin; LLVM=1 build (Lane 0 determination).

**Admission battery (the design leaves this to the lane; defined
here, all gates run in QEMU on the dev target):**
1. *Build gates:* merge+audit PASS; module builds rc=0;
   `CLIPPY=1` clean for the module; rustfmt check clean.
2. *Load/boot smoke:* dev kernel boots; module loads; the device
   node appears with mode 0444; the snapshot's version header
   line reads as specified.
3. *Load/unload:* 100 insmod/rmmod cycles — no WARN/BUG/oops in
   dmesg, module refcount returns to 0, node appears/disappears
   cleanly each cycle.
4. *Read correctness:* every exported field compared
   value-for-value against its user-space source of record
   sampled in the same boot; any mismatch FAILs the battery by
   field name.
5. *No-write surface proof:* `open(O_WRONLY)` and `write()` fail
   (`-EINVAL`/`-EPERM`); the file-operations table is audited in
   source to contain no mutating entry point.
6. *Robustness:* randomised-offset reads, truncated reads, and
   32 concurrent readers — no oops, no torn snapshot (a single
   read returns one internally consistent snapshot), counters
   monotonic across reads.
7. *Adversarial control (estate 50/50 habit):* a scratch build
   with one deliberately mis-mapped field must FAIL gate 4 —
   proving the comparison is live, not decorative.

**Out of scope for this lane:** the ROADMAP's "fleet trial"
(running the module on a real fleet host). Standing estate rule
from founding: Qernel kernels are never installed or booted on a
real machine without a separate Owner act. The lane delivers
QEMU admission; the fleet trial is a follow-on Owner-gated step,
named here so nobody treats it as included.

**Effort.** **M** — one lane, one to two sessions. The module is a
few hundred lines of Rust against the in-tree samples' patterns;
the battery harness is the larger half of the work, deliberately.

---

## 4. Lane 2 — cuda-oxide kernels crate (SECOND build lane)

GPU kernels authored in Rust via cuda-oxide, compiled to PTX,
consumed by host code — hosted on Qernel-configured hosts in the
sense that the cuda-compute fragment is the kernel-side contract
they run under (DESIGN §5); the lane's own run gates execute on
primo's current host, which carries the identical NVIDIA
user-space stack, because no Qernel kernel is booted on real
hardware under standing rules. That sequencing is stated plainly:
bare-metal Qernel hosting is a Phase-3 operations question, not a
gate this lane can or should wait for.

**What already exists (do not rebuild).** The Dec 8 tranche's
scaffold (two-workspace split, defensive `build-ptx.sh` skeleton),
the working `check-ptx` gate, and the launch-validation sketch —
all in `~/workspace/sam3rs-tooling-build-20261208/`. This lane
instantiates them into a real project and writes real kernels.

**Scope.**
1. **Project instantiation.** The scaffold becomes a standalone
   repository (home = amendment **A-5**, a ruling item: the plan
   recommends a new repo, *not* the Qernel repo — Qernel carries
   configuration, not workload code, per DESIGN §9's logic — and
   not inside the kernels' first consumer, so the PTX discipline
   isn't hostage to one pipeline). Layout per the sam3rs pattern
   the study verified: `kernels/` as its own workspace with its
   own `rust-toolchain.toml`; host crate consuming **committed
   PTX only**, never depending on the kernel crate.
2. **Dependency determination (first task, evidence-based).**
   sam3rs builds on a *fork* of NVIDIA/cuda-rust
   (`praveenperera/cuda-rust`) because upstream PRs were pending
   at study time. The lane re-checks upstream NVIDIA/cuda-rust
   main first; it adopts the fork only if a named fix is still
   unmerged, and records the commit either way in the kernel
   crate's `Cargo.lock` (the lock is what the manifest hashes).
3. **First kernel set** — the deterministic finishing-stage image
   ops of the img2video pipeline, i.e. the ops whose incumbent
   implementation is the pipeline's ffmpeg finishing step, which
   is the parity reference:
   - colour-space conversion (RGB↔YUV, the pipeline's working
     formats), 
   - chroma/matte keying (the estate's magenta-chrominance
     matting pattern),
   - upscale pre/post-processing (resize with the pipeline's
     named filters; pre/post colour handling around the learned
     upscale stage — the kernels do not replace that stage),
   - alpha composite/premultiply.
   Four to six kernels; the set is closed at lane start from the
   pipeline's actual finishing graph, not grown mid-lane.
4. **PTX discipline (from the study, non-negotiable in the
   lane):** per-commit private `CARGO_HOME` for `cargo-oxide`;
   sysroot-pinned `llc`/`opt`/`llvm-link` with hard failure if
   absent; content gates on generated PTX (ISA version ≤ 9.0 so
   any r580+ driver can JIT; **no surviving `call` instructions**);
   tool versions + libdevice sha256 recorded in `tools.txt`;
   `check-ptx` manifest over sources + manifests + lockfile +
   toolchain pin + build script + tools.txt + the PTX itself,
   runnable with **no CUDA toolkit present**.
5. **Host launch validation:** the Dec 8 sketch becomes the host
   crate's real launch path — every kernel's `.entry` parameter
   list parsed from the committed PTX at module load, cached with
   the function handle, and every launch validated against it
   before `cuLaunchKernel`. Driver/cuBLAS loaded at runtime
   (cudarc dynamic loading), so the host crate builds with no
   toolkit present and reports absence as an error, not a panic.

**Honesty notes (from the study, carried into the plan because
they price the risk).** cuda-oxide is NVIDIA-maintained but
self-described **early-stage research** — "expect bugs, incomplete
features, and API breakage"; a production user (sam3rs) could not
stay on upstream main. rust-analyzer checks kernel bodies as host
Rust (and does so well, under the probe's three conditions:
toolchain-matched RA, proc macros pre-built, `RUSTC_BOOTSTRAP=1`);
**device-lowering failures surface only at `cargo oxide build`**,
so the lane's gates are build-shaped, not editor-shaped. If a
kernel in the set cannot be lowered by cuda-oxide at the pinned
commit, the lane reports that kernel as blocked with the lowering
error verbatim — it does not silently substitute an nvcc kernel
into a crate whose point is the Rust discipline.

**Gates.** `check-ptx` PASS from a clean checkout (and its
tamper control re-run: edited PTX without regeneration FAILs);
PTX content gates PASS per kernel; host crate builds with no
CUDA toolkit on PATH; launch-validation unit tests PASS incl.
the cross-tier param-agreement test; **numerical parity** — every
kernel's output compared against the incumbent ffmpeg op on a
fixed fixture set: byte-exact where the op is exact (conversion,
premultiply), tolerance-bounded with the bound stated per kernel
where it is not (resampling); a kernel that misses its bound is
not admitted; twin-run determinism (same input → byte-identical
output across runs and across both primo GPUs, sm_86 + sm_89
tiers both generated and gated).

**Toolchain pins.** rustc **stable 1.99.1** (cuda-oxide pin of
record from the study) with components `rust-src`, `rustc-dev`,
`llvm-tools`, `rustfmt`, `clippy`, `rust-analyzer`;
`RUSTC_BOOTSTRAP=1` via the scaffold's committed
`.cargo/config.toml`; CUDA toolkit 13 (primo `/opt/cuda`) for
`ptxas`/libdevice at PTX-generation time only; cargo-oxide built
from the exact cuda-rust commit the kernel crate's lockfile pins.

**Effort.** **L** — priced as two sub-lanes: **2a** (instantiate
scaffold + dependency determination + first kernel + the full
gate/parity rig standing) **M**; **2b** (remaining kernels through
the standing rig) **M**. The rig is the product as much as the
kernels are.

---

## 5. Lane 3 — sched_ext evaluation (after Lane 1; evaluation only)

A BPF sched_ext scheduler is the one further kernel-side
mechanism with a real estate use case: primo-class fleet hosts
run the heavy broker's workload — long GPU-feeding batch jobs
(GeoFunc-style corpus runs, model trials, kernel builds) sharing
a machine with an interactive desktop. sched_ext is in-tree since
6.12, runtime-loadable, and carries **no patches** — it fits
DESIGN §3's no-patch-carrying posture exactly. This lane is an
**evaluation**, commissioned to produce evidence, not a scheduler
adoption.

**Scope.**
1. *Vehicle check (first step):* does primo's running kernel
   already enable `CONFIG_SCHED_CLASS_EXT`? If yes, evaluation
   runs there (the workload evidence is about the scheduler
   class, not about Qernel). If no, functional work proceeds on
   the Lane-0 dev kernel in QEMU and the performance verdict is
   explicitly deferred — QEMU numbers are never admitted as
   performance evidence.
2. *Candidates:* stock EEVDF (baseline) vs one off-the-shelf scx
   scheduler suited to mixed batch/interactive load (the lane
   picks from the sched-ext/scx project — e.g. scx_lavd or
   scx_rusty — and names why) vs, only if both results justify
   it, a minimal estate-authored BPF scheduler. Writing the
   estate scheduler is **not** in this lane's base price.
3. *Workload suite (fixed in advance):* a broker-shaped batch
   (a pinned GeoFunc-class corpus chunk + a full Qernel kernel
   build) run under the broker's own admission discipline, with
   an interactive latency probe running concurrently.
4. *Metrics (fixed in advance):* batch completion time; GPU
   utilisation during feeding (sampled `nvidia-smi`); interactive
   tail latency under load (cyclictest-class probe, p99);
   broker admission-to-start latency.

**Adoption bar (stated before any measurement, so the verdict
can't drift):** adoption is recommended only if the candidate
shows **no batch-completion regression > 2%** *and* a measurable
improvement in at least one of {GPU feed utilisation, interactive
p99 under load}. Anything else is a do-not-adopt verdict, which
is a successful outcome for an evaluation lane.

**If adopted (separate follow-on, not this lane):** fragment
amendment **A-4** — `fleet.fragment` gains
`CONFIG_SCHED_CLASS_EXT=y` plus whatever BPF prerequisites the
merge audit surfaces by name — and the scheduler ships as a
user-space artefact loaded at runtime. No kernel patches at any
point.

**Toolchain pins.** Kernel 7.3.8 (config source); clang (BPF
target) + libbpf + bpftool at primo's current versions, recorded
in the lane record; the scx candidate pinned by commit.

**Effort.** **M** — the harness and the A/B discipline are the
work; wall-clock stretches because honest batch runs queue
behind the broker like everything else on primo.

---

## 6. Lane 4 — Mojo / MAX device-code set (user-space; scoped as such)

**The scoping, restated so no lane ever builds the wrong thing:**
there are no Mojo kernel modules. Mojo compiles ahead-of-time;
MAX executes through the vendor user-space stack (`libcuda` + the
driver's PTX JIT) — DESIGN §2.4's determination, and §9's "not a
home for Mojo code". What this lane plans is a set of **Mojo GPU
custom ops / tensor kernels for local inference**, living in a
workload repo, riding the NVIDIA stack a Qernel host provides.

**Qernel-side obligations — verified complete in this plan**
(§1.6): the cuda-compute fragment already sets THP always-on and
the lazy-IOMMU throughput mode, and no fragment disables the
IOMMU. **No fragment amendment is priced or needed.** One optional
S-sized extra is offered as amendment **A-6**: add THP/IOMMU
expectation lines to the standing audit checklist pattern
(DESIGN §10's Mesa checklist is the model), so a future fragment
edit that silently dropped either choice would fail the audit by
name. Recommended, not required.

**Workload-side scope (the actual build, when commissioned).**
A small set of Mojo/MAX custom ops for the estate's local
inference serving, chosen from measured need at lane start (the
lane's first act is naming the ops from the serving stack's
profile, not from this plan's imagination); each op ships with a
correctness comparison against the MAX built-in it replaces and
a benchmark on both primo GPUs. Repo home is a ruling item under
A-5's umbrella (the plan recommends the same standalone GPU-code
repo as Lane 2 if the Owner wants one GPU-code home, or the
serving project's own repo — the plan does not choose).

**Gates (when built).** Op-level numerical parity vs the MAX
built-in (tolerance stated per op); benchmark table on sm_86 +
sm_89; the set loads under the estate's MAX runtime pin with no
version drift (MAX version recorded as the lane's toolchain pin
— Mojo/MAX moves fast, so the pin, not "latest", is what the
lane builds against; the exact version is fixed at lane start
from primo's installed MAX, which this plan did not census).

**Effort.** Qernel side: **complete (this plan)** + optional A-6
at S. Workload side: **M**, sequenced after Lane 2 by the
commission's ordering — not from technical dependency (there is
none) but so the estate's GPU-kernel gate discipline exists
before a second GPU-code surface opens.

---

## 7. Lane 5 — Rose inference kernels (evidence-gated placeholder)

**No build is priced, and none should be commissioned from this
plan.** Rose serving has never produced a profiling result that
names a kernel-level hot spot; building speculative inference
kernels against an unmeasured server is how estates accumulate
dead GPU code.

**The evidence that would commission this lane** (any one,
produced by a profiling pass over rose serving on primo):
- a named kernel/op consuming a stated, material share (the plan
  suggests ≥ 15% of GPU time in a representative serving trace)
  of a serving profile, where the op is expressible in the
  Lane-2 discipline (cuda-oxide Rust → PTX, committed artefact,
  launch-validated host); or
- a measured latency defect (e.g. time-to-first-token tail)
  traced to a specific op boundary that a fused custom kernel
  would remove.

**Where it slots if the evidence appears:** after Lane 2 (it
consumes Lane 2's crate, gates, and launch validation wholesale —
that reuse is the reason Lane 2 is built as a rig, not a one-off),
with its own parity gates against the incumbent serving path and
an A/B serving benchmark as its admission battery. Until then it
stays a named placeholder in the roadmap (A-7), revisited
whenever rose profiling runs for any other reason.

---

## 8. Ordering and dependencies

```
Lane 0 (pin bump + bindgen + dev-target Rust validation)
   ├──► Lane 1 (telemetry module) ──► Lane 3 (sched_ext evaluation)
   └──► (Lane 3 config source)
Lane 2 (cuda-oxide kernels) — independent of Lane 0; runs parallel
   to Lane 1; commissioned second by the Owner's ordering
   ├──► Lane 4 workload set (ordering only, no technical dependency)
   └──► Lane 5 (only on profiling evidence; consumes Lane 2's rig)
Lane 4 Qernel side — COMPLETE in this plan (§1.6, Lane 4)
```

Hard dependencies: Lane 1 needs Lane 0 (bindgen + a Rust kernel
build that exists). Lane 3 needs Lane 1 done first (Owner's
ordering) and Lane 0's kernel as its config source. Lane 2 needs
nothing from Lane 0 — its toolchain (1.99.1) and artefacts (Dec 8
tranche) already exist on primo. Lanes 1 and 2 can run
concurrently; primo heavy work still serialises through the
broker, which is a wall-clock fact, not a dependency.

## 9. Toolchain pins — consolidated

| Lane | Pin of record |
|---|---|
| 0/1/3 | Kernel **7.3.8** (A-1); rustc = first of {1.100.1, 1.99.1} passing `rustavailable` + sample build (Lane 0 determines, records); bindgen ≥ 0.71.1, exact version pinned by Lane 0; Clang 23.1.5 (`LLVM=1`, dev target); GCC 16.2.1 (other targets, unchanged) |
| 2 | rustc **stable 1.99.1** + `rust-src`/`rustc-dev`/`llvm-tools`/`rustfmt`/`clippy`/`rust-analyzer`; `RUSTC_BOOTSTRAP=1`; CUDA toolkit 13 (`/opt/cuda`, generation-time only); cargo-oxide + cuda-device from the cuda-rust commit in the kernel crate's `Cargo.lock` (fork only on named unmerged fix) |
| 3 | Kernel 7.3.8 config; clang/libbpf/bpftool at primo's versions (recorded at lane start); scx candidate pinned by commit |
| 4 | MAX/Mojo version pinned at lane start from primo's installed runtime (not censused by this plan) |
| 5 | Inherits Lane 2's pins when and if commissioned |

## 10. Amendments and rulings this plan puts to the Owner

Nothing below is decided by this plan. Each is listed once, with
the plan's recommendation where it has one.

- **A-1 — Kernel pin bump 7.3.7 → 7.3.8** (flake.nix version +
  hash; DESIGN §3's stated base version updated by dated note).
  *Recommendation: adopt* — it is DESIGN §7's own cadence; Lane 0
  executes it.
- **A-2 — Module licence declaration.** The repo was relicensed
  to Apache-2.0 (commit `512d366`, Owner ruling 2026-12-05). A
  Rust kernel module, however, builds on the kernel's GPL-2.0
  Rust abstractions and GPL-only exports; its `module!` licence
  declaration must be GPL-compatible (`"GPL"`) or the module
  taints and loses symbol access. *Recommendation: rule that
  estate kernel modules declare GPL (with a short note in
  `modules/` recording why), the repo's Apache-2.0 licence
  notwithstanding* — the kernel forces the substance; the ruling
  makes it a knowing choice instead of a surprise.
- **A-3 — Telemetry scope clarification** (DESIGN §6): GPU
  *health* counters are not kernel-visible; the module's contract
  is host health counters + PCI-level GPU inventory, with GPU
  health staying in NVML user space. *Recommendation: adopt the
  clarification* as a dated DESIGN §6 note when Lane 1 lands.
- **A-4 — (Conditional, Lane 3 only) `fleet.fragment` gains
  `CONFIG_SCHED_CLASS_EXT`** + audit-surfaced prerequisites.
  Priced and worded in Lane 3; *ruled only on the evaluation's
  evidence*, against the bar stated in advance there.
- **A-5 — GPU-code repo home(s).** Lane 2's kernels crate (and
  possibly Lane 4's Mojo set) need a home. *Recommendation: a new
  standalone repo* — not Qernel (configuration, not workload
  code) and not a single consumer's repo. The name is the
  Owner's to choose; note from the founding record that the
  crates.io name `qernel` is already reserved by a third party,
  so crate naming inside the new repo should not assume it.
- **A-6 — (Optional) THP/IOMMU audit expectations.** Add
  standing-expectation lines for the cuda-compute fragment's THP
  and IOMMU choices to the DESIGN §10 checklist pattern, so a
  future silent regression fails the merge audit by name.
  *Recommendation: adopt* (S, rides along with any Lane 4 work).
- **A-7 — ROADMAP lines.** Add Lane 2 (GPU kernels crate), Lane 3
  (sched_ext evaluation), Lane 4 (Mojo device-code set), and
  Lane 5 (rose kernels, evidence-gated) to ROADMAP.md as a Phase
  2 extension, so the roadmap the repo carries matches the
  programme the Owner commissioned. Lane 1 needs no line — it is
  already Phase 2's first item.

## 11. What this plan does not do

- It does not rebase the design: the 7.3.7 pin is named as a
  delta (A-1), not silently replaced; DESIGN.md's determinations
  stand everywhere the plan doesn't list an amendment.
- It does not price a fleet trial, a Mint/NixOS packaging run, or
  any bare-metal boot — those remain the separate Phase 1/Phase 3
  items the ROADMAP already carries, under their own gates.
- It does not commission Lane 5, and it prices Lane 3 as evidence
  production, not adoption.
