# 🦀 Rust Starter

Belajar **Rust dari nol**, khusus untuk kamu yang **belum pernah belajar bahasa pemrograman apa pun**. Materinya ditulis dalam bahasa Indonesia, dengan penjelasan pelan-pelan, analogi sehari-hari, contoh kode yang sudah diuji, dan latihan di setiap topik.

Kurikulum utamanya **14 hari** (semua materi sudah lengkap), dari Hello World sampai Smart Pointer. Setelah itu ada lanjutan **menuju REST API sederhana**.

---

## ✨ Kenapa repo ini?

- **Untuk pemula total.** Setiap istilah dijelaskan saat pertama kali muncul, tidak ada yang dianggap "sudah tahu".
- **Satu topik, satu bagian.** Setiap topik dibahas tuntas, tidak dijejalkan dalam satu paragraf.
- **Contoh kode sudah diuji.** Semua contoh dijalankan dengan Rust 1.99 (edition 2024). Output dan pesan error yang ditampilkan sama dengan hasil aslinya.
- **Banyak latihan.** Ada latihan mini di setiap topik, kuis di akhir hari, dan challenge harian.

## 📖 Susunan materi setiap hari

Setiap topik di dalam README harian disusun seperti ini:

| Bagian | Isi |
|---|---|
| 🤔 **Apa itu?** | Penjelasan dengan bahasa sehari-hari dan analogi |
| 👀 **Contoh** | Kode kecil yang bisa langsung diketik dan dijalankan, lengkap dengan output-nya |
| ⚠️ **Kesalahan umum** | Error yang sering muncul dan cara memperbaikinya |
| ✍️ **Latihan mini** | 1–3 soal kecil untuk dicoba sendiri |

Setiap hari ditutup dengan **📝 Rangkuman**, **Cek pemahaman** (kuis dengan jawaban tersembunyi), dan **🎯 Challenge**.

---

## 🗺️ Kurikulum

### Minggu 1: Fondasi

| Day | Materi | Topik | Challenge |
|---|---|---|---|
| 1 | [Pengenalan Rust](D01-Pengenalan/README.md) | Introduction, install Rust, text editor, membuat project, Hello World, Cargo, unit test | 🟢 Kartu Nama |
| 2 | [Variable & Number](D02-Variable-Number/README.md) | Variable, comment, data type, number, operasi angka | 🟢 Kalkulator Belanja |
| 3 | [Boolean, Char, Tuple & Array](D03-Boolean-Array/README.md) | Boolean, operator perbandingan dan logika, char, tuple, array | 🟢 Rapor Mini |
| 4 | [Constant, Scope & String](D04-Scope-String/README.md) | Constant, variable scope, memory management, string | 🟡 Profil Pengguna |
| 5 | [Control Flow](D05-Control-Flow/README.md) | If, loop, while, for, input dari user | 🟡 FizzBuzz & Segitiga Bintang |
| 6 | [Function & Ownership](D06-Function-Ownership/README.md) | Function, ownership, ownership di function | 🟡 Kalkulator Function |
| 7 | [References, Borrowing & Slice](D07-Borrowing-Slice/README.md) | References dan borrowing, slice, string slice | 🔴 Boss: Tebak Angka |

### Minggu 2: Membangun Program yang Lebih Besar

| Day | Materi | Topik | Challenge |
|---|---|---|---|
| 8 | [Struct & Enum](D08-Struct-Enum/README.md) | Struct, method, enum, pattern matching, type alias | 🟡 Persegi Panjang & Status Pesanan |
| 9 | [Module & Trait](D09-Module-Trait/README.md) | Module, crate, trait | 🟡 Kebun Binatang |
| 10 | [Generic & Option](D10-Generic-Option/README.md) | Generic, overloadable operators, optional values, comparing | 🟡 Titik & Uang |
| 11 | [String & Closure](D11-String-Closure/README.md) | String manipulation, formatting, closure | 🟡 Pengolah Teks |
| 12 | [Collection & Iterator](D12-Collection-Iterator/README.md) | Collection, sequences, maps, sets, iterators | 🟡 Statistik Nilai Kelas |
| 13 | [Error, Lifetime & Macro](D13-Error-Lifetime-Macro/README.md) | Error handling, lifetime, attributes, static, macro | 🟡 Parser Perintah |
| 14 | [Smart Pointer](D14-Smart-Pointer/README.md) | Smart pointer, dereference, cleanup, multiple ownership, interior mutability | 🔴 Boss: Todo CLI |

Tanda 🟢 artinya ringan, 🟡 sedang, dan 🔴 challenge besar di akhir minggu. Rencana lengkapnya, termasuk lanjutan menuju REST API, ada di [ROADMAP.md](ROADMAP.md).

---

## 🚀 Cara Memulai

**1. Install Rust** (panduan lengkapnya ada di [Day 1](D01-Pengenalan/README.md)):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**2. Clone repo ini:**
```bash
git clone https://github.com/primustdie/ruststarter.git
cd ruststarter
```

**3. Buka materi Day 1**, lalu jalankan contoh kodenya:
```bash
cd D01-Pengenalan
cargo run
cargo test
```

Setiap folder `Dxx-...` adalah project Cargo tersendiri. Kamu bisa menulis latihan langsung di `src/main.rs` folder tersebut.

## 💡 Tips Belajar

1. **Ketik sendiri** semua contoh kode, jangan copy-paste.
2. **Baca pesan error pelan-pelan.** Error Rust biasanya langsung memberi tahu letak masalah dan cara memperbaikinya.
3. **Sengaja rusak kodenya.** Setelah contoh berhasil jalan, ubah sedikit dan lihat apa yang terjadi.
4. **Hari yang berat boleh dipecah** menjadi 2 hari. Lebih baik pelan tapi paham.

---

## 📁 Struktur Repo

```text
ruststarter/
├── ROADMAP.md              ← rencana belajar lengkap
├── D01-Pengenalan/         ← materi dan project Cargo per hari
├── D02-Variable-Number/
├── ...
├── playground/             ← tempat bebas mencoba kode
└── arsip/                  ← materi versi pertama (lebih ringkas)
```

## 📚 Sumber Tambahan

- [The Rust Book](https://doc.rust-lang.org/book/): buku resmi Rust (bahasa Inggris)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/): belajar lewat contoh
- [Rustlings](https://github.com/rust-lang/rustlings): latihan kecil yang interaktif
- [Rust Playground](https://play.rust-lang.org/): menjalankan kode Rust langsung di browser

---

Selamat belajar, calon Rustacean! 🦀
