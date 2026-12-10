# SPDX-License-Identifier: GPL-2.0
# qernel-telemetry — out-of-tree Rust kernel module.
#
# Build against a configured, built Qernel dev tree (Lane 0):
#   make -C <dev-tree> M=$PWD LLVM=1 modules
# Admission battery: see PLAN.md Lane 1 (gates run in QEMU only;
# this module is never loaded on a real host under this lane).
obj-m := qernel_telemetry.o
