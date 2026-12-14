# Aurora Center

![Aurora Center](assets/logo.png)

Aurora Center adalah aplikasi desktop Linux untuk memeriksa kondisi komputer dalam sekali lihat: keamanan, penyimpanan, suhu dan performa, serta perangkat yang terhubung. Aplikasi ini dibuat untuk AuroraOS dengan antarmuka berbahasa Indonesia yang sederhana.

## Fitur

- **Beranda** — skor kesehatan sistem, ringkasan status tiap bagian, dan pintasan ke layar lain.
- **Info Sistem** — informasi perangkat lunak dan perangkat keras, tombol menyalin info, dan pembuatan laporan untuk admin IT.
- **Keamanan** — status dan pengaturan firewall serta kunci layar otomatis. Perubahan sistem meminta konfirmasi dan autentikasi Polkit.
- **Pembersih Disk** — ringkasan ruang penyimpanan, kategori yang bisa dibersihkan, pilihan per kategori, konfirmasi sebelum menghapus, dan hasil pembersihan.
- **Suhu & Performa** — suhu CPU/GPU, penggunaan RAM, dan penggunaan disk beserta statusnya. Data yang tidak tersedia di perangkat ditampilkan sebagai tidak tersedia, bukan error.
- **Perangkat** — status layar, audio, kamera, jaringan, Bluetooth, printer, dan USB. Aksi seperti tes audio atau pemeriksaan ulang printer tersedia bila didukung.
- **Tema terang dan gelap** dengan tata letak yang menyesuaikan ukuran jendela.

## Persyaratan

- Linux (target utama: Ubuntu/AuroraOS x86-64)
- Rust stable (edition 2024)
- Dependensi build di Ubuntu/Debian:

```bash
sudo apt-get install -y \
  libfontconfig-dev \
  libwayland-dev \
  libxkbcommon-dev \
  libxkbcommon-x11-dev \
  pkg-config
```

## Build dan Jalankan

```bash
git clone https://github.com/XniceCraft/aurora-center
cd aurora-center
cargo build --release --locked
./target/release/aurora-center
```

## Helper Sistem (Opsional)

Beberapa tindakan memerlukan hak akses administrator, misalnya mengubah firewall, membersihkan cache paket sistem, dan memadatkan log sistem. Helper privileged dan kebijakan Polkit disediakan di `packaging/`.

```bash
sudo install -Dm755 target/release/aurora-center /usr/bin/aurora-center
sudo install -Dm644 packaging/aurora-center-helper.service /usr/lib/systemd/system/aurora-center-helper.service
sudo install -Dm644 packaging/org.aurora.center.policy /usr/share/polkit-1/actions/org.aurora.center.policy
sudo systemctl daemon-reload
sudo systemctl enable --now aurora-center-helper
```

Tanpa helper, aplikasi tetap bisa dibuka, tetapi tindakan yang memerlukan hak akses akan gagal atau menampilkan status tidak tersedia.

## Konfigurasi

Pengaturan disimpan di `~/.config/aurora-center/config.ini` (mengikuti `XDG_CONFIG_HOME`).

```ini
[appearance]
theme = light
```

Nilai `theme` yang didukung: `light` dan `dark`. Tema dapat diubah langsung dari tombol di sidebar.

## Laporan

Tombol **Buat laporan untuk admin IT** pada layar Info Sistem menulis berkas `aurora-center-report.txt` ke folder Dokumen pengguna (atau folder home bila Dokumen tidak tersedia). Tombol **Salin info** menyalin ringkasan yang sama ke clipboard.

## Pengembangan

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Struktur utama:

```text
src/
  main.rs        # titik masuk aplikasi
  app.rs         # shell: sidebar dan area halaman
  pages/         # satu berkas per layar
  components/ui/ # komponen antarmuka
  services/      # pembacaan sistem, disk, perangkat, helper privileged
  providers/     # state aplikasi dan router
  theme/         # token warna, ukuran, dan tata letak
assets/
  logo.png
packaging/
  aurora-center-helper.service
  org.aurora.center.policy
```
