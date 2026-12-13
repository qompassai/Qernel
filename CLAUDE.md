# CLAUDE.md

Read `AGENTS.md` first — it is the primary instruction file for this
repository. Do not assume another instruction file was auto-loaded.
If anything here conflicts with `AGENTS.md`, surface the conflict
instead of silently weakening the repo rules in `AGENTS.md`.

## Claude Code notes

- Preferred verification route, per `README.md`: build the audited
  `.config` with `tools/qernel-config` (it fails by name if a symbol
  did not take) and smoke-test every build in QEMU before it is a
  candidate for any real machine. Never install a test build on the
  machine you built it on.
- Read `DESIGN.md` for architecture and `ROADMAP.md` for phase state
  before changing fragments or the pinned kernel version.
- No `.claude/skills/` directory or `.agents/memory/` directory is
  shown in this repo's root listing; do not assume either exists.
