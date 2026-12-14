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

- Linux x86-64 dengan Wayland atau X11
- Ubuntu 24.04 atau distro dengan glibc yang kompatibel

## Instal dari Release

1. Buka [halaman Release](https://github.com/XniceCraft/aurora-center/releases/latest) dan unduh `aurora-center-linux-x86-64.zip`.
2. Ekstrak arsip:

```bash
unzip aurora-center-linux-x86-64.zip -d aurora-center
```

3. Pasang aplikasi dan helper sistem:

```bash
sudo install -Dm755 aurora-center/aurora-center /usr/bin/aurora-center
sudo install -Dm644 aurora-center/org.aurora.center.desktop /usr/share/applications/org.aurora.center.desktop
sudo install -Dm644 aurora-center/org.aurora.center.png /usr/share/icons/hicolor/512x512/apps/org.aurora.center.png
sudo install -Dm644 aurora-center/aurora-center-helper.service /usr/lib/systemd/system/aurora-center-helper.service
sudo install -Dm644 aurora-center/org.aurora.center.policy /usr/share/polkit-1/actions/org.aurora.center.policy
sudo systemctl daemon-reload
sudo systemctl enable --now aurora-center-helper
```

4. Jalankan aplikasi:

```bash
aurora-center
```

Untuk memperbarui, unduh rilis terbaru dan ulangi langkah 2–4.

## Helper Sistem

Helper privileged menangani tindakan yang memerlukan hak akses administrator, seperti mengubah firewall, membersihkan cache paket sistem, dan memadatkan log sistem. Autentikasi dilakukan melalui kebijakan Polkit `org.aurora.center.manage`.

Tanpa helper, aplikasi tetap bisa dibuka, tetapi tindakan yang memerlukan hak akses akan gagal atau menampilkan status tidak tersedia. Untuk menonaktifkannya:

```bash
sudo systemctl disable --now aurora-center-helper
```

## Konfigurasi

Pengaturan disimpan di `~/.config/aurora-center/config.ini` (mengikuti `XDG_CONFIG_HOME`).

```ini
[appearance]
theme = light
```

Nilai `theme` yang didukung: `light` dan `dark`. Tema dapat diubah langsung dari tombol di sidebar.

## Laporan

Tombol **Buat laporan untuk admin IT** pada layar Info Sistem menulis berkas `aurora-center-report.txt` ke folder Dokumen pengguna (atau folder home bila Dokumen tidak tersedia). Tombol **Salin info** menyalin ringkasan yang sama ke clipboard.
