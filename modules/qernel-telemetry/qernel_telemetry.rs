// SPDX-License-Identifier: GPL-2.0
//
// Copyright (C) 2026 Qompass AI.
//
//! Qernel telemetry proving module (PLAN Lane 1).
//!
//! Registers a read-only misc character device, `/dev/qernel-telemetry`
//! (mode 0444), whose read returns a versioned, stable text snapshot:
//!
//! - host health counters the kernel itself owns: uptime, load
//!   averages, CPU idle/iowait time counters, memory totals/free/
//!   available/buffers/shared (sources of record: `/proc/uptime`,
//!   `/proc/loadavg`, `/proc/stat`, `/proc/meminfo`);
//! - PCI-level GPU inventory: NVIDIA GPUs enumerated from the PCI
//!   core (slot, vendor/device ID, class, bound driver name).
//!
//! GPU *health* counters (utilisation, VRAM, thermals, clocks) are
//! deliberately absent: they live behind the NVIDIA driver's
//! user-space interface (NVML) and no kernel module can read them
//! without driver cooperation (PLAN amendment A-3, ruled adopted
//! 2026-12-09).
//!
//! Thermal zones are reported as a count of zero with an explicit
//! `unavailable` marker: the 7.3.8 tree exports no thermal-zone
//! enumeration API to loadable modules (`thermal_zone_get_by_id`
//! is not exported), so the module says so instead of guessing.
//!
//! The module implements read and nothing else. The file-operations
//! table below contains only `open`, `read`, `llseek` and `release`
//! entry points — there is no write, no ioctl, no mmap — so a bug in
//! this module can produce a wrong number but cannot mutate any
//! system state. The device node mode is set at registration
//! through `miscdevice.mode` (0444); the in-tree Rust miscdevice
//! abstraction does not expose the mode field in this tree, which
//! is why registration is done here directly on the C API, in the
//! same `Opaque` + `ffi_init` shape the abstraction itself uses.
//!
//! The module licence declaration is `GPL`: Rust kernel modules
//! build on the kernel's GPL-2.0 Rust abstractions and GPL-only
//! exports, so the declaration is kernel-forced. The Qernel
//! project's own licence (Apache-2.0) governs the work outside the
//! kernel symbol rules (PLAN amendment A-2, ruled 2026-12-09).

use core::{
    ffi::{c_int, c_ulong},
    fmt::Write as _,
    marker::PhantomData,
};
use kernel::{
    bindings,
    error::to_result,
    prelude::*,
    str::CStr,
    sync::atomic::{Atomic, Relaxed},
    types::Opaque,
};

module! {
    type: QernelTelemetryModule,
    name: "qernel_telemetry",
    authors: ["Qompass AI"],
    description: "Read-only host health + PCI GPU inventory snapshot device",
    license: "GPL",
}

/// Monotonic snapshot sequence, incremented once per `open`. Every
/// read from one file description serves the snapshot taken at its
/// `open`, so a single reader always sees one consistent snapshot;
/// the sequence number lets readers prove it.
static SNAPSHOT_SEQ: Atomic<u64> = Atomic::new(0);

/// One open file description's state: the snapshot taken at open.
struct OpenState {
    snapshot: KVec<u8>,
}

// ---------------------------------------------------------------------------
// Snapshot gathering. Every value comes from an exported kernel API
// whose user-space source of record is named in the field comment.
// ---------------------------------------------------------------------------

/// Format one load-average value exactly as `/proc/loadavg` does
/// (kernel/sched/loadavg.c `loadavg_proc_show`): the caller passes
/// the raw fixed-point value already offset by `FIXED_1/200`.
fn fmt_load(w: &mut impl core::fmt::Write, raw: c_ulong) -> core::fmt::Result {
    const FSHIFT: c_ulong = 11;
    const FIXED_1: c_ulong = 1 << FSHIFT;
    let int_part = raw >> FSHIFT;
    let frac_part = ((raw & (FIXED_1 - 1)) * 100) >> FSHIFT;
    write!(w, "{int_part}.{frac_part:02}")
}

// The load-average array (kernel/sched/loadavg.c). It is
// `EXPORT_SYMBOL` in vmlinux but absent from this tree's
// generated `bindings` - the loadavg header is not part of the
// bindgen helper include set - so the module declares the
// exported symbol directly, as out-of-tree Rust code may.
unsafe extern "C" {
    #[link_name = "avenrun"]
    static AVENRUN: [c_ulong; 3];
}

struct VecWriter(KVec<u8>);

/// The leading fields of `struct pci_sysdata`
/// (arch/x86/include/asm/pci.h in the pinned tree). Only the
/// domain is read; the trailing arch fields are never touched.
#[repr(C)]
struct PciSysdata {
    domain: c_int,
    _node: c_int,
}

impl core::fmt::Write for VecWriter {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.0
            .extend_from_slice(s.as_bytes(), GFP_KERNEL)
            .map_err(|_| core::fmt::Error)
    }
}

fn gather_snapshot(seq: u64) -> Result<KVec<u8>> {
    let mut w = VecWriter(KVec::new());

    writeln!(w, "qernel-telemetry/1")?;
    writeln!(w, "snapshot_seq {seq}")?;

    // Uptime (source of record: /proc/uptime). Boottime-clock
    // duration = wall-clock now minus wall-clock at boot; both
    // endpoints are exported timekeeping APIs.
    // SAFETY: both timespecs are locals the two calls fully
    // write before any field is read.
    let uptime_s: u64 = unsafe {
        let mut boot: bindings::timespec64 = core::mem::zeroed();
        let mut now: bindings::timespec64 = core::mem::zeroed();
        bindings::getboottime64(&mut boot);
        bindings::ktime_get_real_ts64(&mut now);
        (now.tv_sec - boot.tv_sec).max(0) as u64
    };
    writeln!(w, "uptime_s {uptime_s}")?;

    // Load averages (source of record: /proc/loadavg). Values are
    // fixed-point with FSHIFT=11. Reading the array races the
    // scheduler's periodic update exactly as the C /proc reader
    // does; the values are advisory counters.
    // SAFETY: AVENRUN names a live exported array of three
    // integers, valid for the kernel's whole lifetime.
    let loads: [c_ulong; 3] = unsafe { AVENRUN };
    const FIXED_1_200: c_ulong = (1 << 11) / 200;
    write!(w, "load_avg_1 ")?;
    fmt_load(&mut w, loads[0] + FIXED_1_200)?;
    writeln!(w)?;
    write!(w, "load_avg_5 ")?;
    fmt_load(&mut w, loads[1] + FIXED_1_200)?;
    writeln!(w)?;
    write!(w, "load_avg_15 ")?;
    fmt_load(&mut w, loads[2] + FIXED_1_200)?;
    writeln!(w)?;

    // Memory (source of record: /proc/meminfo). `si_meminfo` fills
    // counts in units of `mem_unit` bytes; meminfo prints KiB.
    // SAFETY: `si` is a local zeroed `sysinfo` that
    // `si_meminfo` fully initialises before any field is
    // read; `si_mem_available` is a side-effect-free query.
    let (total_kb, free_kb, avail_kb, buffers_kb, shared_kb) = unsafe {
        let mut si: bindings::sysinfo = core::mem::zeroed();
        bindings::si_meminfo(&mut si);
        let unit = u64::from(si.mem_unit);
        let to_kb = |v: usize| (v as u64 * unit) / 1024;
        (
            to_kb(si.totalram),
            to_kb(si.freeram),
            (bindings::si_mem_available() as u64 * bindings::PAGE_SIZE as u64) / 1024,
            to_kb(si.bufferram),
            to_kb(si.sharedram),
        )
    };
    writeln!(w, "mem_total_kb {total_kb}")?;
    writeln!(w, "mem_free_kb {free_kb}")?;
    writeln!(w, "mem_available_kb {avail_kb}")?;
    writeln!(w, "mem_buffers_kb {buffers_kb}")?;
    writeln!(w, "mem_shared_kb {shared_kb}")?;

    // Per-CPU idle/iowait counters in microseconds (source of
    // record: /proc/stat cpuN lines, which print the same counters
    // in USER_HZ ticks). CPUs whose idle counter reads back as -1
    // are offline and are skipped, exactly as /proc/stat omits
    // nothing but reports zeros — the guest battery compares the
    // intersection.
    // SAFETY: `nr_cpu_ids` is a plain integer fixed before
    // any module loads.
    let nr_cpus = unsafe { bindings::nr_cpu_ids };
    let mut cpu_count: u32 = 0;
    for cpu in 0..nr_cpus {
        // SAFETY: `cpu` is below `nr_cpu_ids`; the C function
        // accepts a null update-time pointer and reports
        // offline CPUs as `u64::MAX`.
        let idle = unsafe { bindings::get_cpu_idle_time_us(cpu as c_int, core::ptr::null_mut()) };
        if idle == u64::MAX {
            continue;
        }
        // SAFETY: as for the idle call above - in-range cpu,
        // null update-time pointer accepted.
        let iowait =
            unsafe { bindings::get_cpu_iowait_time_us(cpu as c_int, core::ptr::null_mut()) };
        writeln!(w, "cpu{cpu}_idle_us {idle}")?;
        writeln!(w, "cpu{cpu}_iowait_us {iowait}")?;
        cpu_count += 1;
    }
    writeln!(w, "cpu_count {cpu_count}")?;

    // Thermal zones: no exported enumeration API in this tree —
    // stated, not faked (see module docs).
    writeln!(w, "thermal_zones unavailable")?;

    // PCI GPU inventory (source of record: /sys/bus/pci/devices).
    // `pci_get_device` walks the device list with refcounting: each
    // call takes a reference on the returned device and drops the
    // reference on the `from` device.
    let mut gpu_count: u32 = 0;
    let mut from: *mut bindings::pci_dev = core::ptr::null_mut();
    loop {
        // SAFETY: `pci_get_device` follows its documented
        // refcount contract: the returned device is
        // referenced, and the reference on `from` is dropped.
        let dev = unsafe { bindings::pci_get_device(0x10de, 0xffff_ffff, from) };
        if dev.is_null() {
            break;
        }
        from = dev;
        // SAFETY: `dev` is a live, refcounted pci_dev for the
        // duration of this loop iteration.
        let (domain, busnr, devfn, vendor, device, class) = unsafe {
            let bus = (*dev).bus;
            (
                // `pci_bus` has no `domain_nr` field in this
                // tree's bindings: on x86, `pci_domain_nr()` is
                // an arch inline reading the domain from the bus
                // sysdata (arch/x86/include/asm/pci.h), whose
                // first field is the domain.
                (*((*bus).sysdata as *const PciSysdata)).domain,
                (*bus).number,
                (*dev).devfn,
                (*dev).vendor,
                (*dev).device,
                (*dev).class,
            )
        };
        let slot_dev = devfn >> 3;
        let slot_fn = devfn & 7;
        // Bound driver name, via the pci_driver if one is bound.
        let mut driver_name: &[u8] = b"none";
        // SAFETY: same lifetime argument as above; both pointers
        // are checked before dereference.
        unsafe {
            let drv = (*dev).driver;
            if !drv.is_null() && !(*drv).name.is_null() {
                driver_name = CStr::from_char_ptr((*drv).name).to_bytes();
            }
        }
        let driver_str = core::str::from_utf8(driver_name).unwrap_or("none");
        writeln!(
            w,
            "gpu{gpu_count} slot={domain:04x}:{busnr:02x}:{slot_dev:02x}.{slot_fn} \
             vendor=0x{vendor:04x} device=0x{device:04x} class=0x{class:06x} \
             driver={driver_str}"
        )?;
        gpu_count += 1;
    }
    writeln!(w, "gpu_count {gpu_count}")?;

    writeln!(w, "end")?;
    Ok(w.0)
}

// ---------------------------------------------------------------------------
// File operations. ONLY open/read/llseek/release exist. There is no
// write, ioctl, unlocked_ioctl, compat_ioctl, or mmap entry point:
// the rest of the table is zero, and the VFS answers writes with
// -EINVAL. This table is the no-write proof's object; the guest
// battery also proves it behaviourally.
// ---------------------------------------------------------------------------

/// # Safety
///
/// `file` is a live `struct file` for this device, as the VFS
/// guarantees for a registered char device's `open`.
unsafe extern "C" fn telemetry_open(
    _inode: *mut bindings::inode,
    file: *mut bindings::file,
) -> c_int {
    let seq = SNAPSHOT_SEQ.fetch_add(1, Relaxed) + 1;
    let snapshot = match gather_snapshot(seq) {
        Ok(s) => s,
        Err(e) => return e.to_errno(),
    };
    let state = match KBox::new(OpenState { snapshot }, GFP_KERNEL) {
        Ok(b) => b,
        Err(e) => return Error::from(e).to_errno(),
    };
    // SAFETY: `file` is live (function contract); `private_data` is
    // ours to own until `release`, which drops the box exactly once.
    unsafe {
        (*file).private_data = KBox::into_raw(state).cast();
    }
    0
}

/// # Safety
///
/// `file` is a live `struct file` whose `private_data` was set by
/// [`telemetry_open`]; `buf`/`count`/`ppos` are the VFS read
/// arguments, valid for the duration of the call.
unsafe extern "C" fn telemetry_read(
    file: *mut bindings::file,
    buf: *mut u8,
    count: usize,
    ppos: *mut bindings::loff_t,
) -> isize {
    // SAFETY: per function contract; open ran before any read.
    let state = unsafe { &*((*file).private_data as *const OpenState) };
    // SAFETY: `simple_read_from_buffer` is the libfs helper for
    // exactly this: copy from a kernel buffer honouring `*ppos`.
    unsafe {
        bindings::simple_read_from_buffer(
            buf.cast(),
            count,
            ppos,
            state.snapshot.as_ptr().cast(),
            state.snapshot.len(),
        )
    }
}

/// # Safety
///
/// `file` is a live `struct file` whose `private_data` was set by
/// [`telemetry_open`].
unsafe extern "C" fn telemetry_llseek(
    file: *mut bindings::file,
    offset: bindings::loff_t,
    whence: c_int,
) -> bindings::loff_t {
    // SAFETY: per function contract.
    let state = unsafe { &*((*file).private_data as *const OpenState) };
    let len = state.snapshot.len() as bindings::loff_t;
    // SAFETY: `file` is live; `f_pos` is the file position the VFS
    // owns and llseek is the entry point charged with moving it.
    let cur = unsafe { (*file).f_pos };
    let new_pos = match whence {
        0 => offset,                     // SEEK_SET
        1 => cur.saturating_add(offset), // SEEK_CUR
        2 => len.saturating_add(offset), // SEEK_END
        _ => return -22,                 // -EINVAL
    };
    if new_pos < 0 {
        return -22; // -EINVAL
    }
    // SAFETY: as above.
    unsafe {
        (*file).f_pos = new_pos;
    }
    new_pos
}

/// # Safety
///
/// `file` is a live `struct file` whose `private_data` was set by
/// [`telemetry_open`] and not yet released; release runs once.
unsafe extern "C" fn telemetry_release(
    _inode: *mut bindings::inode,
    file: *mut bindings::file,
) -> c_int {
    // SAFETY: per function contract; reclaims the box open created.
    unsafe {
        let ptr = (*file).private_data.cast::<OpenState>();
        if !ptr.is_null() {
            drop(KBox::from_raw(ptr));
            (*file).private_data = core::ptr::null_mut();
        }
    }
    0
}

/// The file-operations table, built once at registration time
/// (module init is single-threaded). Zero everywhere except the
/// four entry points above.
struct FopsCell(Opaque<bindings::file_operations>);

// SAFETY: the table is written exactly once, in `build_fops`
// during module init, before the device is registered; after
// that it is only ever read (by the VFS through the misc core).
// No concurrent mutation is possible.
unsafe impl Sync for FopsCell {}

static FOPS: FopsCell = FopsCell(Opaque::uninit());

fn build_fops(module: &'static ThisModule) {
    // SAFETY: called exactly once from module init, before the
    // device is registered, so no reader can observe a partial
    // table. `module.as_ptr()` is the `THIS_MODULE` pointer the
    // fops owner field requires.
    unsafe {
        let fops = FOPS.0.get();
        fops.write(core::mem::zeroed());
        (*fops).owner = module.as_ptr();
        (*fops).open = Some(telemetry_open);
        (*fops).read = Some(telemetry_read);
        (*fops).llseek = Some(telemetry_llseek);
        (*fops).release = Some(telemetry_release);
    }
}

// ---------------------------------------------------------------------------
// Registration. Mirrors the shape of the in-tree Rust miscdevice
// abstraction (Opaque + ffi_init + PinnedDrop deregistration), with
// one deliberate difference: `miscdevice.mode` is set to 0444
// before `misc_register`, which the abstraction in this tree
// cannot express.
// ---------------------------------------------------------------------------

#[pin_data(PinnedDrop)]
struct TelemetryRegistration {
    #[pin]
    inner: Opaque<bindings::miscdevice>,
    _t: PhantomData<()>,
}

impl TelemetryRegistration {
    fn register() -> impl PinInit<Self, Error> {
        try_pin_init!(Self {
            inner <- Opaque::try_ffi_init(|slot: *mut bindings::miscdevice| {
                // SAFETY: the initializer writes the whole struct
                // before registering, as the C API requires.
                unsafe {
                    slot.write(core::mem::zeroed());
                    (*slot).minor = bindings::MISC_DYNAMIC_MINOR as c_int;
                    (*slot).name = c"qernel-telemetry".as_char_ptr();
                    (*slot).mode = 0o444;
                    (*slot).fops = FOPS.0.get();
                }
                // SAFETY: `slot` now holds a fully initialised
                // miscdevice; it stays pinned and alive until the
                // PinnedDrop deregistration below.
                to_result(unsafe { bindings::misc_register(slot) })
            }),
            _t: PhantomData,
        })
    }
}

#[pinned_drop]
impl PinnedDrop for TelemetryRegistration {
    fn drop(self: Pin<&mut Self>) {
        // SAFETY: the device was registered in `register` and is
        // deregistered exactly once, here, before the memory goes.
        unsafe {
            bindings::misc_deregister(self.inner.get());
        }
    }
}

// SAFETY: registration/deregistration may cross threads; the C
// misc core synchronises both.
unsafe impl Send for TelemetryRegistration {}
// SAFETY: as above.
unsafe impl Sync for TelemetryRegistration {}

#[pin_data]
struct QernelTelemetryModule {
    #[pin]
    _reg: Pin<KBox<TelemetryRegistration>>,
}

impl kernel::InPlaceModule for QernelTelemetryModule {
    fn init(module: &'static ThisModule) -> impl PinInit<Self, Error> {
        build_fops(module);
        pr_info!("qernel-telemetry: /dev/qernel-telemetry (read-only snapshot) registered\n");
        try_pin_init!(Self {
            _reg <- KBox::pin_init(TelemetryRegistration::register(), GFP_KERNEL),
        })
    }
}
