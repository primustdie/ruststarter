# 🦀 Day 01: Pengenalan Rust

> **Target hari ini:** kamu paham apa itu program dan bahasa pemrograman, Rust sudah terinstall di komputermu, dan kamu berhasil menjalankan program pertamamu, lengkap dengan test pertamamu.
>
> ⏱️ Perkiraan waktu: 2–3 jam. Hari ini ringan, jadi santai saja.

## Daftar Isi
1. [Introduction: Apa itu Program?](#1-introduction-apa-itu-program)
2. [Pengenalan Rust](#2-pengenalan-rust)
3. [Menginstall Rust](#3-menginstall-rust)
4. [Text Editor](#4-text-editor)
5. [Membuat Project](#5-membuat-project)
6. [Hello World](#6-hello-world)
7. [Cargo](#7-cargo)
8. [Unit Test](#8-unit-test)
9. [Rangkuman](#9-rangkuman)
10. [Challenge](#10-challenge)

---

## 1. Introduction: Apa itu Program?

### 🤔 Apa itu?
**Program** adalah sekumpulan **perintah** yang dijalankan komputer, satu per satu, dari atas ke bawah.

Bayangkan sebuah **resep masakan**:
```
1. Panaskan wajan
2. Masukkan minyak
3. Masukkan telur
4. Tunggu 2 menit
5. Angkat
```
Resep adalah program, kamu adalah komputernya. Kalau langkahnya ditukar (misalnya "angkat" sebelum "masukkan telur"), hasilnya kacau. Komputer juga begitu: **dia melakukan persis apa yang ditulis**, tidak lebih, tidak kurang.

### Kenapa butuh bahasa pemrograman?
Komputer hanya mengerti angka `0` dan `1` (disebut **bahasa mesin**). Manusia sangat sulit menulis program dalam bentuk itu. Karena itu dibuatlah **bahasa pemrograman**: bahasa yang **mudah dibaca manusia**, lalu **diterjemahkan** ke bahasa mesin.

```
Kode yang kamu tulis  ──(diterjemahkan)──▶  Bahasa mesin  ──▶  Komputer menjalankan
   println!("Halo");                         0100101101...
```

### Istilah yang akan sering muncul
| Istilah | Arti sederhana |
|---|---|
| **Kode** / *source code* | Teks perintah yang kamu tulis |
| **Bahasa pemrograman** | Aturan cara menulis kode (Rust, Python, JavaScript, dll.) |
| **Compiler** | "Penerjemah" yang mengubah kodemu menjadi program yang bisa dijalankan |
| **Compile** | Proses menerjemahkan kode |
| **Run** / menjalankan | Menyuruh komputer melakukan perintah di program |
| **Error** | Pesan bahwa ada yang salah di kodemu |
| **Bug** | Program jalan, tapi hasilnya tidak sesuai harapan |
| **Terminal** | Jendela tempat mengetik perintah teks ke komputer |

### Compiler vs Interpreter
Ada dua cara menerjemahkan kode:

| | Compiler | Interpreter |
|---|---|---|
| Analogi | Menerjemahkan **satu buku penuh** dulu, baru dibaca | Penerjemah yang **menerjemahkan kalimat demi kalimat** sambil membaca |
| Kapan error ketahuan | **Sebelum** program jalan | **Saat** program sedang jalan |
| Kecepatan program | Sangat cepat | Lebih lambat |
| Contoh bahasa | **Rust**, C, Go | Python, JavaScript |

Rust memakai **compiler**. Artinya, banyak kesalahan sudah ketahuan **sebelum** programmu dijalankan. Awalnya terasa "rewel", tapi ini justru membantu: bug ditangkap lebih awal.

### ✍️ Latihan mini
1. Tulis "program" berbahasa Indonesia untuk membuat teh manis (5–7 langkah). Apa yang terjadi kalau urutannya ditukar?
2. Dengan kata-katamu sendiri, apa beda **error** dan **bug**?

---

## 2. Pengenalan Rust

### 🤔 Apa itu?
**Rust** adalah bahasa pemrograman yang dibuat oleh Mozilla (versi 1.0 rilis tahun 2015), sekarang dikelola oleh **Rust Foundation**. Logonya huruf R di dalam roda gigi, dan maskotnya kepiting bernama **Ferris** 🦀. Orang yang menulis Rust disebut **Rustacean**.

### Kenapa Rust?
| Kelebihan | Artinya untuk kamu |
|---|---|
| **Cepat** | Program Rust secepat program C/C++, bahasa tercepat yang ada |
| **Aman** | Compiler mencegah banyak jenis bug, terutama bug memori, sebelum program jalan |
| **Pesan error ramah** | Error Rust menjelaskan *apa* yang salah dan sering memberi *saran perbaikan* |
| **Alat lengkap** | Sudah ada alat bawaan untuk membuat project, test, dokumentasi, dan merapikan kode |
| **Dipakai di mana-mana** | Web server, aplikasi command line, game, sistem operasi, blockchain, bahkan bagian dari Linux dan Windows |

### Kekurangannya (jujur saja)
- **Kurva belajar curam**: ada konsep yang tidak ada di bahasa lain, misalnya *ownership* (Day 6)
- Compiler **ketat**: kode harus benar-benar rapi dulu sebelum bisa jalan
- Proses compile lebih lama dibanding bahasa lain

> 💡 Tidak apa-apa kalau di awal sering kena error. Semua Rustacean mengalaminya. Error Rust adalah "guru" yang sabar.

### Rust dipakai untuk apa?
- **Backend / REST API** (tujuan akhir belajarmu): framework Axum, Actix
- **Aplikasi command line**: `ripgrep`, `bat`
- **Tool developer**: banyak tool JavaScript modern ditulis ulang dengan Rust supaya lebih cepat
- **Sistem**: driver, embedded (mikrokontroler), sistem operasi

### ✍️ Latihan mini
1. Sebutkan 2 kelebihan dan 1 kekurangan Rust dengan bahasamu sendiri.

---

## 3. Menginstall Rust

### 🤔 Apa itu?
Untuk menulis program Rust, kamu butuh beberapa alat. Semuanya dipasang sekaligus lewat **rustup**, "installer resmi" Rust.

| Alat | Fungsi |
|---|---|
| `rustup` | Menginstall dan meng-update Rust |
| `rustc` | Compiler Rust (si penerjemah) |
| `cargo` | Asisten serba bisa: membuat project, compile, menjalankan, test (dibahas di bagian 7) |

### Cara install

**macOS / Linux**: buka aplikasi **Terminal**, lalu jalankan:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
Saat muncul pilihan, tekan **Enter** untuk memilih instalasi default. Setelah selesai, **tutup Terminal lalu buka lagi**.

> 💡 Di macOS, kalau diminta menginstall "command line developer tools", setujui saja. Rust membutuhkannya.

**Windows**: unduh `rustup-init.exe` dari [rustup.rs](https://rustup.rs), jalankan, lalu ikuti petunjuknya. Installer akan meminta **Visual Studio C++ Build Tools**, jadi ikuti juga.

### Cek apakah berhasil
Buka terminal baru, lalu ketik:
```bash
rustc --version
cargo --version
```
Kalau berhasil, muncul versinya, misalnya:
```
rustc 1.99.1 (...)
cargo 1.99.1 (...)
```

### Perintah rustup yang berguna
| Perintah | Fungsi |
|---|---|
| `rustup update` | Update Rust ke versi terbaru (Rust rilis versi baru setiap 6 minggu) |
| `rustup doc` | Membuka dokumentasi Rust secara offline di browser |
| `rustup self uninstall` | Menghapus Rust dari komputer |

### ⚠️ Kesalahan umum
| Masalah | Penyebab | Solusi |
|---|---|---|
| `command not found: cargo` | Terminal belum di-refresh setelah install | Tutup terminal lalu buka lagi |
| Masih `command not found` | Path belum terpasang | Jalankan `source "$HOME/.cargo/env"` (macOS/Linux) |
| `linker 'cc' not found` | Build tools belum terinstall | macOS: `xcode-select --install`. Windows: install Visual Studio C++ Build Tools |

### ✍️ Latihan mini
1. Jalankan `rustc --version` dan `cargo --version`. Catat versinya.
2. Jalankan `rustup doc`, lalu cari link ke **The Rust Programming Language** (buku resmi Rust).

---

## 4. Text Editor

### 🤔 Apa itu?
**Text editor** adalah aplikasi untuk menulis kode. Secara teknis kamu bisa menulis kode di Notepad, tapi editor khusus programmer jauh lebih membantu:
- **Warna** pada kode (*syntax highlighting*), jadi mudah dibaca
- **Saran otomatis** (*autocomplete*) saat mengetik
- **Garis merah** di bagian yang error, bahkan sebelum di-compile
- Bisa membuka **terminal** di dalam editor

### Rekomendasi: VS Code + rust-analyzer
1. Install **Visual Studio Code** dari [code.visualstudio.com](https://code.visualstudio.com)
2. Buka VS Code, klik ikon **Extensions** di sisi kiri (ikon kotak-kotak), atau tekan `Cmd+Shift+X` (macOS) / `Ctrl+Shift+X` (Windows)
3. Cari dan install **rust-analyzer** (penerbitnya: *The Rust Programming Language*)

| Extension | Fungsi | Wajib? |
|---|---|---|
| **rust-analyzer** | Autocomplete, cek error langsung, info tipe data | ✅ Wajib |
| **Even Better TOML** | Warna untuk file `Cargo.toml` | Opsional |
| **Error Lens** | Menampilkan pesan error langsung di baris kodenya | Opsional, tapi sangat membantu pemula |

Alternatif lain: **RustRover** (dari JetBrains, gratis untuk belajar) atau **Zed**.

### Shortcut VS Code yang berguna
| Shortcut (macOS / Windows) | Fungsi |
|---|---|
| `Cmd+S` / `Ctrl+S` | Simpan file |
| `Cmd+J` / `Ctrl+J` | Buka/tutup panel terminal di dalam VS Code |
| `Cmd+P` / `Ctrl+P` | Cari dan buka file |
| `Cmd+/` / `Ctrl+/` | Jadikan baris sebagai komentar |
| `Shift+Option+F` / `Shift+Alt+F` | Rapikan kode (format) |

> 💡 Aktifkan **Format On Save**: buka Settings (`Cmd+,`), cari "format on save", lalu centang. Kodemu otomatis rapi setiap disimpan.

### ✍️ Latihan mini
1. Install VS Code dan rust-analyzer.
2. Buka terminal di dalam VS Code dengan `Cmd+J` (macOS) / `Ctrl+J` (Windows), lalu jalankan `cargo --version` dari situ.

---

## 5. Membuat Project

### 🤔 Apa itu?
**Project** adalah satu folder yang berisi semua file sebuah program. Di Rust, project dibuat dengan **Cargo**.

### Cara membuat project
Di terminal, masuk ke folder tempat kamu ingin menyimpan project, lalu jalankan:
```bash
cargo new halo
cd halo
```
- `cargo new halo` = buat project baru bernama `halo`
- `cd halo` = masuk ke folder project tersebut (`cd` = *change directory*)

### Isi project
```
halo/
├── Cargo.toml      ← "KTP" project: nama, versi, dan daftar library yang dipakai
├── .gitignore      ← daftar file yang tidak perlu disimpan ke git
└── src/            ← folder kode (src = source)
    └── main.rs     ← file kode utama, program mulai dari sini
```

Isi `Cargo.toml`:
```toml
[package]
name = "halo"        # nama project
version = "0.1.0"    # versi project
edition = "2024"     # edisi Rust yang dipakai

[dependencies]       # daftar library tambahan (masih kosong)
```

> 💡 Setelah `cargo build` atau `cargo run`, akan muncul folder `target/` (hasil compile) dan file `Cargo.lock` (catatan versi library). Folder `target/` boleh dihapus kapan saja, karena akan dibuat ulang.

### Aturan nama project
| ✅ Boleh | ❌ Hindari |
|---|---|
| `halo`, `kalkulator`, `tebak_angka`, `todo-cli` | `Halo Dunia` (ada spasi), `123abc` (diawali angka) |

Gunakan **huruf kecil**, pisahkan kata dengan `_` atau `-`.

### Membuka project di VS Code
```bash
code .
```
Titik (`.`) artinya "folder ini". Selalu buka **folder project** (yang berisi `Cargo.toml`), bukan file `main.rs` saja, supaya rust-analyzer bisa bekerja.

### ✍️ Latihan mini
1. Buat project bernama `latihan_day1`, lalu buka di VS Code.
2. Buka `Cargo.toml` dan cari baris `edition`. Edisi berapa yang dipakai?

---

## 6. Hello World

### 🤔 Apa itu?
**Hello World** adalah tradisi: program pertama di bahasa apa pun biasanya hanya menampilkan tulisan "Hello, world!". Tujuannya memastikan semua alat sudah siap.

Saat kamu membuat project, Cargo sudah menuliskan Hello World di `src/main.rs`:
```rust
fn main() {
    println!("Hello, world!");
}
```

### Membedah kodenya, baris per baris
| Kode | Arti |
|---|---|
| `fn` | Singkatan *function*, artinya "aku mau membuat function". Function = sekumpulan perintah yang diberi nama |
| `main` | Nama function-nya. `main` itu spesial: **program selalu mulai dari sini** |
| `()` | Tempat input untuk function. Kosong artinya tidak butuh input |
| `{` `}` | Awal dan akhir isi function |
| `println!` | Perintah untuk mencetak teks ke layar, lalu pindah baris (*print line*) |
| `!` | Tanda bahwa `println` adalah **macro**, bukan function biasa. Untuk sekarang, ingat saja: `println` selalu pakai `!` |
| `"Hello, world!"` | **Teks** yang dicetak. Teks selalu diapit tanda kutip dua `"` |
| `;` | Tanda akhir perintah, seperti titik di akhir kalimat |

### Menjalankan program
```bash
cargo run
```
Output:
```
   Compiling halo v0.1.0 (/Users/kamu/halo)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.50s
     Running `target/debug/halo`
Hello, world!
```
Tiga baris pertama adalah laporan dari Cargo (compile, selesai, menjalankan). Baris terakhir adalah **output programmu**.

### Mencetak lebih dari satu baris
Perintah dijalankan **dari atas ke bawah**:
```rust
fn main() {
    println!("Halo!");
    println!("Nama saya Komang.");
    println!("Saya sedang belajar Rust 🦀");
}
```
Output:
```
Halo!
Nama saya Komang.
Saya sedang belajar Rust 🦀
```

### `print!` vs `println!`
```rust
fn main() {
    print!("Halo ");      // tidak pindah baris
    print!("dunia");
    println!("!");        // pindah baris setelah mencetak
    println!();           // mencetak baris kosong
    println!("Selesai");
}
```
Output:
```
Halo dunia!

Selesai
```

### Karakter khusus di dalam teks
| Tulis | Hasil |
|---|---|
| `\n` | Pindah baris |
| `\t` | Tab (jarak menjorok) |
| `\"` | Tanda kutip `"` |
| `\\` | Garis miring terbalik `\` |

```rust
fn main() {
    println!("Baris satu\nBaris dua");
    println!("Nama:\tKomang");
    println!("Dia bilang \"halo\"");
}
```

### Menyisipkan nilai dengan `{}`
`println!` bisa menyisipkan nilai ke dalam teks memakai `{}`:
```rust
fn main() {
    println!("1 + 2 = {}", 1 + 2);
    println!("Saya belajar {} selama {} hari", "Rust", 14);
}
```
Output:
```
1 + 2 = 3
Saya belajar Rust selama 14 hari
```
Setiap `{}` diisi oleh nilai setelah koma, **berurutan**. Cara ini akan sangat sering dipakai mulai Day 2.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `println("Halo");` | `cannot find function println in this scope` (lalu `help: use ! to invoke the macro`) | Tambahkan `!`: `println!("Halo");` |
| `println!("Halo")` lalu baris lain | `expected ';'` | Tambahkan `;` di akhir |
| `println!('Halo');` | `character literal may only contain one codepoint` | Teks pakai kutip **dua** `"`, bukan kutip satu `'` |
| `Println!("Halo");` | `cannot find macro Println` | Rust membedakan huruf besar dan kecil. Tulis `println!` |
| Lupa `}` penutup | `this file contains an unclosed delimiter` | Pastikan setiap `{` punya pasangan `}` |

> 💡 **Cara membaca error Rust:** lihat baris `-->` yang menunjukkan **nama file:baris:kolom**, lalu lihat tanda `^^^` yang menunjuk ke bagian yang salah. Sering ada baris `help:` berisi saran perbaikan.
>
> ```
> error: expected `;`, found `println`
>  --> src/main.rs:2:21
>   |
> 2 |     println!("Halo")
>   |                     ^ help: add `;` here
> ```

### ✍️ Latihan mini
1. Ubah programmu supaya mencetak nama, kota asal, dan hobimu, masing-masing di baris berbeda.
2. Cetak teks berikut **persis** (termasuk tanda kutipnya): `Rust disebut "bahasa yang aman"`
3. Sengaja hapus `;` di salah satu baris, jalankan `cargo run`, lalu baca pesan errornya. Kembalikan seperti semula.

---

## 7. Cargo

### 🤔 Apa itu?
**Cargo** adalah **asisten pribadi** untuk project Rust. Kamu cukup memberi perintah singkat, dan Cargo yang mengurus detailnya: compile, menjalankan, test, merapikan kode, sampai mengunduh library.

Analogi: kalau `rustc` (compiler) adalah **koki**, maka Cargo adalah **manajer dapur** yang menyiapkan bahan, menyuruh koki memasak, dan mengecek hasilnya.

### Perintah Cargo yang wajib dihafal
| Perintah | Fungsi | Kapan dipakai |
|---|---|---|
| `cargo new nama` | Membuat project baru | Awal membuat program |
| `cargo run` | Compile **lalu** jalankan | Paling sering dipakai |
| `cargo build` | Compile saja, tanpa menjalankan | Ingin membuat file programnya saja |
| `cargo check` | Cek error **tanpa** membuat program | Ingin cek kode dengan cepat |
| `cargo test` | Menjalankan test (bagian 8) | Mengecek apakah kode benar |
| `cargo fmt` | Merapikan format kode | Sebelum menyimpan/commit |
| `cargo clippy` | Memberi saran agar kode lebih baik | Belajar menulis kode yang rapi |
| `cargo clean` | Menghapus folder `target/` | Membebaskan ruang disk |

### `check` vs `build` vs `run`
```
cargo check  →  cek error saja                         (paling cepat)
cargo build  →  cek error + buat file program          (sedang)
cargo run    →  cek error + buat file program + jalankan
```

### Mode debug vs release
| | `cargo build` | `cargo build --release` |
|---|---|---|
| Lokasi hasil | `target/debug/` | `target/release/` |
| Waktu compile | Cepat | Lebih lama |
| Kecepatan program | Biasa | **Jauh lebih cepat** (sudah dioptimasi) |
| Dipakai untuk | Belajar dan development | Program final yang dipakai orang lain |

### Program hasil compile bisa jalan sendiri
Setelah `cargo build`, programmu ada di `target/debug/halo`. Program itu bisa dijalankan langsung tanpa Cargo:
```bash
./target/debug/halo
```
Inilah kelebihan bahasa ber-compiler: hasilnya adalah **program jadi** yang bisa dibagikan.

### `cargo fmt` dan `cargo clippy`
Kode berantakan seperti ini tetap bisa jalan:
```rust
fn main(){println!("Halo");
        println!("Dunia");}
```
Setelah `cargo fmt`, kodenya otomatis menjadi:
```rust
fn main() {
    println!("Halo");
    println!("Dunia");
}
```

`cargo clippy` lebih pintar: ia memberi saran. Misalnya untuk `println!("");`, clippy menyarankan cukup menulis `println!();`.

> 💡 Biasakan menjalankan `cargo fmt` dan `cargo clippy` sebelum menganggap kodemu selesai.

### ✍️ Latihan mini
1. Jalankan `cargo check`, `cargo build`, dan `cargo run` berurutan. Perhatikan bedanya.
2. Jalankan program langsung dari `./target/debug/latihan_day1`.
3. Buat kode berantakan (spasi dan baris acak), lalu jalankan `cargo fmt`. Apa yang berubah?

---

## 8. Unit Test

### 🤔 Apa itu?
**Unit test** adalah kode kecil yang **mengecek apakah kode lain sudah benar**. Kamu menulis: "kalau input-nya ini, hasilnya harus itu". Lalu komputer mengecek secara otomatis.

Analogi: **kunci jawaban ujian**. Setelah programmu "mengerjakan soal", unit test mencocokkan jawabannya dengan kunci jawaban.

Kenapa penting?
- Kamu tidak perlu mengecek hasil secara manual satu per satu
- Saat kode diubah, test langsung memberi tahu kalau ada yang jadi rusak
- Di Rust, alat test **sudah bawaan**, tidak perlu install apa pun

### Test pertamamu
Tulis di `src/main.rs`, di bawah function `main`:
```rust
fn main() {
    println!("Halo, Rust!");
}

#[test]
fn test_penjumlahan() {
    assert_eq!(2 + 2, 4);
}
```
Jalankan dengan:
```bash
cargo test
```
Output:
```
running 1 test
test test_penjumlahan ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `#[test]` | **Label** yang memberi tahu Rust: "function di bawah ini adalah test" |
| `fn test_penjumlahan()` | Function test biasa. Namanya bebas, sebaiknya menjelaskan apa yang dicek |
| `assert_eq!(a, b)` | "Pastikan `a` **sama dengan** `b`". Kalau tidak sama, test **gagal** |

### Macro untuk mengecek
| Macro | Arti | Contoh |
|---|---|---|
| `assert_eq!(a, b)` | `a` harus **sama dengan** `b` | `assert_eq!(10 / 2, 5);` |
| `assert_ne!(a, b)` | `a` harus **tidak sama** dengan `b` | `assert_ne!(3, 4);` |
| `assert!(kondisi)` | Kondisi harus **benar** | `assert!(5 > 3);` |

### Kalau test gagal
```rust
#[test]
fn test_salah() {
    assert_eq!(2 + 2, 5);
}
```
Output:
```
test test_salah ... FAILED

---- test_salah stdout ----
thread 'test_salah' (12345) panicked at src/main.rs:12:5:
assertion `left == right` failed
  left: 4
 right: 5
```
- `left` = nilai pertama (hasil hitungan: `4`)
- `right` = nilai kedua (yang diharapkan: `5`)

Angka dalam kurung `(12345)` adalah nomor thread. Angkanya akan berbeda di komputermu, abaikan saja.

Pesan ini langsung menunjukkan **apa yang didapat** dan **apa yang diharapkan**.

### Beberapa test sekaligus
```rust
#[test]
fn test_tambah() {
    assert_eq!(3 + 4, 7);
}

#[test]
fn test_kali() {
    assert_eq!(3 * 4, 12);
}

#[test]
fn test_lebih_besar() {
    assert!(10 > 2);
}
```
`cargo test` menjalankan **semuanya**. Untuk menjalankan satu test saja:
```bash
cargo test test_kali
```

### Pesan tambahan saat gagal
```rust
#[test]
fn test_dengan_pesan() {
    assert_eq!(1 + 1, 2, "satu tambah satu harusnya dua");
}
```
Pesan di argumen ketiga hanya muncul kalau test gagal.

> 💡 Untuk sekarang, test kita masih mengecek perhitungan sederhana. Di Day 6 (Function), kamu akan mengetes function buatanmu sendiri, dan di situlah unit test benar-benar berguna.

### ⚠️ Kesalahan umum
| Masalah | Penyebab | Solusi |
|---|---|---|
| `running 0 tests` | Lupa menulis `#[test]` | Tambahkan `#[test]` tepat di atas function |
| `println!` di dalam test tidak muncul | Cargo menyembunyikan output test yang lulus | Jalankan `cargo test -- --nocapture` |
| Warning `function is never used` | Function hanya dipakai di test | Normal untuk sekarang. Akan dibahas lebih rapi di Day 6 |

### ✍️ Latihan mini
1. Buat test yang mengecek `10 - 3` sama dengan `7`.
2. Buat test dengan `assert!` yang mengecek `100 > 99`.
3. Buat satu test yang **sengaja gagal**, jalankan, lalu baca bagian `left` dan `right`.

---

## 9. Rangkuman

| Topik | Inti |
|---|---|
| Program | Kumpulan perintah yang dijalankan dari atas ke bawah |
| Compiler | Menerjemahkan kode ke bahasa mesin **sebelum** dijalankan. Rust memakai compiler |
| Rust | Cepat, aman, error-nya ramah, tapi kurva belajarnya curam |
| Install | `rustup` memasang `rustc` (compiler) dan `cargo` (asisten project) |
| Editor | VS Code + **rust-analyzer** |
| Project | `cargo new nama`. Kode ada di `src/main.rs` |
| Hello World | `fn main()` adalah titik awal program. `println!` mencetak teks |
| Cargo | `run`, `build`, `check`, `test`, `fmt`, `clippy` |
| Unit test | `#[test]` dan `assert_eq!` untuk mengecek hasil secara otomatis |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Apa bedanya `cargo check` dan `cargo run`?
2. Kenapa `println` harus ditulis dengan `!`?
3. Function apa yang selalu dijalankan pertama kali?
4. Apa arti `left` dan `right` saat test gagal?

<details>
<summary>Lihat jawaban</summary>

1. `cargo check` hanya mengecek error. `cargo run` mengecek, membuat program, lalu menjalankannya.
2. Karena `println!` adalah **macro**, bukan function biasa. Semua macro ditandai `!`.
3. `main`.
4. `left` adalah nilai pertama di `assert_eq!` (biasanya hasil yang didapat), `right` adalah nilai kedua (biasanya yang diharapkan).

</details>

---

## 10. Challenge

### 🟢 Kartu Nama
Buat project baru `kartu_nama` yang mencetak kartu nama kamu, **persis** seperti format ini (ganti isinya dengan datamu):
```
+------------------------------+
|  Nama   : Komang Apriana     |
|  Kota   : Denpasar           |
|  Hobi   : Ngoding            |
|  Status : Belajar Rust 🦀     |
+------------------------------+
```

**Syarat:**
- Gunakan `println!` untuk setiap baris
- Gunakan `\t` minimal di satu tempat (bebas di mana, boleh di luar kotak)
- Tambahkan minimal **2 unit test** (misalnya mengecek perhitungan umurmu: `2026 - tahun_lahir`)
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**
- `cargo test` harus lulus semua

**Bonus:** tampilkan umurmu di dalam kartu memakai `{}`, misalnya `println!("|  Umur   : {}", 2026 - 2000);`

---

➡️ **Selanjutnya: [Day 02: Variable & Number](../D02-Variable-Number/README.md)**
