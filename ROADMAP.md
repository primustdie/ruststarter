# 🦀 Roadmap Belajar Rust: 2 Minggu (untuk Pemula Total)

Roadmap ini dibuat untuk kamu yang **belum pernah belajar bahasa pemrograman apa pun**. Setiap istilah dijelaskan dari nol, setiap topik punya contoh dan latihan kecil, dan setiap hari ditutup dengan satu challenge.

Setelah 2 minggu ini selesai, ada lanjutan **Menuju REST API** (lihat bagian paling bawah).

---

## Cara Belajar

### Susunan setiap hari
Setiap hari punya folder sendiri (misalnya `D01-Pengenalan/`) yang berisi `README.md`. Di dalam README, **setiap topik** disusun seperti ini:

| Bagian | Isi |
|---|---|
| 🤔 **Apa itu?** | Penjelasan dengan bahasa sehari-hari dan analogi |
| 👀 **Contoh** | Kode kecil yang bisa langsung kamu ketik dan jalankan |
| ⚠️ **Kesalahan umum** | Error yang sering muncul dan cara memperbaikinya |
| ✍️ **Latihan mini** | 1–3 soal kecil untuk dicoba sendiri |

Di akhir hari ada **📝 Rangkuman** dan **🎯 Challenge** yang menggabungkan semua topik hari itu.

### Tingkat kesulitan challenge
| Tanda | Arti |
|---|---|
| 🟢 | Ringan: langsung dari materi |
| 🟡 | Sedang: menggabungkan beberapa topik |
| 🔴 | Boss: challenge akhir minggu |

### Aturan main
1. **Ketik sendiri** semua contoh kode, jangan copy-paste. Tangan yang mengetik membantu otak mengingat.
2. **Error itu teman.** Pesan error Rust sangat jelas, jadi baca pelan-pelan sebelum minta bantuan.
3. **Sengaja rusak kodenya.** Setelah contoh berhasil jalan, ubah sedikit dan lihat apa yang terjadi.
4. Kalau stuck lebih dari 30 menit pada satu soal, lanjut dulu dan kembali besok.
5. Hari yang berat boleh dipecah menjadi 2 hari. Lebih baik pelan tapi paham.

---

## 📅 Minggu 1: Fondasi

| Day | Folder | Topik | Beban |
|---|---|---|---|
| 1 | `D01-Pengenalan` | Introduction, Pengenalan Rust, Menginstall Rust, Text Editor, Membuat Project, Hello World, Cargo, Unit Test | 🟢 |
| 2 | `D02-Variable-Number` | Variable, Comment, Data Type, Number, Numeric Operations | 🟢 |
| 3 | `D03-Boolean-Array` | Boolean, Comparison Operators, Boolean Operators, Char, Tuple, Array | 🟢 |
| 4 | `D04-Scope-String` | Constant, Variable Scope, Memory Management, String | 🟡 |
| 5 | `D05-Control-Flow` | If Expression, Loop, While Loop, For Loop (+ bonus: Input dari User) | 🟢 |
| 6 | `D06-Function-Ownership` | Function, Ownership, Ownership di Function | 🔴 |
| 7 | `D07-Borrowing-Slice` | References dan Borrowing, Slice, String Slice | 🔴 |

### Challenge Minggu 1
| Day | Challenge |
|---|---|
| 1 | 🟢 **Kartu Nama**: program yang mencetak kartu nama kamu dengan rapi, plus unit test |
| 2 | 🟢 **Kalkulator Belanja**: hitung total belanja, diskon, dan kembalian |
| 3 | 🟢 **Rapor Mini**: simpan 5 nilai di array, cek lulus/tidak dengan operator perbandingan |
| 4 | 🟡 **Profil Pengguna**: susun teks profil dari beberapa `String`, perhatikan scope |
| 5 | 🟡 **FizzBuzz** dan **Segitiga Bintang** |
| 6 | 🟡 **Kalkulator Function**: setiap operasi jadi function, lengkap dengan unit test |
| 7 | 🔴 **Boss Minggu 1: Tebak Angka**: angka acak 1–100, maksimal 7 tebakan, tanya "main lagi?" |

---

## 📅 Minggu 2: Membangun Program yang Lebih Besar

| Day | Folder | Topik | Beban |
|---|---|---|---|
| 8 | `D08-Struct-Enum` | Struct, Method, Enum, Pattern Matching, Type Alias | 🟡 |
| 9 | `D09-Module-Trait` | Module, Crate, Trait | 🟡 |
| 10 | `D10-Generic-Option` | Generic, Overloadable Operators, Optional Values, Comparing | 🔴 |
| 11 | `D11-String-Closure` | String Manipulation, Formatting, Closure | 🟡 |
| 12 | `D12-Collection-Iterator` | Collection, Sequences, Maps, Sets, Iterators | 🟡 |
| 13 | `D13-Error-Lifetime-Macro` | Error Handling, Lifetime, Attributes, Static, Macro | 🔴 |
| 14 | `D14-Smart-Pointer` | Smart Pointer, Dereference, Cleanup, Multiple Ownership, Interior Mutability | 🔴 |

### Challenge Minggu 2
| Day | Challenge |
|---|---|
| 8 | 🟡 **Persegi Panjang & Status Pesanan**: struct dengan method, enum dengan `match` |
| 9 | 🟡 **Kebun Binatang**: trait `Hewan` untuk beberapa struct, dipisah ke module |
| 10 | 🟡 **Titik & Uang**: operator `+` untuk struct sendiri, function generic `terbesar` |
| 11 | 🟡 **Pengolah Teks**: hitung vokal, balik kata, judul kapital, dengan closure |
| 12 | 🟡 **Statistik Nilai Kelas**: `Vec`, `HashMap`, `HashSet`, dan rantai iterator |
| 13 | 🟡 **Parser Perintah**: ubah teks menjadi perintah dengan `Result` dan error sendiri |
| 14 | 🔴 **Boss Minggu 2: Todo CLI**: tambah, selesai, hapus, daftar todo, tanpa `unwrap()` |

---

## 🚀 Setelah 2 Minggu: Menuju REST API

Materi di atas adalah fondasi. Tujuan akhirnya tetap **membuat REST API sederhana**, dengan lanjutan berikut:

| Minggu | Materi | Challenge |
|---|---|---|
| 3 | `serde` (JSON), `async`/`await`, Tokio, `reqwest`, `anyhow` | Fetch data dari API publik, Pengecek Status Website |
| 4 | Axum (routing, `Json`, `Path`, `State`), SQLx + SQLite | Endpoint pertama, CRUD Todo, **Final Boss: Todo API + Database** |

Detail challenge lama (Fase 5–7) masih bisa dilihat di [arsip/ROADMAP-lama.md](arsip/ROADMAP-lama.md).

---

## 📋 Progress Tracker

**Minggu 1**
- [ ] Day 1: Pengenalan
- [ ] Day 2: Variable & Number
- [ ] Day 3: Boolean, Char, Tuple, Array
- [ ] Day 4: Constant, Scope & String
- [ ] Day 5: Control Flow
- [ ] Day 6: Function & Ownership
- [ ] Day 7: Borrowing & Slice + 🔴 Boss Tebak Angka

**Minggu 2**
- [ ] Day 8: Struct & Enum
- [ ] Day 9: Module & Trait
- [ ] Day 10: Generic & Option
- [ ] Day 11: String & Closure
- [ ] Day 12: Collection & Iterator
- [ ] Day 13: Error, Lifetime & Macro
- [ ] Day 14: Smart Pointer + 🔴 Boss Todo CLI

---

## 📚 Sumber Tambahan

- [The Rust Book](https://doc.rust-lang.org/book/) (bahasa Inggris, sumber resmi)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/): belajar lewat contoh
- [Rustlings](https://github.com/rust-lang/rustlings): latihan kecil, cocok dikerjakan sambil jalan
- [Rust Playground](https://play.rust-lang.org/): menjalankan kode Rust langsung di browser

## 🗄️ Arsip

Materi versi pertama (Day 1–3 yang lebih padat) disimpan di folder [arsip/](arsip/) sebagai referensi.
