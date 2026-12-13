# Aurora Center

Aurora Center adalah aplikasi control center untuk AuroraOS. Tujuannya menjawab satu pertanyaan bagi pengguna awam: **"Apakah komputer saya aman dan siap kerja?"**

## Prinsip Produk

- **Bahasa sederhana**: tidak ada istilah teknis di layar utama. Contoh: tulis "Firewall aktif", bukan nama perintah atau layanan.
- **Satu masalah, satu tindakan**: setiap masalah punya satu tombol perbaikan atau satu kalimat penjelasan.
- **Aman secara default**: tidak ada aksi yang mengubah sistem tanpa konfirmasi, dan tidak ada yang menyentuh file pribadi pengguna.
- **Tahan terhadap data yang tidak ada**: jika suatu data tidak tersedia di perangkat (misalnya sensor suhu di mesin virtual), tampilkan "Tidak tersedia di perangkat ini", bukan error.
- **Konsisten dengan branding Aurora**: palet warna, ikon, dan tema terang sebagai default.

## Gaya Visual

- **Referensi**: Tailwind CSS (skala warna dan jarak), shadcn/ui (komponen netral dan bersih), dan Laravel Filament (sidebar, kartu, dan tabel).
- **Warna aksen**: indigo (Tailwind). Indigo-600 untuk tombol utama dan elemen aktif, indigo-50/indigo-700 untuk menu aktif di tema terang, dan indigo-300 untuk teks aksen di tema gelap.
- **Tipografi**: font Outfit. Judul halaman bobot 500, angka besar bobot 300, label kecil huruf kapital dengan jarak antarhuruf.
- **Tema**: terang dan gelap. Tema terang menjadi default.
- **Komponen**: kartu sebagai pembungkus informasi (bukan daftar vertikal berlatar abu-abu), tombol geser (toggle) untuk pengaturan on/off, tabel untuk data yang bisa dipilih, dan dialog modal untuk aksi yang butuh input.
- **Sidebar**: tujuh menu dengan ikon, dengan item aktif berlatar indigo tonal.

## Status Standar

Semua pengecekan memakai status yang sama di seluruh aplikasi:

| Status | Arti | Contoh |
|---|---|---|
| Aman | Tidak perlu tindakan | Firewall aktif |
| Perlu perhatian | Sebaiknya ditangani | Ada 5 update tertunda |
| Bermasalah | Perlu ditangani segera | Ruang disk hampir penuh |
| Tidak tersedia | Data tidak bisa dibaca di perangkat ini | Kamera tidak ada di komputer ini |

Status ditampilkan dengan titik berwarna dan teks. Setiap hasil pengecekan memuat: judul, penjelasan singkat, status, dan (jika ada) satu tombol perbaikan.

## Daftar Screen

1. Beranda
2. Info Sistem
3. Update (dengan dialog Tambah repositori dan Kelola repositori)
4. Keamanan
5. Pembersih Disk
6. Suhu dan Performa
7. Pengecekan Perangkat

---

## 1. Beranda

**Tujuan**: memberi gambaran kondisi komputer dalam sekali lihat.

**Fitur**
- Kartu utama berisi **lingkaran persentase "Kesehatan sistem"**, kalimat ringkasan kondisi (misalnya "Ada 1 hal yang perlu diperhatikan"), waktu pemeriksaan terakhir, tombol aksi utama (misalnya "Pasang 5 update"), dan tautan "Periksa ulang".
- Enam kartu ringkasan dalam grid 3×2: Update, Keamanan, Penyimpanan, Suhu dan performa, Perangkat, dan Info Sistem. Setiap kartu berisi ikon, ringkasan satu baris, dan status. Klik kartu untuk masuk ke screen terkait.

**Kondisi khusus**
- Saat pengecekan berjalan: tampilkan indikator memuat per kartu, bukan satu layar kosong.
- Jika semua aman: kalimat ringkasan berubah menjadi pesan positif dan tombol aksi utama disembunyikan.

**Perlu diputuskan**: rumus persentase kesehatan sistem (bobot update, keamanan, penyimpanan, suhu, dan perangkat).

---

## 2. Info Sistem

**Tujuan**: menampilkan identitas dan spesifikasi komputer dengan tampilan yang mirip halaman "About" di KDE dan Ubuntu, serta memudahkan pengguna meminta bantuan.

**Fitur**
- **Kartu utama**: logo Aurora, nama AuroraOS, versi, dan basis Ubuntu LTS. Di sisinya ada tombol "Buat laporan untuk admin IT" dan "Salin info".
- **Kartu Perangkat lunak**: sistem operasi, basis Ubuntu, versi KDE Plasma, KDE Frameworks, Qt, kernel, dan sistem jendela (Wayland atau X11).
- **Kartu Perangkat keras**: nama host, prosesor, memori, kartu grafis, penyimpanan, produsen, dan model perangkat.
- **Laporan untuk admin IT**: satu berkas teks berisi info sistem dan status semua screen.

**Kondisi khusus**
- Data yang tidak terbaca (misalnya model perangkat di mesin virtual) ditampilkan sebagai "Tidak tersedia".

---

## 3. Update

**Tujuan**: memastikan sistem selalu mendapat pembaruan, terutama pembaruan keamanan, dan memberi kontrol atas update mana yang dipasang.

**Fitur**
- **Tabel update** dengan kotak centang per baris dan satu kotak "pilih semua" di header. Kolom: paket, versi, sumber, jenis, ukuran, dan perkiraan waktu.
- **Sumber paket**: apt atau Flatpak, ditampilkan sebagai label.
- **Jenis**: Keamanan atau Biasa.
- **Filter**: Semua, apt, dan Flatpak, dengan jumlah per sumber.
- **Ringkasan pilihan**: jumlah paket yang dipilih, total ukuran unduhan, dan perkiraan waktu unduh dan pasang.
- **Aksi**: "Pasang yang dipilih" dan "Periksa sekarang".
- **Repositori**: tombol "Tambah repositori" dan "Kelola repositori" (dialog dijelaskan di bawah).
- **Status**: jumlah update tertunda, jumlah update keamanan, dan status update otomatis.
- **Peringatan restart**: tampil jika komputer perlu dimulai ulang setelah update.

**Dialog: Tambah repositori**
- Pilihan tipe: PPA atau baris apt.
- Kolom alamat repositori (misalnya `ppa:nama-pengguna/nama-ppa`) dengan contoh singkat.
- Kolom kunci penandatangan (GPG): tempel URL atau pilih berkas kunci.
- Opsi "Perbarui daftar paket setelah ditambahkan" (aktif secara default).
- Peringatan: repositori pihak ketiga dapat memengaruhi keamanan sistem, tambahkan hanya dari sumber tepercaya.
- Tombol: "Batal" dan "Tambah repositori".

**Dialog: Kelola repositori**
- Daftar repositori dengan tombol geser aktif/nonaktif, nama, alamat, jenis (apt atau Flatpak), dan tombol "Hapus".
- Repositori sistem (misalnya Ubuntu Main dan Ubuntu Security) ditandai "Sistem": tidak bisa dihapus.
- Tautan "Tambah repositori" di dasar dialog.
- Tombol: "Batal" dan "Simpan perubahan".

**Kondisi khusus**
- Tidak ada koneksi internet: tampilkan pesan ramah dan tetap tampilkan data terakhir.
- Proses update sedang dipakai aplikasi lain: jelaskan dan sarankan mencoba lagi.
- Repositori gagal ditambahkan (alamat tidak valid atau kunci tidak cocok): tampilkan penyebab dalam bahasa sederhana.
- Perkiraan waktu dihitung dari ukuran unduhan dan kecepatan jaringan, jadi bisa berubah.

**Tahap lanjut**
- Jadwal update yang bisa diatur pengguna.
- Mode admin untuk membatasi penambahan repositori.

---

## 4. Keamanan

**Tujuan**: memastikan standar keamanan dasar AuroraOS terpenuhi tanpa pengguna perlu memahami konfigurasinya.

**Fitur**
- **Firewall**: tombol geser aktif atau tidak.
- **Update keamanan otomatis**: tombol geser aktif atau tidak.
- **Kunci layar otomatis**: tombol geser aktif atau tidak, dengan penjelasan lama jeda sebelum terkunci dan peringatan jika belum aktif.

**Kondisi khusus**
- Aksi yang mengubah sistem meminta konfirmasi dan kata sandi pengguna lewat dialog sistem standar.

**Tahap lanjut**
- Daftar port yang terbuka.
- Daftar akun pengguna dan hak aksesnya (untuk admin).
- Informasi enkripsi disk dan restart tertunda (saat ini restart tertunda dilaporkan di screen Update).

---

## 5. Pembersih Disk

**Tujuan**: membebaskan ruang penyimpanan dengan aman.

**Fitur**
- **Ringkasan ruang**: total terpakai, sisa, dan batang bersegmen (sistem, dokumen dan berkas, aplikasi, cache).
- **Kategori yang bisa dibersihkan**, masing-masing dengan ukuran dan kotak centang:
  - Cache aplikasi pengguna
  - Gambar pratinjau (thumbnail)
  - Tempat sampah
  - Cache paket sistem
  - Log sistem lama
- **Bilah aksi di bawah**: total ukuran yang dipilih dan tombol "Bersihkan".
- **Alur aman**: pindai, tampilkan ukuran per kategori, konfirmasi, lalu bersihkan.
- **Hasil**: pesan berisi jumlah ruang yang berhasil dibebaskan.
- **Peringatan ruang**: status Perlu perhatian saat sisa ruang menipis dan Bermasalah saat hampir penuh (batas angka ditentukan tim).

**Aturan keselamatan**
- Folder pribadi seperti Dokumen, Unduhan, dan Desktop tidak pernah disentuh.
- Tidak ada penghapusan tanpa konfirmasi.

**Tahap lanjut**
- Daftar file terbesar.
- Pembersihan kernel lama (risikonya lebih tinggi, jadi ditunda).

---

## 6. Suhu dan Performa

**Tujuan**: membantu pengguna mengetahui apakah komputer sedang terlalu panas atau terlalu berat bekerja.

**Fitur**: empat kartu, tanpa grafik. Setiap kartu berisi ikon, angka besar, bilah proporsi, dan keterangan status.
- **Suhu CPU**
- **Suhu GPU**
- **Penggunaan RAM**: terpakai dari total, dengan persentase.
- **Penggunaan disk**: terpakai dari total, dengan persentase.
- **Tingkat suhu**: normal, hangat, panas, dengan penjelasan satu kalimat dan saran sederhana (misalnya menutup aplikasi yang tidak dipakai).
- **Pembaruan berkala**: data diperbarui hanya saat screen terbuka.

**Kondisi khusus**
- Perangkat tanpa sensor suhu atau mesin virtual: kartu suhu menampilkan "Tidak tersedia di perangkat ini".
- Komputer tanpa GPU terpisah: kartu suhu GPU disembunyikan atau ditandai tidak tersedia.

**Tahap lanjut**
- Baterai (persentase, status mengisi, perkiraan sisa waktu) untuk laptop.
- Beban CPU.
- Riwayat suhu dalam bentuk grafik.

---

## 7. Pengecekan Perangkat

**Tujuan**: memastikan perangkat pendukung kerja terdeteksi dan berfungsi.

**Fitur**: setiap perangkat ditampilkan sebagai kartu berisi ikon, nama, keterangan, dan status. Tujuh kartu disusun dalam dua baris (4 dan 3). Tombol **"Periksa ulang semua perangkat"** berada di bawah dan memanjang penuh.

| Perangkat | Yang ditampilkan | Aksi |
|---|---|---|
| Layar | Resolusi dan jumlah monitor | - |
| Audio | Perangkat suara keluar dan masuk | Tes suara |
| Kamera | Terdeteksi atau tidak | - |
| Jaringan | Terhubung atau tidak, kekuatan sinyal Wi-Fi | - |
| Bluetooth | Aktif atau tidak, perangkat terpasang | - |
| Printer | Terdeteksi atau tidak | Cari lagi |
| USB | Perangkat yang sedang terhubung | - |

**Kondisi khusus**
- Perangkat tidak ditemukan: tampilkan satu langkah sederhana (misalnya "Pastikan kabel terpasang").
- Perangkat yang memang tidak ada di komputer ini (misalnya kamera pada desktop) ditampilkan sebagai "Tidak tersedia", bukan Bermasalah.

---

## Prioritas Pengerjaan

| Prioritas | Screen | Alasan |
|---|---|---|
| 1 | Komponen bersama (status, kartu, tabel, tombol geser, dialog) | Dipakai semua screen |
| 2 | Info Sistem | Paling sederhana, hanya membaca data |
| 3 | Update dan Keamanan | Inti nilai jual dan standar prod ready |
| 4 | Pembersih Disk | Nilai nyata bagi pengguna, aksinya perlu hati-hati |
| 5 | Beranda | Butuh data dari screen sebelumnya |
| 6 | Suhu dan Performa | Bergantung pada perangkat |
| 7 | Pengecekan Perangkat | Variasi perangkat paling banyak |
| 8 | Dialog repositori (Tambah dan Kelola) | Fitur lanjutan di screen Update, bisa menyusul setelah tabel update berjalan |

**Potongan minimum jika waktu terbatas**: Beranda, Info Sistem, Update (tabel tanpa dialog repositori), Keamanan, dan Pembersih Disk. Suhu dan Pengecekan Perangkat bisa dirilis dalam versi dasar.

## Di Luar Cakupan Versi Ini

- Backup otomatis
- Manajemen printer lengkap
- Remote support
- Manajemen banyak komputer sekaligus (fleet)
- Penghapusan kernel lama dan file besar
- Grafik riwayat suhu dan informasi baterai (tahap lanjut)

## Pertanyaan Terbuka

- Rumus persentase kesehatan sistem di Beranda.
- Batas angka untuk peringatan ruang disk dan suhu.
- Apakah tombol pasang update dibuat aktif di versi pertama atau hanya menampilkan status.
- Apakah penambahan repositori dibatasi hanya untuk admin IT.
- Apakah Aurora Center dibuka otomatis saat login pertama atau hanya disematkan di panel bawah.
