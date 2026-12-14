# Aurora Center Service/Backend Implementation Plan

## 1. Locked decisions

| Decision | Result |
|---|---|
| Update screen | Delete completely. Software/update management belongs to another app. |
| Repository dialogs | Delete with the Update screen. No repository service. |
| Security "Update keamanan otomatis" toggle | Delete. Security keeps Firewall and Kunci layar otomatis. |
| Remaining screens | Beranda, Info Sistem, Keamanan, Pembersih Disk, Suhu & Performa, Perangkat. Six screens. |
| Real write actions | Implement Firewall, auto-lock, and disk cleaning for real. |
| Development rule | No system-changing command may run while implementing. Use fake services, pure parser tests, and read-only probes. |
| Source priority | Official documentation first. Local commands only for read-only verification. |
| Target OS | Linux. Probe capabilities at runtime. Do not assume the dev machine matches AuroraOS. |

`PLAN.md` sections 6.2, 6.8, M3, and M9 are superseded.

## 2. Scope

### In scope

- Read real Linux system data for the six remaining screens.
- Central typed state in one `AppState` entity.
- Background probes from `cx.background_spawn`, never blocking `render`.
- Real user-confirmed writes:
  - enable/disable firewall;
  - enable/disable automatic screen lock;
  - clean selected disk categories.
- Error mapping to friendly Indonesian messages.
- Keep previous data when a refresh fails.
- Report generation for the IT admin, including status of all remaining screens.

### Out of scope

- Update checking, update installation, restart flags.
- apt, PPA, Flatpak repository management.
- Software installation or removal.
- Automatic writes at startup.
- Backup, fleet management, kernel cleanup, temperature history, battery, CPU load.
- New UI features.

## 3. Current gaps

| Area | Current source | Needed |
|---|---|---|
| App shell | Seven pages including Update | Six pages |
| Beranda | Own `sample()` data, six summary entries | `AppState`; five entries; no install-update CTA |
| Info Sistem | `SystemInfo::sample()` | `/etc/os-release`, procfs, sysfs, lscpu, lsblk, lspci |
| Keamanan | Local `SecuritySettings::sample()`, three toggles | UFW and screen-locker probes; two toggles; confirmed writes |
| Pembersih Disk | Sample usage, sample categories, local clean math | `df`, `du`, XDG paths, safe cleanup adapters |
| Suhu & Performa | Sample plus synthetic temperature offset | `/proc/meminfo`, thermal/hwmon, `df`; 3-second poll only on active screen |
| Perangkat | Sample plus local detected flags | DRM, PipeWire/PulseAudio, V4L2, NetworkManager, BlueZ, CUPS, USB probes |
| Report | System info only | System info plus status of five checks |
| Health | Six weights | Five weights; formula still requires approval |

## 4. Target architecture

```text
pages/                    read Resource<T>, dispatch intent
    |
providers/app_state.rs    orchestration, task lifecycle, revision guards, notifications
    |
services/*                blocking reads and confirmed writes behind traits
    |
process.rs + std fs       fixed-argument commands, /proc, /sys, XDG paths
```

Rules:

- Pages never call `std::process`, read `/proc`, or parse command output.
- Pages never mutate domain data directly.
- Services are synchronous and blocking. `AppState` runs them on the background executor.
- Only `AppState` owns shared domain data.
- Only a UI confirmation handler may call an `AppState` write method.
- No write service method runs during startup, refresh, or render.

## 5. File changes

### 5.1 Delete Update feature

| Path | Action |
|---|---|
| `src/pages/update.rs` | Delete |
| `src/pages/update/add_repository_dialog.rs` | Delete |
| `src/pages/update/manage_repository_dialog.rs` | Delete |
| `src/pages/update/` | Delete directory |
| `src/types/update.rs` | Delete |
| `src/types/repository.rs` | Delete |
| `src/validators/repository.rs` | Delete |
| `src/validators.rs` | Delete if empty |
| `src/validators/` | Delete if empty |
| `src/components/ui/source_tag.rs` | Delete |
| `src/components/ui.rs` | Remove `source_tag` |
| `src/types.rs` | Remove `update`, `repository` |
| `src/main.rs` | Remove `mod validators` |
| `src/routes.rs` | Remove `Update` variant, import, page creation, index |
| `src/app.rs` | Six pages |
| `src/pages/home.rs` | Remove update data, card, button, route, status |
| `src/types/security.rs` | Remove `auto_update`, set `TOTAL = 2` |
| `src/pages/security.rs` | Remove `AutoUpdate` variant and row |
| `src/health.rs` | Change to five statuses |
| `src/format.rs` | Remove `duration` if no caller remains |

### 5.2 Add service layer

```text
src/
  providers/
    app_state.rs          # AppState global, Resource<T>, task and mutation state
  services/
    mod.rs
    error.rs              # ServiceError
    process.rs            # fixed-argument runner with timeout
    system.rs             # SystemService trait, Linux adapter, parsers
    security.rs           # SecurityService trait, Linux adapter, parsers
    disk.rs               # DiskService trait, Linux adapter, cleaners
    performance.rs        # PerformanceService trait, Linux adapter, parsers
    devices.rs            # DeviceService trait, Linux adapter, probes
  types/
    resource.rs           # only if Resource<T> is shared outside AppState
```

No `mod.rs` barrel beyond `services/mod.rs` declarations required by the module tree. No generic `utils` module.

### 5.3 Existing types to change

| Type | Change |
|---|---|
| `SecuritySettings` | Fields `firewall`, `auto_lock`; `TOTAL = 2` |
| `DeviceStatus` | Replace `detected: bool` with `DevicePresence { Connected, Missing, Unsupported }` |
| `CleanableCategory` | Add stable `CleanupKind` key; remove `selected` |
| `DiskUsage` | Keep totals and segments; produced from real mounts |
| `PerformanceSnapshot` | Keep; missing sensor stays `None` |
| `SystemInfo` | Keep optional fields; missing value maps to `UNAVAILABLE` |
| `UpdateItem`, `Repository`, `UpdateFilter` | Delete |

Selection is view state, not backend state:

- `DiskCleanerPage` owns `BTreeSet<CleanupKind>`.
- No backend struct carries `selected: bool`.
- After a successful clean, the page prunes removed kinds.

## 6. Service contracts

```rust
pub trait SystemService: Send + Sync {
    fn read(&self) -> Result<SystemInfo, ServiceError>;
}

pub trait SecurityService: Send + Sync {
    fn read(&self) -> Result<SecuritySettings, ServiceError>;
    fn set_firewall(&self, enabled: bool) -> Result<(), ServiceError>;
    fn set_auto_lock(&self, enabled: bool) -> Result<(), ServiceError>;
}

pub trait DiskService: Send + Sync {
    fn usage(&self) -> Result<DiskUsage, ServiceError>;
    fn cleanable(&self) -> Result<Vec<CleanableCategory>, ServiceError>;
    fn clean(&self, kinds: &[CleanupKind]) -> Result<CleanResult, ServiceError>;
}

pub trait PerformanceService: Send + Sync {
    fn read(&self) -> Result<PerformanceSnapshot, ServiceError>;
}

pub trait DeviceService: Send + Sync {
    fn read(&self) -> Result<Vec<DeviceStatus>, ServiceError>;
    fn test_audio(&self) -> Result<(), ServiceError>;
    fn recheck_printer(&self) -> Result<DeviceStatus, ServiceError>;
}
```

`Services` groups `Arc<dyn ...>` handles. The production constructor builds Linux adapters. Tests build fakes. No `async_trait`, no tokio.

All service methods are synchronous because every source is a file, sysfs read, or local command. `AppState` wraps them in `cx.background_spawn`.

## 7. Process runner

`services/process.rs`:

- Accept program and argv as separate values. Never pass through `sh -c`.
- Set `LC_ALL=C` for stable parsing.
- Capture stdout, stderr, and exit status.
- Bound execution: poll `Child::try_wait`, kill after a per-call timeout, and return `ServiceError::Timeout`.
- Trim and validate output before parsing.
- Map missing executables to `Unavailable`.
- Map permission failures to `PermissionDenied`.
- Never include full stderr in user-facing text. Log internally with `tracing`.

Proposed calls use fixed argv after validation. Strings from the UI are never interpolated into a command.

## 8. Linux adapters

### 8.1 System info

Read sources:

- `/etc/os-release` for distro name, version, Ubuntu base.
- `/proc/sys/kernel/osrelease` or `uname -r`.
- `/proc/cpuinfo` model name, or `lscpu`.
- `/proc/meminfo` for total memory.
- `/sys/class/dmi/id/sys_vendor` and `/sys/class/dmi/id/product_name`.
- `/sys/class/drm/card*/device/uevent` for GPU identity.
- `lsblk -b -d -o SIZE,MODEL` for disk.
- `hostname`.
- `$XDG_SESSION_TYPE` for Wayland/X11.
- Plasma, Frameworks, and Qt versions only when their local tools exist.

Rules:

- Every optional field becomes `None` when its source is missing.
- `SystemInfo::sample()` is removed from production. Keep fixture builders under `#[cfg(test)]`.
- Home status for system info is `Safe` when the core record loaded; optional missing fields do not make it a problem.
- Report text keeps the existing Indonesian layout.

### 8.2 Security

Firewall:

- Read `ufw status verbose` when ufw exists.
- Parse "Status: active" and "Status: inactive".
- Write through the privileged helper service. The helper runs as root under systemd and authorizes the calling process with `pkcheck` against `org.aurora.center.manage`.
- If ufw is missing, return `Unavailable`.

Auto-lock:

- Detect the desktop session.
- KDE: read `kreadconfig6 --file kscreenlockerrc --group Daemon --key Autolock`; write `kwriteconfig6`.
- GNOME/Cinnamon: read `gsettings get org.gnome.desktop.screensaver lock-enabled`; write `gsettings set`.
- Missing schema or tool: `Unavailable`.
- Re-read after writing. Never persist an optimistic value.

No APT configuration is read or written. The automatic security update toggle is removed.

### 8.3 Disk

Usage:

- `df -B1 --output=source,size,used,avail,target /` for total and free.
- Segment sizes come from a bounded `du` scan:
  - System: `/usr`, `/etc`, and system-owned `/var` paths not covered by cache;
  - Documents: XDG documents, downloads, desktop, pictures, music, videos;
  - Applications: `/opt`, `/var/lib/flatpak`, snap mounts;
  - Cache: user cache, thumbnail cache, trash, and system cache.
- Clamp segments to `used_gb`. Never allow overlap to produce a total above used size.
- If a scan path is missing, segment size is zero, not an error.

Cleanable categories:

| Kind | Path/action | Privilege |
|---|---|---|
| User cache | Contents of `$XDG_CACHE_HOME` or `~/.cache` | User |
| Thumbnails | Contents of `~/.cache/thumbnails` | User |
| Trash | `gio trash --empty`, fallback to trash spec path | User |
| System package cache | `apt-get clean` through the helper | Root helper, polkit |
| Old system logs | `journalctl --vacuum-time=7d` through the helper | Root helper, polkit |

Safety rules:

- Resolve each target to a fixed allowlisted path.
- Skip symlinks with `symlink_metadata`.
- Never touch Documents, Downloads, Desktop, home root, `/`, `/home`, `/var`, or `/usr`.
- Measure free space before and after. Report the real freed bytes.
- If any selected kind fails, report a partial result and keep the failure in state.
- No cleaning runs without the existing confirmation dialog.

### 8.4 Performance

- RAM: `MemTotal` and `MemAvailable` from `/proc/meminfo`; used = total - available.
- Disk: `df -B1 --output=used,size /`.
- CPU temperature: read `/sys/class/thermal/thermal_zone*/type` and `temp`; accept CPU-related zones or hwmon `coretemp`.
- GPU temperature: DRM hwmon `temp1_input`; fall back to `nvidia-smi` when installed.
- Missing sensor: `None`, rendered as "Tidak tersedia di perangkat ini".
- Poll every 3 seconds while `Route::Performance` is active.
- `AppState::set_performance_active(bool)` starts or drops the poll task.
- A failed poll keeps the last snapshot.
- Remove `base_cpu`, `ticks`, and synthetic offsets from `PerformancePage`.

### 8.5 Devices

| Device | Source |
|---|---|
| Display | `/sys/class/drm/card*-*/status` and modes; resolution when available |
| Audio | `pactl info` or `wpctl status` |
| Camera | `/sys/class/video4linux` and `/dev/video*` |
| Network | `/sys/class/net/*/operstate`; `nmcli` for connection and signal |
| Bluetooth | `/sys/class/bluetooth`; `bluetoothctl show` |
| Printer | `lpstat -p` |
| USB | `/sys/bus/usb/devices` or `lsusb` |

Mapping:

- Present and working: `Connected` → `Status::Safe`.
- Expected but absent: `Missing` → `Status::Attention`.
- Hardware class not supported on this machine: `Unsupported` → `Status::Unavailable`.
- Audio test plays an existing system sound through `paplay` or `pw-play`.
- Printer recheck runs the CUPS probe again.
- Recheck all runs all probes and replaces the device list.

### 8.6 Report

`report.rs` accepts a `ReportData` value built by `AppState`:

- system info;
- disk status and free space;
- security protection count;
- performance status;
- device detection count;
- missing values;
- generation time.

Write to a user-writable location from the XDG user directories, falling back to home. Keep the existing file name unless the path is changed by the user. Write atomically through a temporary file and rename.

## 9. AppState

```rust
pub struct Resource<T> {
    pub value: Option<T>,
    pub load: LoadState,
    pub checked_at: Option<SystemTime>,
    pub error: Option<ServiceError>,
}

pub enum LoadState {
    Idle,
    Loading,
    Loaded,
    Failed,
}

pub struct AppState {
    services: Arc<Services>,
    pub system: Resource<SystemInfo>,
    pub security: Resource<SecuritySettings>,
    pub disk: Resource<DiskReport>,
    pub performance: Resource<PerformanceSnapshot>,
    pub devices: Resource<Vec<DeviceStatus>>,
    tasks: Tasks,
    mutation: MutationState,
    revision: u64,
}
```

`DiskReport` holds usage plus cleanable categories if both reads succeed together. Keep separate resources only if the page needs to show usage while categories load.

Task management:

- One optional `Task<()>` per resource plus one poll task and one mutation task.
- A refresh of an already-loading resource is ignored.
- Each request gets a revision. Apply a result only when its revision is still current.
- On failure, keep `value` and `checked_at` from the last success.
- All mutations are serialized. Only one write operation can run at a time.
- Mutations disable the relevant control while running.
- `cx.notify()` once after each coherent state change.

Methods:

```rust
AppState::init(cx)
AppState::entity(cx)
AppState::refresh_all(cx)
AppState::refresh_system(cx)
AppState::refresh_security(cx)
AppState::refresh_disk(cx)
AppState::refresh_devices(cx)
AppState::set_performance_active(active, cx)
AppState::set_firewall(enabled, cx)
AppState::set_auto_lock(enabled, cx)
AppState::clean_disk(kinds, cx)
AppState::test_audio(cx)
AppState::recheck_printer(cx)
AppState::recheck_devices(cx)
AppState::report_data() -> ReportData
```

Write methods must be called only from a confirmation handler. The existing dialogs remain the consent boundary.

## 10. Page wiring

| Page | State | Actions |
|---|---|---|
| `HomePage` | `Entity<AppState>`, observe | Refresh all; navigate to screen; no update CTA |
| `SystemInfoPage` | System resource | Copy report; write report |
| `SecurityPage` | Security resource | Confirm; call `set_firewall` or `set_auto_lock` |
| `DiskCleanerPage` | Disk resource, local `BTreeSet<CleanupKind>` | Rescan; confirm; `clean_disk` |
| `PerformancePage` | Performance resource | Observe route; activate/deactivate polling |
| `DevicesPage` | Devices resource | Test audio; recheck printer; recheck all |
| `AppShell` | Six page views | No change beyond page count |

Rendering rules:

- Loading uses the resource load state, not a local `checking` bool.
- Error text comes from `ServiceError::user_message()`, never `Display`.
- Keep last data visible during refresh.
- No business logic in `render`.

## 11. Error mapping

| Error | User text |
|---|---|
| `Unavailable` | "Tidak tersedia di perangkat ini" |
| `PermissionDenied` | "Izin diperlukan untuk mengubah pengaturan ini" |
| `NotFound` | "Data tidak ditemukan di perangkat ini" |
| `Timeout` | "Pemeriksaan terlalu lama. Coba lagi" |
| `ParseFailed` | "Data tidak bisa dibaca. Menampilkan data terakhir" |
| `CommandFailed` | "Pemeriksaan gagal. Coba lagi" |
| `Io` | "Berkas sistem tidak bisa dibaca" |
| `MutationBusy` | "Tunggu proses lain selesai" |
| `PartialClean` | result message with freed size and failed categories |

Internal errors retain source chains through `thiserror`. Logs go through `tracing`; UI text never includes raw stderr, paths from untrusted input, or command lines.

## 12. Safety and permissions

- Development: run no write command. `ufw enable/disable`, `gsettings set`, `kwriteconfig6`, `apt-get clean`, `journalctl --vacuum`, `gio trash --empty`, and every helper or `pkcheck` call are forbidden during implementation.
- Tests use fake services and fixtures. Parser tests never spawn a process.
- Runtime writes happen only after explicit user confirmation.
- Runtime writes use fixed argv. No shell, no string concatenation, no environment expansion.
- Validate every path against an allowlist, then canonicalize before deletion.
- Do not follow symlinks during cleanup.
- Root operations go through `aurora-center-helper`, a systemd service running the same binary with `--privileged-helper`. The app never runs as root.
- The helper listens on `/run/aurora-center/helper.sock`, verifies `SO_PEERCRED` on every connection, and accepts a fixed request allowlist.
- `pkcheck --action-id org.aurora.center.manage --process <pid>,<start>,<uid>` authorizes the calling process once per login session. The helper caches the grant per uid and `/run/user/<uid>` identity.
- Do not ask for or store passwords. Polkit owns the system dialog.
- Re-read system state after every write.
- Do not auto-write on login, startup, or page load.
- No mutation while another mutation is running.

## 13. Official references

| Feature | Reference |
|---|---|
| OS identity | `os-release(5)`, <https://www.freedesktop.org/software/systemd/man/latest/os-release.html> |
| Procfs | `proc(5)`, <https://man7.org/linux/man-pages/man5/proc.5.html> |
| Thermal sysfs | <https://docs.kernel.org/driver-api/thermal/sysfs-api.html> |
| hwmon sysfs | <https://docs.kernel.org/hwmon/sysfs-interface.html> |
| XDG base paths | <https://specifications.freedesktop.org/basedir-spec/latest/> |
| Trash | <https://specifications.freedesktop.org/trash-spec/latest/> |
| UFW | `ufw(8)` and `ufw status verbose` |
| Screen lock | KDE KScreenLocker configuration docs; GSettings `org.gnome.desktop.screensaver` |
| Polkit | `pkcheck(1)`, `polkit(8)`, <https://polkit.pages.freedesktop.org/polkit/> |
| Helper service | `systemd.service(5)`, `systemd.exec(5)` |
| Disk tools | `df(1)`, `du(1)` |
| Journal cleanup | `journalctl(1)` |
| NetworkManager | `nmcli(1)` |
| BlueZ | `bluetoothctl(1)` |
| CUPS | `lpstat(1)` |
| USB | `lsusb(8)` |

Local verification may use read-only commands only: `ufw status`, `df`, `du` on safe paths, `cat /proc/...`, `cat /sys/...`, `lscpu`, `lsblk`, `lspci`, `pactl info`, `wpctl status`, `nmcli`, `bluetoothctl show`, `lpstat -p`, `lsusb`.

## 14. Dependencies

Current `Cargo.toml` has only `gpui-kit`.

Required by the project guidelines:

| Crate | Purpose |
|---|---|
| `thiserror` | Typed errors in `services/` |
| `tracing` | Internal logging with source chains |
| `tracing-subscriber` | Log initialization in `main.rs` |

These additions require approval before B0. No async runtime, serde, regex, libc, or system-information crate is planned. Parsing uses std, procfs, sysfs, and fixed local commands.

## 15. Tests

Unit tests:

- Parsers: `os-release`, `/proc/meminfo`, thermal zones, `df`, `du`, `ufw status`, `gsettings`, DRM status, `lpstat`, `nmcli`, USB.
- Disk segment clamping and zero-size paths.
- Cleanup path validation: rejects home root, `/`, `/usr`, `/var`, nested paths, and symlinks.
- Device presence mapping to status.
- `ServiceError::user_message` for every variant.
- `Resource` transitions: success, failure keeps old value, revision rejects stale result.
- Mutation serialization and duplicate-click rejection.
- Health score for five statuses.

Service tests:

- Fake `Services` for `AppState` orchestration.
- No test executes a write command.
- Read-only integration tests are opt-in and must skip missing tools.

Verification:

- `cargo fmt`
- `cargo check`
- `cargo clippy --all-targets -- -D warnings`
- Token check from `.ai/guidelines/frontend/tokens.md` remains clean.
- Never `cargo run`.

## 16. Milestones

| Milestone | Content | Done when |
|---|---|---|
| B0 | Delete Update feature; remove auto-update toggle; reduce routes/pages to six; rebalance Home to five cards | Builds; no update/repository symbol remains; security has two toggles |
| B1 | Dependency approval; `ServiceError`, process runner, service traits, `Resource<T>`, `AppState` skeleton | Fake services drive one page; no write command executes |
| B2 | System service and Info Sistem wiring | Real read-only system data renders; missing values show "Tidak tersedia" |
| B3 | Security service read; firewall and auto-lock writes behind confirmation | Read works; write adapters covered by fake tests; no write run in dev |
| B4 | Disk service usage and cleanable scan; safe clean behind confirmation | Real sizes render; fake tests reject unsafe paths |
| B5 | Performance service and route-scoped 3-second polling | Real sensors; missing sensor is unavailable; poll stops off-screen |
| B6 | Device probes and actions | Seven cards from real probes; audio and printer actions wired |
| B7 | Home aggregation and report with all screen statuses | Home reads one state; report includes every remaining status |
| B8 | Remove all sample data from production, cleanup, full test and lint pass | No `sample()` call in pages; clippy clean |

## 17. Open decisions

- Five health weights. Proposed: Security 30, Storage 25, Performance 20, Devices 15, System 10. Requires approval.
- Home "Info Sistem" status when optional fields are missing: proposed `Safe` if the core record loaded.
- Disk segment formula and how much `du` work is acceptable on first load.
- Keep "Cache paket sistem" cleanup even though software management moved to another app.
- Device mapping for printers: absent printer as `Attention`, unsupported hardware as `Unavailable`.
- Install paths for `packaging/aurora-center-helper.service` and `packaging/org.aurora.center.policy`.
- Report destination: XDG documents directory or home.
