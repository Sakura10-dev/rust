# Belajar Rust 🦀

Repositori dokumentasi perjalanan belajar bahasa pemrograman **Rust** di sistem operasi Debian Linux menggunakan editor **Zed** (dengan mode navigasi Vim).

## 📂 Struktur Proyek

Proyek ini dikelola menggunakan **Cargo** dengan menu utama terpusat sekaligus mendukung eksekusi program secara terpisah:

```text
belajar_rust/
├── Cargo.toml                  # Konfigurasi proyek & default-run
├── README.md                   # Dokumentasi repositori
└── src/
    ├── main.rs                 # Menu utama interaktif (memanggil semua modul)
    └── bin/
        ├── perhitungan.rs      # Program kalkulator mini (input I/O, match, if/else)
        └── perulangan.rs       # Program demo perulangan interaktif (for, while, loop)
```

## ✨ Materi & Fitur yang Sudah Dipelajari

1. **Dasar Sintaks & Input/Output (`std::io`)**
   * Penggunaan variabel *immutable* (`let`) dan *mutable* (`let mut`).
   * Membaca input pengguna dari terminal dengan `io::stdin().read_line()`.
   * Konversi dan validasi tipe data menggunakan `.trim().parse()`.
2. **Percabangan (`if / else` & `match`)**
   * *Pattern matching* (`match`) untuk menangani pilihan menu, operator aritmatika (`+`, `-`, `*`, `/`), serta validasi error input (`Ok` / `Err`).
   * Pengecekan kondisi pembagian dengan nol menggunakan `if / else`.
3. **Perulangan (`loop`, `while`, `for`)**
   * Validasi input berulang tanpa *crash* menggunakan `loop` dan `break`.
   * Iterasi rentang angka maju (`1..=5`) dan mundur (`.rev()`) dengan `for` serta `while`.
4. **Modularisasi Kode (`mod` & `#[path]`)**
   * Memisahkan setiap topik latihan ke file terpisah di dalam `src/bin/` dengan fungsi publik (`pub fn jalankan()`) agar tetap rapi dan dapat dipanggil dari `src/main.rs`.

## 🚀 Cara Menjalankan Proyek

Pastikan **Rust** dan **Cargo** sudah terinstal di sistemmu, lalu kloning repositori ini:

```bash
git clone https://github.com/Sakura10-dev/rust.git
cd rust
```

### 1. Menjalankan Menu Utama
Menjalankan `src/main.rs` secara otomatis (sudah diatur melalui `default-run` di `Cargo.toml`):
```bash
cargo run
```

### 2. Menjalankan Program Tertentu Secara Langsung
Kamu juga dapat menjalankan masing-masing file latihan di dalam `src/bin/` secara terpisah:

* **Program Perhitungan (Kalkulator):**
  ```bash
  cargo run --bin perhitungan
  ```
* **Program Perulangan (For & While):**
  ```bash
  cargo run --bin perulangan
  ```

## 🛠️ Lingkungan Pengembangan

* **OS:** Debian Linux
* **Editor:** Zed (Vim Mode aktif)
* **Toolchain:** `rustc`, `cargo`, `rust-analyzer`, `clippy`
