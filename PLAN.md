# Aurora Center Implementation Plan (Linux, GPUI + GPUI Kit)

## 1. Scope

- Target Linux only (Wayland/X11); no macOS or Windows code.
- Design sources: `APP.md` and `reference/*.png` (18 images, light and dark themes).
- Deliverable for this phase: a runnable desktop app with seven screens and two repository dialogs, light/dark themes, and mock data first.
- Out of scope: backup, fleet management, old-kernel cleanup, temperature history charts, IT admin integration.

## 2. Environment prerequisites (blocking)

| Item | Current state | Required |
|---|---|---|
| Rust | `rustc 1.75.0` | ≥ 1.100 (gpui-pre-macros 0.3.16 uses `str::trim_prefix`) |
| Cargo | 1.75.0 | follows the new toolchain |
| Crate cache | empty | download `gpui-kit = "0.13.0"` |
| System libraries | not checked yet | `gcc g++ clang libfontconfig-dev libwayland-dev libwebkit2gtk-4.1-dev libxkbcommon-x11-dev libx11-xcb-dev libssl-dev libzstd-dev libasound2-dev vulkan-validationlayers libvulkan1` (Ubuntu 24.04) |

Step 0: install toolchain ≥ 1.100, then verify `cargo --version`, `pkg-config --version`, and the Vulkan driver.

## 3. Project foundation

### 3.1 `Cargo.toml`

- Add `gpui-kit = "0.13.0"` (default features: `component`, `assets`, `x11`, `web-threads`).
- Add lints per `.ai/guidelines/rust.md` (`unsafe_code = "forbid"`, `unwrap_used`, `expect_used`, `all`, `pedantic`).
- Dependency and lint changes require your approval (AGENTS rules).

### 3.2 File structure

```text
src/
  main.rs                 # application() + init(cx) + open_window
  app.rs                  # AppShell: Sidebar + active route content
  routes.rs               # Route enum + title + render
  actions.rs              # actions! (navigate, refresh, dialogs)
  theme/
    tokens.rs             # indigo/zinc palette, light+dark semantics, space, radius, font
    apply.rs              # push tokens into the gpui-kit Theme
  providers/
    router.rs             # Router global
    app_state.rs          # AppState global (mock data + status)
    theme.rs              # light/dark mode
  components/
    ui/
      button.rs           # AppButton
      card.rs             # AppCard
      status.rs           # StatusDot + StatusLabel (Safe/Attention/Problem/Unavailable)
      section_title.rs
      kv_row.rs
      toggle_row.rs       # settings row with Switch
      source_tag.rs       # apt/Flatpak tag
      page_header.rs      # uppercase eyebrow + title + subtitle
    dashboard/
      summary_card.rs     # Beranda 3x2 cards
      health_ring.rs      # ProgressCircle + percentage
    update/
      update_row.rs
      update_filters.rs
    repository/
      repository_row.rs
    device/
      device_card.rs
      performance_card.rs
      disk_bar.rs
  pages/
    home.rs
    system_info.rs
    update.rs
    update/
      add_repository_dialog.rs
      manage_repository_dialog.rs
    security.rs
    disk_cleaner.rs
    performance.rs
    devices.rs
  lib/
    format.rs             # GB/MB sizes, durations, percentages
    health.rs             # health score (temporary formula)
    validators/repository.rs
  types/
    status.rs             # CheckStatus enum
    update.rs
    device.rs
    repository.rs
    system.rs
```

### 3.3 Theme (`theme/tokens.rs`)

- Palette: indigo 50/300/600/700 (Tailwind), zinc 50–950, green/orange/amber for status.
- Semantic roles: `background`, `foreground`, `card`, `card_foreground`, `muted`, `muted_foreground`, `primary`, `primary_foreground`, `border`, `sidebar`, `sidebar_active`, `success`, `warning`, `danger`, `info`.
- Scales: `space::{xxs,xs,sm,md,lg,xl,xxl}`, `radius::{sm,md,lg,card,full}`, `font_size::{xs,sm,base,lg,xl,display}`, `font_weight`.
- Light theme is the default; dark is a second semantic set chosen in one place.
- Outfit font from `assets/fonts/Outfit-*.ttf`; icons from `gpui_kit::component::IconName` (Lucide) or SVGs in `assets/icons/`.

### 3.4 Application shell

- `main.rs`: `application().with_assets(assets::Assets).run(|cx| { init(cx); theme::apply::apply(...); open_window(WindowOptions::default(), cx, |_, cx| cx.new(AppShell::new)) })`.
- `AppShell`: `Sidebar` with seven items (Beranda, Info Sistem, Update, Keamanan, Pembersih Disk, Suhu & Performa, Perangkat) plus a `flex_1()` content area.
- Active item: tonal indigo background, not a leading border (design guides).
- Global router; navigation through `Router::navigate(Route::X, cx)`.
- Window title per route.

## 4. Shared components (priority 1)

| Component | gpui-kit used | Notes |
|---|---|---|
| `StatusLabel` | `Marker` or manual dot | colored dot + text; color is not the only signal |
| `AppCard` | `div` + radius/border tokens | used by every card |
| `AppButton` | `Button` + `ButtonVariants` | variants `Default`, `Primary`, `Outline`, `Ghost`, `Danger` |
| `ToggleRow` | `Switch` | controlled `checked` + `on_change` |
| `Checkbox` | `Checkbox` | table rows and cleaner categories |
| `SourceTag` | `Badge` | neutral apt, light indigo Flatpak |
| `UpdateTable` | `table::Table` / `DataTable` | select-all header checkbox, 6 columns |
| `RepositoryDialog` | `window.open_dialog(...)` + `WindowExt` | one `Root` per window |
| `HealthRing` | `ProgressCircle` | large number, weight 300 |
| `DiskBar` | segmented `div` | widths from data, category color tokens |
| `PerformanceCard` | `Progress` + `Icon` | large number + bar |
| `DeviceCard` | `AppCard` + `Icon` | status + optional action |
| `PageHeader` | `Label`/`div` | uppercase eyebrow, weight-500 title |

Rule: pages and `components/{group}/` import only from `components/ui/`, never from `gpui_kit::component` directly. Every repeated component uses a stable domain-derived `ElementId` (e.g. `("update-row", package.name)`).

## 5. Data and state

- `AppState` global holds typed mock data: `SystemInfo`, `Vec<UpdateItem>`, `SecuritySettings`, `DiskUsage`, `Vec<CleanableCategory>`, `PerformanceSnapshot`, `Vec<DeviceStatus>`, `Vec<Repository>`.
- Domain enums: `CheckStatus { Safe, Attention, Problem, Unavailable }`, `UpdateSource { Apt, Flatpak }`, `UpdateKind { Security, Regular }`, `DeviceKind`.
- Screens only read state and dispatch actions. No business logic in `render`.
- Scans/checks run through `cx.spawn` or `cx.background_spawn`, the `Task` is stored, and `cx.notify()` runs when done. Mock delay 400–800 ms so loading states are visible.
- Unavailable data maps to `CheckStatus::Unavailable` with the text "Tidak tersedia di perangkat ini", not an error.

## 6. Screen order

### 6.1 Info Sistem (System Info)

- Main card: Aurora logo (`img`), "AuroraOS", version, Ubuntu base; buttons "Buat laporan untuk admin IT" (primary) and "Salin info" (outline).
- Two-column grid: "Perangkat lunak" and "Perangkat keras" using `kv_row` (muted label left, bold value right).
- Actions: text report = system info summary + status of every screen; copy via gpui-kit `Clipboard`.
- Missing values render as "Tidak tersedia".

### 6.2 Update

- Header: UPDATE eyebrow, title "5 update tertunda", subtitle "2 di antaranya update keamanan. Update otomatis aktif.", buttons "Tambah repositori" and "Kelola repositori".
- Filters: Semua 5 / apt 3 / Flatpak 2 (segmented `TabBar` or selectable buttons) + text button "Periksa sekarang".
- Table: per-row checkbox, tri-state select-all header, columns Paket, Versi, Sumber, Jenis, Ukuran, Waktu.
- Footer: "3 dipilih · 142 MB", estimated time, primary button "Pasang yang dipilih" (disabled at zero selected).
- States: loading, empty, offline (friendly message + last data), error "another app is using the updater".
- Restart warning when the flag is set.

### 6.3 Keamanan (Security)

- Header "Hampir semua terlindungi" / "Satu pengaturan belum aktif", section label PERLINDUNGAN.
- Three `ToggleRow`s with dividers: Firewall, Update keamanan otomatis, Kunci layar otomatis (amber warning text while off).
- System-changing toggles ask for confirmation first; password via the standard system dialog (mock version: confirmation only).

### 6.4 Pembersih Disk (Disk Cleaner)

- Header "348 GB terpakai", "dari 512 GB · sisa 164 GB".
- Segmented `DiskBar` + legend Sistem/Dokumen dan berkas/Aplikasi/Cache.
- Section "BISA DIBERSIHKAN": five checkbox rows with sizes, dividers between rows.
- Footer bar: note "Dokumen, Unduhan, dan Desktop tidak pernah disentuh.", "2,4 GB dipilih", button "Bersihkan".
- Flow: scan → show sizes → confirm (`AlertDialog`) → clean → result notification. Disk thresholds map to Attention/Problem.

### 6.5 Beranda (Home)

- Main card: `HealthRing` 92%, summary title, "Kesehatan sistem 92% · diperiksa hari ini pukul 09.41", primary button "Pasang 5 update", action "Periksa ulang" (ghost Button, not Link).
- 3×2 `SummaryCard` grid: Update, Keamanan, Penyimpanan, Suhu dan performa, Perangkat, Info Sistem. Light-indigo icon tile, chevron, title, one-line summary, status.
- While checking: per-card skeleton/spinner. When all safe: positive message, primary button hidden.
- Health score from `lib/health.rs`; temporary weights 25/25/20/15/15 (flagged as open).

### 6.6 Suhu & Performa (Temperature & Performance)

- Header "Semua dalam batas normal", "Diperbarui setiap 3 detik".
- Four cards: Suhu CPU, Suhu GPU, Penggunaan RAM, Penggunaan disk. Each: icon, label, large number + unit, `Progress`, status caption.
- Missing sensor renders "Tidak tersedia di perangkat ini". No GPU renders an "Unavailable" card (kept for grid consistency).
- Timer runs only while the screen is open (`cx.spawn_in` + active-route check); the Task is cancelled on navigation.

### 6.7 Perangkat (Devices)

- Header "6 dari 7 perangkat terdeteksi" + summary.
- Row 1: Layar, Audio, Kamera, Jaringan. Row 2: Bluetooth, Printer, USB.
- Each card: icon, name, description, status; actions "Tes suara" (Audio), "Cari lagi" (Printer).
- Full-width primary button "Periksa ulang semua perangkat".

### 6.8 Repository dialogs

- **Tambah repositori**: PPA / Baris apt segmented control, address input (placeholder `ppa:nama-pengguna/nama-ppa`, example below), GPG key input + file picker, checkbox "Perbarui daftar paket setelah ditambahkan" on by default, third-party `Alert` warning, footer Batal / Tambah repositori.
- Validation in `lib/validators/repository.rs`: empty address, malformed PPA, invalid apt URL. Per-field errors below inputs.
- **Kelola repositori**: rows with Switch, name, address, apt/Flatpak tag, ghost Hapus button. System repos show a "Sistem" label and no delete button. "Tambah repositori" link on the left footer; Batal / Simpan perubahan on the right.
- Both dialogs open through `window.open_dialog(...)`; form state belongs to the dialog entity, not hidden state.

## 7. Presentation format

- Indonesian locale numbers: `348 GB`, `2,4 GB`, `54°C`, `±1,5 mnt`, `09.41`.
- `lib/format.rs` is pure with unit tests: bytes to GB/MB, duration, percentage, time.
- Uppercase only for eyebrows/sections, never buttons.
- No raw colors outside `src/theme/`.

## 8. Tests and verification

- Unit tests: `lib/format.rs`, `lib/health.rs`, `lib/validators/repository.rs`, update selection state transitions, cleaner categories.
- gpui tests (`#[gpui_kit::test]`) at minimum: switch toggle changes state, table select-all, add-repo dialog rejects an empty address.
- Every change: `cargo fmt`, `cargo check`, `cargo clippy --all-targets -- -D warnings`.
- Token check: the `rg` command in `.ai/guidelines/frontend/tokens.md` must print nothing.
- Never run `cargo run` (AGENTS rule); visual smoke testing is done by you.

## 9. Milestones

| Milestone | Content | Done when |
|---|---|---|
| M0 | Toolchain + `gpui-kit` + theme + sidebar shell + router | window opens, 7 routes navigate, light/dark themes |
| M1 | Shared components (`AppCard`, `StatusLabel`, `ToggleRow`, `AppButton`, `PageHeader`) | used by at least one example screen |
| M2 | Info Sistem | data renders, "Tidak tersedia" correct |
| M3 | Update (table + filters + footer) | select-all, size totals, disabled button correct |
| M4 | Keamanan | controlled toggles + confirmation |
| M5 | Pembersih Disk | scan → confirm → result flow |
| M6 | Beranda | score, 6 cards, loading/safe states |
| M7 | Suhu & Performa | timer alive only on this screen |
| M8 | Perangkat | 7 cards + recheck |
| M9 | Add/Manage repository dialogs | validation + system repos cannot be deleted |
| M10 | Polish | accessibility pass, both themes, `clippy -D warnings` clean |

After M5 the minimum slice is met (Beranda, Info Sistem, Update, Keamanan, Pembersih Disk).

## 10. Risks and open decisions

- **Toolchain**: Rust 1.75 cannot build `gpui-kit` 0.13 (edition 2024). Upgrade is required before M0.
- **Component APIs**: verify signatures against `https://gpui-kit.com/component/{name}.md` during implementation; never guess (e.g. `ProgressCircle::new("id").value(92.0)`).
- **Undecided** (from APP.md): health score formula, disk/temperature thresholds, whether update installation is active or status-only, repository admin restriction, auto-open at login. The plan uses temporary values centralized in `lib/health.rs` and `theme/tokens.rs`.
- **Real data**: Linux system probing comes later (after the UI). Mock typed data first so the UI can be completed.
- **Outfit font**: the font files are not in `assets/` yet; add them or use the platform UI font until available.
