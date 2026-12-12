# 🦀 Day 09: Module, Crate & Trait

> **Target hari ini:** kamu bisa merapikan program menjadi beberapa **module** dan file, paham beda **package**, **crate**, dan cara memakai library orang lain dari crates.io, lalu bisa membuat **trait**: "kontrak" yang membuat banyak tipe berbeda bisa diperlakukan dengan cara yang sama.
>
> ⏱️ Perkiraan waktu: 4–5 jam. Tingkat kesulitan 🟡. Kalau terasa padat, pecah jadi dua sesi: sesi pertama bagian 1 dan 2 (Module dan Crate), sesi kedua bagian 3 (Trait) dan Challenge.

> 💡 Sampai kemarin, semua kodemu ada di satu file `main.rs`. Itu wajar untuk program kecil. Tapi program sungguhan (misalnya REST API yang jadi tujuan akhirmu) bisa punya puluhan file. Hari ini kamu belajar cara **menata** kode, **meminjam** kode orang lain, dan **menyamakan perilaku** tipe-tipe yang berbeda.

## Daftar Isi
1. [Module](#1-module)
   - [1.1 Kenapa butuh module?](#11-kenapa-butuh-module)
   - [1.2 Membuat module dengan mod](#12-membuat-module-dengan-mod)
   - [1.3 Semua privat secara default, buka dengan pub](#13-semua-privat-secara-default-buka-dengan-pub)
   - [1.4 pub pada struct, field, dan enum](#14-pub-pada-struct-field-dan-enum)
   - [1.5 Path: crate, super, self](#15-path-crate-super-self)
   - [1.6 Jalan pintas dengan use dan as](#16-jalan-pintas-dengan-use-dan-as)
   - [1.7 Memindahkan module ke file sendiri](#17-memindahkan-module-ke-file-sendiri)
   - [1.8 Module bersarang di dalam folder](#18-module-bersarang-di-dalam-folder)
   - [1.9 Re-export dengan pub use](#19-re-export-dengan-pub-use)
   - [1.10 Test di dalam module](#110-test-di-dalam-module)
2. [Crate](#2-crate)
   - [2.1 Package dan crate](#21-package-dan-crate)
   - [2.2 Binary crate vs library crate](#22-binary-crate-vs-library-crate)
   - [2.3 main.rs dan lib.rs dalam satu package](#23-mainrs-dan-librs-dalam-satu-package)
   - [2.4 crates.io dan docs.rs](#24-cratesio-dan-docsrs)
   - [2.5 Menambah dependency dengan cargo add](#25-menambah-dependency-dengan-cargo-add)
   - [2.6 Semantic versioning](#26-semantic-versioning)
   - [2.7 Cargo.lock, cargo update, dan cargo tree](#27-cargolock-cargo-update-dan-cargo-tree)
   - [2.8 Memakai rand dengan benar](#28-memakai-rand-dengan-benar)
   - [2.9 Features](#29-features)
   - [2.10 Memilih crate yang baik](#210-memilih-crate-yang-baik)
3. [Trait](#3-trait)
   - [3.1 Mendefinisikan trait](#31-mendefinisikan-trait)
   - [3.2 Implementasi trait untuk sebuah tipe](#32-implementasi-trait-untuk-sebuah-tipe)
   - [3.3 Required method dan default method](#33-required-method-dan-default-method)
   - [3.4 Trait harus di-use supaya method-nya terlihat](#34-trait-harus-di-use-supaya-method-nya-terlihat)
   - [3.5 Trait sebagai parameter](#35-trait-sebagai-parameter)
   - [3.6 Mengembalikan impl Trait](#36-mengembalikan-impl-trait)
   - [3.7 Lebih dari satu trait sekaligus](#37-lebih-dari-satu-trait-sekaligus)
   - [3.8 Derive: trait yang dibuatkan otomatis](#38-derive-trait-yang-dibuatkan-otomatis)
   - [3.9 Membuat Display sendiri](#39-membuat-display-sendiri)
   - [3.10 Orphan rule](#310-orphan-rule)
   - [3.11 Trait vs struct](#311-trait-vs-struct)
4. [Rangkuman](#4-rangkuman)
5. [Challenge](#5-challenge)

---

## 1. Module

### 🤔 Apa itu?
**Module** adalah "wadah" untuk mengelompokkan kode yang berhubungan: function, struct, enum, konstanta, bahkan module lain. Setiap module punya **nama**, dan isinya bisa dipilih mana yang boleh dilihat dari luar dan mana yang disembunyikan.

Bayangkan sebuah **lemari pakaian dengan banyak laci**:
```text
LEMARI (program kamu)
├── Laci kaos       ← module `kaos`
├── Laci celana     ← module `celana`
└── Laci aksesoris  ← module `aksesoris`
    ├── Kotak jam   ← module di dalam module
    └── Kotak topi
```
- Kalau semua pakaian ditumpuk di satu tempat, mencari satu kaos jadi susah. Laci membuatnya **rapi**.
- Kamu bisa menyebut lokasi barang dengan jelas: "aksesoris, kotak jam, jam tangan hitam". Di Rust ditulis `aksesoris::jam::jam_hitam`.
- Ada laci yang **dikunci** (privat) dan ada yang **boleh dibuka** siapa saja (publik).

Analogi lain: **bab dalam buku**. Buku tebal dibagi menjadi bab dan sub-bab supaya pembaca langsung tahu harus membuka bagian mana.

### 1.1 Kenapa butuh module?
| Tanpa module | Dengan module |
|---|---|
| Semua kode ada di `main.rs` yang panjangnya ribuan baris | Kode dipecah per topik, setiap bagian pendek dan fokus |
| Nama function bisa bentrok (dua function bernama `sapa`) | Nama sama boleh, asalkan beda module: `indonesia::sapa` dan `inggris::sapa` |
| Semua function bisa dipanggil dari mana saja, termasuk yang seharusnya "urusan dalam" | Bagian dalam bisa **disembunyikan**, hanya pintu depan yang dibuka |
| Sulit membagi pekerjaan dengan teman | Setiap orang bisa mengerjakan module yang berbeda |

### Istilah baru
| Istilah | Arti sederhana |
|---|---|
| **Module** | Wadah bernama untuk mengelompokkan kode |
| **Item** | Apa saja yang bisa ditaruh di module: function, struct, enum, trait, konstanta, module lain |
| **Privat** (*private*) | Hanya bisa dipakai dari dalam module itu sendiri (dan module anaknya) |
| **Publik** (*public*) | Boleh dipakai dari luar module. Ditandai dengan kata kunci `pub` |
| **Path** | "Alamat" sebuah item, ditulis dengan pemisah `::`, misalnya `sapaan::pagi` |

### 1.2 Membuat module dengan mod
Cara paling sederhana: tulis `mod nama { ... }` langsung di `main.rs`. Ini disebut **inline module** (module di dalam file yang sama).

```rust
mod sapaan {
    pub fn pagi(nama: &str) -> String {
        format!("Selamat pagi, {nama}!")
    }

    pub fn malam(nama: &str) -> String {
        format!("Selamat malam, {nama}!")
    }
}

mod hitung {
    pub fn luas_persegi(sisi: u32) -> u32 {
        sisi * sisi
    }
}

fn main() {
    println!("{}", sapaan::pagi("Komang"));
    println!("{}", sapaan::malam("Budi"));
    println!("Luas: {}", hitung::luas_persegi(4));
}
```
Output:
```
Selamat pagi, Komang!
Selamat malam, Budi!
Luas: 16
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `mod sapaan { ... }` | Membuat module bernama `sapaan`. Semua di dalam kurung kurawal adalah isinya |
| `pub fn pagi(...)` | Function `pagi` di dalam module. `pub` artinya boleh dipanggil dari luar module |
| `sapaan::pagi("Komang")` | Memanggil function `pagi` yang ada di module `sapaan`. Tanda `::` dibaca "di dalam" |

> 💡 Nama module memakai **snake_case**, sama seperti nama function: `sapaan`, `hitung`, `data_siswa`.

Sebenarnya kamu sudah memakai `::` sejak lama: `String::from(...)` dan `std::io::stdin()`. Sekarang kamu tahu artinya: `std::io::stdin` adalah function `stdin` di dalam module `io` di dalam library standar `std`.

### 1.3 Semua privat secara default, buka dengan pub
Di Rust, **semua item di dalam module itu privat**, kecuali kamu menulis `pub`. Ini disengaja: lebih aman kalau semuanya tertutup dulu, lalu kamu membuka yang memang perlu.

Analogi: **bank**. Nasabah boleh memakai layanan "cek saldo" di loket (publik). Tapi cara bank menghitung bunga adalah urusan internal (privat). Nasabah tidak boleh mengutak-atiknya langsung.

```rust
mod bank {
    pub fn cek_saldo() -> u32 {
        tambah_bunga(1000)
    }

    fn tambah_bunga(saldo: u32) -> u32 {
        saldo + saldo / 10
    }
}

fn main() {
    println!("Saldo: {}", bank::cek_saldo());
}
```
Output:
```
Saldo: 1100
```
Perhatikan: `cek_saldo` boleh memanggil `tambah_bunga` karena keduanya ada di **module yang sama**. Privat artinya "hanya untuk orang dalam", dan `cek_saldo` adalah orang dalam.

### Kalau memanggil function privat dari luar
```rust
fn main() {
    println!("Saldo: {}", bank::cek_saldo());
    println!("{}", bank::tambah_bunga(500));
}
```
Error:
```
error[E0603]: function `tambah_bunga` is private
  --> src/main.rs:13:26
   |
13 |     println!("{}", bank::tambah_bunga(500));
   |                          ^^^^^^^^^^^^ private function
   |
note: the function `tambah_bunga` is defined here
  --> src/main.rs:6:5
   |
 6 |     fn tambah_bunga(saldo: u32) -> u32 {
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
Artinya: "function `tambah_bunga` itu privat". Ada dua pilihan perbaikan:
1. Kalau memang boleh dipakai dari luar, tambahkan `pub` di depannya.
2. Kalau memang urusan internal, jangan panggil dari luar. Pakai function publik yang tersedia (`cek_saldo`).

### Siapa boleh melihat apa?
| Posisi pemanggil | Item privat | Item `pub` |
|---|---|---|
| Di dalam module yang sama | ✅ Boleh | ✅ Boleh |
| Di module anak (module di dalamnya) | ✅ Boleh | ✅ Boleh |
| Di luar module | ❌ Tidak boleh (E0603) | ✅ Boleh |

> 💡 Aturan mudahnya: **anak boleh melihat isi rumah orang tuanya**, tapi orang luar hanya boleh melihat yang dipajang di teras (`pub`).

### 1.4 pub pada struct, field, dan enum
Ada satu jebakan penting: **`pub struct` tidak otomatis membuat field-nya publik**. Setiap field harus diberi `pub` sendiri-sendiri.

```rust
mod toko {
    #[derive(Debug)]
    pub struct Produk {
        pub nama: String,
        harga: u32,
    }

    impl Produk {
        pub fn baru(nama: &str, harga: u32) -> Produk {
            Produk {
                nama: nama.to_string(),
                harga,
            }
        }

        pub fn harga(&self) -> u32 {
            self.harga
        }

        pub fn beri_diskon(&mut self, persen: u32) {
            if persen <= 50 {
                self.harga -= self.harga * persen / 100;
            }
        }
    }
}

fn main() {
    let mut kopi = toko::Produk::baru("Kopi Bali", 20000);
    println!("{} harganya {}", kopi.nama, kopi.harga());

    kopi.beri_diskon(10);
    println!("Setelah diskon: {}", kopi.harga());

    kopi.beri_diskon(90);
    println!("Diskon 90% ditolak: {}", kopi.harga());
    println!("{:?}", kopi);
}
```
Output:
```
Kopi Bali harganya 20000
Setelah diskon: 18000
Diskon 90% ditolak: 18000
Produk { nama: "Kopi Bali", harga: 18000 }
```

### Kenapa harga dibuat privat?
Karena toko ingin **mengontrol** perubahan harga. Dari luar, satu-satunya cara mengubah harga adalah lewat `beri_diskon`, dan method itu menolak diskon lebih dari 50%. Kalau `harga` publik, siapa saja bisa menulis `kopi.harga = 0;` dan aturan diskon jadi tidak berguna.

Method seperti `harga()` yang hanya mengembalikan nilai field privat disebut **getter** (pengambil nilai).

> 💡 `Produk::baru` di sini berperan sebagai **constructor** (pembuat objek). Begitu ada field privat, kode di luar module **tidak bisa** membuat `Produk { ... }` secara langsung, jadi constructor publik wajib disediakan.

### Error 1: membuat struct dengan field privat dari luar
```rust
fn main() {
    let kopi = toko::Produk {
        nama: String::from("Kopi Bali"),
        harga: 20000,
    };
    println!("{}", kopi.nama);
}
```
Error:
```
error[E0451]: field `harga` of struct `Produk` is private
  --> src/main.rs:11:9
   |
 9 |     let kopi = toko::Produk {
   |                ------------ in this type
10 |         nama: String::from("Kopi Bali"),
11 |         harga: 20000,
   |         ^^^^^ private field
```

### Error 2: membaca field privat dari luar
```rust
fn main() {
    let kopi = toko::Produk::baru("Kopi Bali", 20000);
    println!("{}", kopi.harga);
}
```
Error:
```
error[E0616]: field `harga` of struct `Produk` is private
  --> src/main.rs:23:25
   |
23 |     println!("{}", kopi.harga);
   |                         ^^^^^ private field
   |
help: a method `harga` also exists, call it with parentheses
   |
23 |     println!("{}", kopi.harga());
   |                              ++
```
Compiler bahkan menyadari ada method `harga()`, lalu menyarankan memakainya. Ramah sekali.

### Enum: varian ikut publik
Berbeda dengan struct, kalau sebuah enum diberi `pub`, **semua variannya otomatis publik**. Masuk akal: enum yang variannya tidak bisa dipakai tidak ada gunanya.

```rust
mod pesanan {
    #[derive(Debug)]
    pub enum Status {
        Diproses,
        Dikirim,
        Selesai,
    }
}

fn main() {
    let a = pesanan::Status::Diproses;
    let b = pesanan::Status::Dikirim;
    let c = pesanan::Status::Selesai;
    println!("{:?} -> {:?} -> {:?}", a, b, c);
}
```
Output:
```
Diproses -> Dikirim -> Selesai
```

| Item | Kalau diberi `pub` |
|---|---|
| `pub fn` | Function bisa dipanggil dari luar |
| `pub struct` | **Nama** struct terlihat dari luar, tapi setiap field tetap privat kecuali diberi `pub` |
| `pub enum` | Enum **dan semua variannya** terlihat dari luar |
| `pub mod` | Module bisa diakses dari luar module induknya |
| `pub const` | Konstanta bisa dipakai dari luar |

### 1.5 Path: crate, super, self
**Path** adalah alamat sebuah item. Seperti alamat rumah, ada dua cara menulisnya:

| Jenis | Mulai dari | Analogi |
|---|---|---|
| **Path absolut** | Akar project, ditulis `crate::` | Alamat lengkap: "Jl. Gajah Mada No. 5, Denpasar" |
| **Path relatif** | Posisi kamu sekarang | "Rumah sebelah" atau "dua rumah ke kiri" |

Kata kunci yang bisa dipakai di path:
| Kata kunci | Arti | Analogi |
|---|---|---|
| `crate::` | Mulai dari **akar** crate (untuk program biasa: `main.rs`) | Dari gerbang kompleks perumahan |
| `super::` | **Naik satu tingkat** ke module induk | Keluar dari kamar ke ruang tamu |
| `self::` | Module **saat ini** | "Di ruangan ini" |

```rust
fn pajak(harga: u32) -> u32 {
    harga / 10
}

mod restoran {
    pub mod dapur {
        pub fn masak(menu: &str) -> String {
            format!("{menu} sudah matang")
        }
    }

    pub mod kasir {
        pub fn total(harga: u32) -> u32 {
            // naik satu tingkat ke `restoran`, lalu ke `bonus_member`
            let potongan = super::bonus_member();
            // mulai dari akar crate, lalu ke `pajak`
            harga + crate::pajak(harga) - potongan + self::biaya_layanan()
        }

        fn biaya_layanan() -> u32 {
            2000
        }
    }

    fn bonus_member() -> u32 {
        1000
    }
}

fn main() {
    // path absolut: mulai dari crate
    println!("{}", crate::restoran::dapur::masak("Nasi goreng"));
    // path relatif: mulai dari posisi sekarang (main ada di akar)
    println!("Total: {}", restoran::kasir::total(20000));
}
```
Output:
```
Nasi goreng sudah matang
Total: 23000
```

### Peta module dari contoh di atas
```text
crate (main.rs)
├── fn pajak
├── fn main
└── mod restoran
    ├── fn bonus_member      (privat)
    ├── mod dapur            (pub)
    │   └── fn masak         (pub)
    └── mod kasir            (pub)
        ├── fn total         (pub)
        └── fn biaya_layanan (privat)
```
Perhitungan `total(20000)`: `20000 + 2000 (pajak) - 1000 (bonus) + 2000 (layanan) = 23000`.

Beberapa hal menarik:
- `kasir::total` boleh memanggil `super::bonus_member()` walaupun `bonus_member` privat, karena `kasir` adalah **anak** dari `restoran`.
- `kasir::total` boleh memanggil `crate::pajak` walaupun `pajak` tidak diberi `pub`, karena `pajak` ada di akar, dan semua module adalah "keturunan" akar.
- `self::biaya_layanan()` sama saja dengan `biaya_layanan()`. `self::` jarang ditulis, tapi kadang dipakai supaya lebih jelas.
- `restoran` sendiri tidak diberi `pub`, tapi `main` tetap bisa memakainya karena `main` dan `restoran` sama-sama tinggal di akar.

> 💡 Kapan pakai yang mana? `super::` paling sering dipakai di module test (`use super::*;` yang sudah kamu kenal dari Day 6). `crate::` dipakai kalau item yang dicari jauh di module lain, karena alamat lengkap tidak berubah walaupun posisimu berubah.

### 1.6 Jalan pintas dengan use dan as
Menulis `restoran::dapur::masak` berulang-ulang itu melelahkan. Kata kunci `use` membuat **jalan pintas**: setelah di-`use`, item itu cukup dipanggil dengan nama pendeknya.

Analogi: **menyimpan nomor di kontak HP**. Daripada mengetik `0812-3456-7890` setiap kali, kamu simpan sebagai "Budi". Nomornya tetap sama, hanya cara memanggilnya lebih singkat.

```rust
mod restoran {
    pub mod dapur {
        pub fn masak(menu: &str) -> String {
            format!("{menu} sudah matang")
        }

        pub fn cuci_piring() -> String {
            String::from("Piring bersih")
        }
    }
}

use restoran::dapur;
use restoran::dapur::masak;

fn main() {
    println!("{}", masak("Mie goreng"));
    println!("{}", dapur::cuci_piring());
}
```
Output:
```
Mie goreng sudah matang
Piring bersih
```

### Gaya yang umum dipakai
| Yang di-`use` | Kebiasaan | Contoh |
|---|---|---|
| Function | `use` sampai **module**-nya saja, lalu panggil `module::function()` | `use restoran::dapur;` lalu `dapur::cuci_piring()` |
| Struct, enum, trait | `use` sampai **nama tipenya** | `use toko::Produk;` lalu `Produk::baru(...)` |

Alasannya: kalau kamu membaca `dapur::cuci_piring()`, langsung jelas function itu berasal dari mana. Tapi ini hanya kebiasaan, bukan aturan wajib.

### Mengambil beberapa item sekaligus
```rust
mod matematika {
    pub fn tambah(a: i32, b: i32) -> i32 {
        a + b
    }

    pub fn kali(a: i32, b: i32) -> i32 {
        a * b
    }

    pub fn kurang(a: i32, b: i32) -> i32 {
        a - b
    }
}

use matematika::{kali, tambah};

fn main() {
    println!("{}", tambah(2, 3));
    println!("{}", kali(2, 3));
    println!("{}", matematika::kurang(5, 3));
}
```
Output:
```
5
6
2
```
- `use matematika::{kali, tambah};` mengambil dua item dalam satu baris.
- Path lengkap (`matematika::kurang`) **tetap bisa dipakai** walaupun ada `use`.
- Ada juga `use matematika::*;` (tanda `*` artinya "ambil semua yang publik"). Ini praktis di test (`use super::*;`), tapi di kode biasa sebaiknya dihindari, karena pembaca jadi tidak tahu sebuah nama berasal dari mana.

### Nama bentrok? Ganti nama dengan as
Kalau dua module punya item dengan nama sama, `use` keduanya akan bentrok:
```rust
use indonesia::sapa;
use inggris::sapa;
```
Error:
```
error[E0252]: the name `sapa` is defined multiple times
  --> src/main.rs:14:5
   |
13 | use indonesia::sapa;
   |     --------------- previous import of the value `sapa` here
14 | use inggris::sapa;
   |     ^^^^^^^^^^^^^ `sapa` reimported here
   |
   = note: `sapa` must be defined only once in the value namespace of this module
help: you can use `as` to change the binding name of the import
   |
14 | use inggris::sapa as other_sapa;
   |                   +++++++++++++
```
Compiler sudah memberi petunjuk: pakai `as` untuk memberi **nama lain** (alias).

```rust
mod indonesia {
    pub fn sapa() -> String {
        String::from("Halo!")
    }
}

mod inggris {
    pub fn sapa() -> String {
        String::from("Hello!")
    }
}

use indonesia::sapa as sapa_id;
use inggris::sapa as sapa_en;

fn main() {
    println!("{}", sapa_id());
    println!("{}", sapa_en());
}
```
Output:
```
Halo!
Hello!
```

### ⚠️ Jebakan: use hanya berlaku di module tempat ia ditulis
`use` di bagian atas `main.rs` **tidak** ikut masuk ke module lain. Setiap module punya "daftar kontak"-nya sendiri.

```rust
mod matematika {
    pub fn tambah(a: i32, b: i32) -> i32 {
        a + b
    }
}

use matematika::tambah;

mod laporan {
    pub fn cetak() {
        println!("{}", tambah(1, 2));
    }
}

fn main() {
    laporan::cetak();
}
```
Error:
```
error[E0425]: cannot find function `tambah` in this scope
  --> src/main.rs:11:24
   |
11 |         println!("{}", tambah(1, 2));
   |                        ^^^^^^ not found in this scope
   |
help: consider importing this function through its public re-export
   |
10 +     use crate::tambah;
   |
```
Perbaikannya: tulis `use` **di dalam** module `laporan`, misalnya `use crate::matematika::tambah;`, atau panggil dengan path lengkap `crate::matematika::tambah(1, 2)`. Inilah juga alasan kenapa module test selalu menulis `use super::*;` sendiri.

### 1.7 Memindahkan module ke file sendiri
Inline module bagus untuk belajar, tapi tujuan utama module adalah **memecah kode ke beberapa file**. Caranya hanya dua langkah.

**Langkah 1:** buat file baru `src/matematika.rs` berisi **isi** module (tanpa `mod matematika { }` lagi).

```text
latihan_module/
├── Cargo.toml
└── src/
    ├── main.rs
    └── matematika.rs   ← file baru
```

**`src/matematika.rs`**
```rust
pub fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

pub fn kali(a: i32, b: i32) -> i32 {
    a * b
}
```

**Langkah 2:** di `main.rs`, **daftarkan** module itu dengan `mod matematika;` (diakhiri titik koma, tanpa kurung kurawal).

**`src/main.rs`**
```rust
mod matematika;

fn main() {
    println!("2 + 3 = {}", matematika::tambah(2, 3));
    println!("4 x 5 = {}", matematika::kali(4, 5));
}
```
Output:
```
2 + 3 = 5
4 x 5 = 20
```

### Apa arti `mod matematika;`?
Baris ini berarti: "hei compiler, ada module bernama `matematika`, isinya ambil dari file `src/matematika.rs`". Hasilnya **persis sama** dengan menulis `mod matematika { ...isi file... }` di `main.rs`.

| Kode | Arti |
|---|---|
| `mod matematika { ... }` | Membuat module, isinya ditulis langsung di sini |
| `mod matematika;` | Membuat module, isinya **diambil dari file** `matematika.rs` |
| `use matematika::tambah;` | Hanya **jalan pintas** ke item yang sudah ada. Tidak membuat module apa pun |

> 💡 **`mod` bukan `import`.** Kalau kamu pernah melihat bahasa lain, mungkin kamu mengira `use` atau `mod` sama dengan "import file". Di Rust, `mod` **mendaftarkan** file ke dalam pohon module, dan itu ditulis **sekali saja** di module induknya. `use` hanya membuat jalan pintas, dan boleh ditulis di mana saja yang membutuhkan.

### File tanpa `mod` diabaikan
Rust **tidak** otomatis membaca semua file `.rs` di folder `src/`. Kalau kamu lupa menulis `mod matematika;`, file itu dianggap tidak ada:
```
error[E0433]: cannot find module or crate `matematika` in this scope
 --> src/main.rs:2:28
  |
2 |     println!("2 + 3 = {}", matematika::tambah(2, 3));
  |                            ^^^^^^^^^^ use of unresolved module or unlinked crate `matematika`
  |
help: to make use of source file src/matematika.rs, use `mod matematika` in this file to declare the module
  |
1 + mod matematika;
  |
```

### Salah ketik nama file
Kalau kamu menulis `mod matematik;` (kurang huruf `a`), compiler mencari file yang tidak ada:
```
error[E0583]: file not found for module `matematik`
 --> src/main.rs:1:1
  |
1 | mod matematik;
  | ^^^^^^^^^^^^^^
  |
  = help: to create the module `matematik`, create file "src/matematik.rs" or "src/matematik/mod.rs"
  = note: if there is a `mod matematik` elsewhere in the crate already, import it with `use crate::...` instead
```
Nama di `mod` harus **sama persis** dengan nama file (tanpa `.rs`).

### ⚠️ Jebakan: membungkus lagi isi file dengan mod
Kesalahan yang sangat sering dilakukan pemula: menulis ini di `src/matematika.rs`:
```rust
mod matematika {
    pub fn tambah(a: i32, b: i32) -> i32 {
        a + b
    }
}
```
Karena file itu **sudah** menjadi module `matematika`, isinya jadi module `matematika` di dalam module `matematika`. Alamat function-nya berubah menjadi `matematika::matematika::tambah`, dan module dalamnya privat pula:
```
error[E0425]: cannot find function `tambah` in module `matematika`
 --> src/main.rs:4:40
  |
4 |     println!("2 + 3 = {}", matematika::tambah(2, 3));
  |                                        ^^^^^^ not found in `matematika`
  |
note: function `crate::matematika::matematika::tambah` exists but is inaccessible
 --> src/matematika.rs:2:5
  |
2 |     pub fn tambah(a: i32, b: i32) -> i32 {
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not accessible
```
Perbaikannya: hapus pembungkus `mod matematika { }` di dalam file. **Nama file sudah menjadi nama module.**

### 1.8 Module bersarang di dalam folder
Kalau sebuah module mulai besar, ia bisa punya **sub-module** di file terpisah. Contoh: module `hewan` dengan sub-module `kucing` dan `anjing`.

```text
latihan_hewan/
├── Cargo.toml
└── src/
    ├── main.rs
    ├── hewan.rs          ← "pintu masuk" module hewan
    └── hewan/            ← folder bernama sama dengan module
        ├── anjing.rs     ← module hewan::anjing
        └── kucing.rs     ← module hewan::kucing
```

**`src/main.rs`**
```rust
mod hewan;

fn main() {
    println!("{}", hewan::info());
    println!("{}", hewan::kucing::suara());
    println!("{}", hewan::anjing::suara());
    println!("{}", hewan::anjing::kejar_kucing());
}
```

**`src/hewan.rs`**
```rust
pub mod anjing;
pub mod kucing;

pub fn info() -> String {
    String::from("Ada 2 jenis hewan: kucing dan anjing")
}
```

**`src/hewan/kucing.rs`**
```rust
pub fn suara() -> String {
    String::from("Meong!")
}
```

**`src/hewan/anjing.rs`**
```rust
pub fn suara() -> String {
    String::from("Guk guk!")
}

pub fn kejar_kucing() -> String {
    // super = module induk (hewan), lalu masuk ke kucing
    format!("Anjing mengejar kucing yang bilang {}", super::kucing::suara())
}
```
Output:
```
Ada 2 jenis hewan: kucing dan anjing
Meong!
Guk guk!
Anjing mengejar kucing yang bilang Meong!
```

### Aturan mencari file
Saat compiler bertemu `mod xxx;`, ia mencari file berdasarkan **di mana** baris itu ditulis:

| `mod` ditulis di | Baris | Compiler mencari |
|---|---|---|
| `src/main.rs` | `mod hewan;` | `src/hewan.rs` |
| `src/hewan.rs` | `pub mod kucing;` | `src/hewan/kucing.rs` |
| `src/hewan/kucing.rs` | `pub mod anak;` | `src/hewan/kucing/anak.rs` |

Perhatikan juga: di `hewan.rs`, sub-module ditulis `pub mod kucing;`. Tanpa `pub`, `main.rs` tidak bisa mengakses `hewan::kucing` (errornya E0603 `module kucing is private`).

### Gaya lama: mod.rs
Di banyak project lama (dan di internet), kamu akan menemukan gaya ini:
```text
src/
├── main.rs
└── hewan/
    ├── mod.rs        ← pintu masuk, isinya sama dengan hewan.rs tadi
    ├── anjing.rs
    └── kucing.rs
```
File `hewan/mod.rs` berperan sama persis dengan `hewan.rs`. Kode di `main.rs`, `kucing.rs`, dan `anjing.rs` **tidak perlu diubah sama sekali**, outputnya pun sama.

| Gaya | Pintu masuk | Catatan |
|---|---|---|
| Baru (disarankan) | `src/hewan.rs` | Nama file pintu masuk sesuai nama module, mudah dicari di editor |
| Lama | `src/hewan/mod.rs` | Masih didukung. Kelemahannya: kalau banyak module, editor penuh tab bernama `mod.rs` |

Yang **tidak boleh**: memakai keduanya sekaligus untuk module yang sama.
```
error[E0761]: file for module `hewan` found at both "src/hewan.rs" and "src/hewan/mod.rs"
 --> src/main.rs:1:1
  |
1 | mod hewan;
  | ^^^^^^^^^^
  |
  = help: delete or rename one of them to remove the ambiguity
```

### 1.9 Re-export dengan pub use
Kadang struktur folder di dalam module itu **urusan dalam**, dan pemakai tidak perlu tahu. Misalnya toko punya file `produk.rs` dan `kasir.rs`. Pemakai cukup tahu ada `toko::Produk` dan `toko::Kasir`, tidak perlu menulis `toko::produk::Produk`.

`pub use` artinya "ambil item ini, lalu **pajang ulang** di etalase module ini". Ini disebut **re-export**.

Analogi: **resepsionis hotel**. Tamu tidak perlu tahu ruang laundry ada di lantai berapa. Tamu cukup bicara ke resepsionis, dan resepsionis yang meneruskan.

```text
latihan_toko/
└── src/
    ├── main.rs
    ├── toko.rs
    └── toko/
        ├── kasir.rs
        └── produk.rs
```

**`src/toko.rs`**
```rust
mod kasir;
mod produk;

pub use kasir::Kasir;
pub use produk::Produk;
```

**`src/toko/produk.rs`**
```rust
pub struct Produk {
    pub nama: String,
    pub harga: u32,
}

impl Produk {
    pub fn baru(nama: &str, harga: u32) -> Produk {
        Produk {
            nama: nama.to_string(),
            harga,
        }
    }
}
```

**`src/toko/kasir.rs`**
```rust
use super::Produk;

pub struct Kasir {
    nama: String,
}

impl Kasir {
    pub fn baru(nama: &str) -> Kasir {
        Kasir {
            nama: nama.to_string(),
        }
    }

    pub fn layani(&self, produk: &Produk) -> String {
        format!(
            "Kasir {} menjual {} seharga {}",
            self.nama, produk.nama, produk.harga
        )
    }
}
```

**`src/main.rs`**
```rust
mod toko;

use toko::{Kasir, Produk};

fn main() {
    let teh = Produk::baru("Teh manis", 5000);
    let kasir = Kasir::baru("Budi");
    println!("{}", kasir.layani(&teh));
}
```
Output:
```
Kasir Budi menjual Teh manis seharga 5000
```

### Membedah kodenya
- Di `toko.rs`, module `kasir` dan `produk` sengaja dibuat **privat** (`mod`, bukan `pub mod`). Dari luar, folder dalamnya tersembunyi.
- `pub use produk::Produk;` memajang `Produk` langsung di `toko`, sehingga alamatnya menjadi `toko::Produk`.
- Di `kasir.rs`, `use super::Produk;` mengambil `Produk` dari induknya (`toko`), yang tadi sudah dipajang dengan `pub use`.

Kalau `main.rs` mencoba masuk lewat "pintu belakang":
```rust
use toko::produk::Produk;
```
Error:
```
error[E0603]: module `produk` is private
 --> src/main.rs:4:11
  |
4 | use toko::produk::Produk;
  |           ^^^^^^ private module
  |
note: the module `produk` is defined here
 --> src/toko.rs:2:1
  |
2 | mod produk;
  | ^^^^^^^^^^^
help: consider importing this struct through its public re-export instead
  |
4 - use toko::produk::Produk;
4 + use toko::Produk;
  |
```
Compiler langsung menyarankan "pintu depan" hasil re-export: `use toko::Produk;`.

> 💡 Keuntungan `pub use`: kalau suatu hari kamu memindahkan `Produk` ke file lain, pemakai tidak perlu mengubah kodenya. Alamat publiknya tetap `toko::Produk`.

### 1.10 Test di dalam module
Setiap file module boleh punya `#[cfg(test)] mod tests` sendiri. Ini cara yang paling umum: test diletakkan **dekat** dengan kode yang dites.

**`src/matematika.rs`**
```rust
pub fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

pub fn kali(a: i32, b: i32) -> i32 {
    a * b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tambah() {
        assert_eq!(tambah(2, 3), 5);
    }

    #[test]
    fn test_kali() {
        assert_eq!(kali(4, 5), 20);
    }
}
```
Jalankan `cargo test`:
```
running 2 tests
test matematika::tests::test_kali ... ok
test matematika::tests::test_tambah ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
Perhatikan nama test-nya sekarang lengkap dengan path module: `matematika::tests::test_tambah`. Sekarang kamu bisa membaca artinya: function `test_tambah` di module `tests` di module `matematika`.

Sekarang kamu juga paham betul arti `use super::*;`:
- `mod tests` adalah **anak** dari module `matematika`.
- `super` = induknya, yaitu `matematika`.
- `*` = ambil semua, sehingga `tambah` dan `kali` bisa dipanggil langsung.

Karena `tests` adalah anak, test **boleh** mengetes function privat juga. Ini berguna untuk mengecek "urusan dalam" sebuah module.

> 💡 Menjalankan test dari satu module saja: `cargo test matematika`. Cargo menjalankan semua test yang namanya mengandung kata `matematika`.

### ⚠️ Kesalahan umum
| Kode / situasi | Pesan error | Perbaikan |
|---|---|---|
| Memanggil function tanpa `pub` dari luar module | `E0603: function ... is private` | Tambahkan `pub`, atau pakai function publik yang tersedia |
| `pub struct` tapi field tanpa `pub`, lalu dibaca dari luar | `E0616: field ... is private` | Beri `pub` pada field, atau sediakan method getter |
| Membuat struct dengan field privat dari luar module | `E0451: field ... is private` | Sediakan constructor publik seperti `fn baru(...)` |
| Lupa menulis `mod nama;` padahal filenya ada | `E0433: cannot find module or crate ...` | Tambahkan `mod nama;` di module induknya |
| Nama di `mod` beda dengan nama file | `E0583: file not found for module ...` | Samakan nama `mod` dengan nama file (tanpa `.rs`) |
| Ada `hewan.rs` dan `hewan/mod.rs` sekaligus | `E0761: file for module ... found at both ...` | Pilih salah satu gaya, hapus yang lain |
| Membungkus isi file dengan `mod nama { }` lagi | `E0425: cannot find function ...` | Hapus pembungkusnya. Nama file sudah menjadi nama module |
| `use` di `main.rs` diharapkan berlaku di module lain | `E0425: cannot find function ... in this scope` | Tulis `use` di dalam module yang membutuhkannya |
| `use` dua item dengan nama sama | `E0252: the name ... is defined multiple times` | Ganti nama salah satunya dengan `as` |
| Sub-module ditulis `mod kucing;` lalu diakses dari `main.rs` | `E0603: module kucing is private` | Tulis `pub mod kucing;`, atau re-export dengan `pub use` |

### ✍️ Latihan mini
1. Buat inline module `konversi` berisi function publik `celsius_ke_fahrenheit(c: f64) -> f64` dan function privat `kali_sembilan_per_lima(x: f64) -> f64` yang dipakai di dalamnya. Coba panggil function privat dari `main`, baca error-nya, lalu perbaiki.
2. Pindahkan module `konversi` ke file `src/konversi.rs`. Jangan lupa `mod konversi;`. Tambahkan 2 test di dalam file itu.
3. Buat struct `Rekening` di module `bank` dengan field `pub pemilik: String` dan field privat `saldo: u32`. Sediakan `baru`, `saldo()`, dan `setor(&mut self, jumlah: u32)`. Pastikan dari `main` kamu tidak bisa menulis `rek.saldo = 1_000_000;`.
4. Buat struktur folder `src/sekolah.rs`, `src/sekolah/guru.rs`, `src/sekolah/siswa.rs`. Pakai `pub use` di `sekolah.rs` supaya `main.rs` bisa menulis `use sekolah::{Guru, Siswa};`.
5. Di `siswa.rs`, buat function yang memanggil function di `guru.rs` lewat `super::`.

---

## 2. Crate

### 🤔 Apa itu?
**Crate** adalah **satu unit kode yang di-compile sekaligus** oleh Rust. Kalau module adalah laci, maka crate adalah **satu lemari utuh** beserta semua lacinya.

Kata *crate* sendiri artinya "peti kayu" untuk mengirim barang. Cocok: crate adalah "peti" berisi kode yang bisa kamu kirim (bagikan) ke orang lain, atau kamu terima dari orang lain.

Kamu sebenarnya sudah membuat crate sejak Day 1. Setiap `cargo new` menghasilkan satu crate.

### Istilah baru
| Istilah | Arti sederhana |
|---|---|
| **Crate** | Satu unit compile. Punya satu file akar (*crate root*), lalu module-module bercabang dari situ |
| **Crate root** | File awal tempat compiler mulai membaca: `src/main.rs` atau `src/lib.rs` |
| **Package** | Satu folder project yang punya `Cargo.toml`. Berisi satu crate atau lebih |
| **Dependency** | Crate milik orang lain yang dipakai di project-mu |
| **Library** | Kumpulan kode siap pakai yang tidak berdiri sendiri, dipakai oleh program lain |
| **Registry** | "Gudang" tempat crate dibagikan. Gudang resmi Rust adalah **crates.io** |

### 2.1 Package dan crate
Hubungannya seperti ini:
```text
PACKAGE (folder dengan Cargo.toml)
├── crate binary   ← dari src/main.rs   (boleh lebih dari satu)
└── crate library  ← dari src/lib.rs    (maksimal satu)
```
| | Package | Crate |
|---|---|---|
| Analogi | **Kardus kiriman** | **Barang** di dalam kardus |
| Ditandai oleh | File `Cargo.toml` | File akar: `main.rs` atau `lib.rs` |
| Dibuat dengan | `cargo new` | Otomatis dari file akarnya |
| Isinya | Satu crate library (opsional) dan satu atau lebih crate binary | Module-module |

Aturannya:
- Satu package **wajib** punya minimal satu crate.
- Satu package boleh punya **paling banyak satu** crate library.
- Satu package boleh punya **banyak** crate binary.

> 💡 Dalam percakapan sehari-hari, orang sering memakai kata "crate" untuk menyebut package yang dibagikan di crates.io, misalnya "crate rand". Tidak masalah, artinya bisa ditebak dari konteks.

### 2.2 Binary crate vs library crate
| | Binary crate | Library crate |
|---|---|---|
| File akar | `src/main.rs` | `src/lib.rs` |
| Punya `fn main`? | ✅ Wajib | ❌ Tidak |
| Bisa dijalankan dengan `cargo run`? | ✅ Ya, hasilnya program | ❌ Tidak, ia bukan program |
| Tujuan | Menjadi aplikasi yang dijalankan | Dipakai oleh crate lain |
| Dibuat dengan | `cargo new nama` | `cargo new nama --lib` |
| Analogi | **Mobil jadi** yang bisa dikendarai | **Mesin mobil** yang dipasang di banyak mobil |

Coba buat library baru:
```bash
cargo new kalkulator --lib
```
Isi `src/lib.rs` yang dibuatkan Cargo:
```rust
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
```
Tidak ada `fn main`. Library hanya berisi function (dan struct, enum, trait) yang siap dipakai, plus test-nya. Kamu bisa menjalankan `cargo test`, tapi `cargo run` akan menolak karena tidak ada program untuk dijalankan.

### 2.3 main.rs dan lib.rs dalam satu package
Pola yang **sangat umum** di project Rust: logika program ditaruh di `lib.rs`, sedangkan `main.rs` dibuat tipis, hanya membaca input dan memanggil library.

Kenapa?
- Logika di library mudah dites.
- Library bisa dipakai lagi oleh program lain (misalnya versi web dan versi command line).
- `main.rs` jadi pendek dan mudah dibaca.

Contoh package `kasir_warung`:
```text
kasir_warung/
├── Cargo.toml
└── src/
    ├── main.rs     ← crate binary
    ├── lib.rs      ← crate library
    └── diskon.rs   ← module milik library
```

**`src/lib.rs`**
```rust
pub mod diskon;

pub fn hitung_total(harga: u32, jumlah: u32) -> u32 {
    harga * jumlah
}

pub fn format_rupiah(angka: u32) -> String {
    format!("Rp{angka}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hitung_total() {
        assert_eq!(hitung_total(5000, 3), 15000);
    }

    #[test]
    fn test_format_rupiah() {
        assert_eq!(format_rupiah(2000), "Rp2000");
    }
}
```

**`src/diskon.rs`**
```rust
pub fn potong(total: u32, persen: u32) -> u32 {
    total - total * persen / 100
}
```

**`src/main.rs`**
```rust
use kasir_warung::diskon;
use kasir_warung::{format_rupiah, hitung_total};

fn main() {
    let total = hitung_total(12000, 2);
    println!("Total: {}", format_rupiah(total));

    let bayar = diskon::potong(total, 10);
    println!("Setelah diskon 10%: {}", format_rupiah(bayar));
}
```
Output `cargo run`:
```
Total: Rp24000
Setelah diskon 10%: Rp21600
```

### Membedah kodenya
- `main.rs` dan `lib.rs` adalah **dua crate berbeda** di dalam satu package. Bagi `main.rs`, library itu seperti crate orang lain.
- Nama library = nama package di `Cargo.toml` (`kasir_warung`). Kalau nama package memakai tanda `-`, misalnya `kasir-warung`, di kode tetap ditulis dengan `_`: `kasir_warung`.
- `main.rs` **tidak** menulis `mod diskon;`. Module `diskon` milik library, sudah didaftarkan di `lib.rs`. Cukup akses lewat `kasir_warung::diskon`.
- Hanya item `pub` di library yang bisa dipakai `main.rs`.

Kalau `main.rs` memakai `crate::hitung_total`, hasilnya error, karena bagi `main.rs`, `crate` artinya **crate binary itu sendiri**, bukan library:
```
error[E0425]: cannot find function `hitung_total` in the crate root
 --> src/main.rs:2:24
  |
2 |     let total = crate::hitung_total(12000, 2);
  |                        ^^^^^^^^^^^^ not found in the crate root
```

Saat menjalankan `cargo test`, Cargo juga menunjukkan dua crate itu secara terpisah: ada bagian `Running unittests src/lib.rs` (berisi 2 test tadi) dan bagian `Running unittests src/main.rs` (0 test).

### 2.4 crates.io dan docs.rs
Kamu tidak perlu menulis semuanya sendiri. Ribuan programmer membagikan crate buatan mereka secara gratis.

| Situs | Fungsi | Analogi |
|---|---|---|
| [crates.io](https://crates.io) | Gudang resmi crate Rust. Cari crate, lihat versi dan jumlah download | **Toko bangunan**: tempat membeli bahan |
| [docs.rs](https://docs.rs) | Dokumentasi otomatis untuk **setiap** crate di crates.io | **Buku petunjuk** yang ada di dalam kardus |
| [lib.rs](https://lib.rs) | Situs tidak resmi untuk mencari crate per kategori | **Katalog** toko |

Contoh crate populer yang akan sering kamu temui:
| Crate | Kegunaan |
|---|---|
| `rand` | Angka acak |
| `serde` | Mengubah data ke JSON dan sebaliknya |
| `tokio` | Menjalankan banyak pekerjaan sekaligus (*async*) |
| `axum` | Membuat web server / REST API |
| `chrono` | Tanggal dan waktu |
| `clap` | Membaca argumen command line |

Kamu juga bisa mencari dari terminal dengan `cargo search rand`. Hasilnya daftar crate yang namanya mirip, lengkap dengan versi terbaru dan deskripsi singkatnya.

### 2.5 Menambah dependency dengan cargo add
Di Day 7 kamu sudah sempat menjalankan `cargo add rand`. Sekarang kita bedah apa yang sebenarnya terjadi.

```bash
cargo add rand
```
Output:
```
    Updating crates.io index
      Adding rand v0.10.5 to dependencies
             Features:
             + alloc
             + std
             + std_rng
             + sys_rng
             + thread_rng
             - chacha
             - log
             - serde
             - simd_support
             - unbiased
```
Cargo melakukan tiga hal:
1. Mengecek daftar crate terbaru di crates.io (`Updating crates.io index`).
2. Menulis baris baru di bagian `[dependencies]` di `Cargo.toml`.
3. Menampilkan daftar **features** (dibahas di 2.9). Tanda `+` artinya aktif, `-` artinya tidak aktif.

Isi `Cargo.toml` sesudahnya:
```toml
[package]
name = "latihan_rand"
version = "0.1.0"
edition = "2024"

[dependencies]
rand = "0.10.5"
```
Baris `rand = "0.10.5"` bisa juga kamu tulis **manual**. Hasilnya sama. `cargo add` hanya membantu supaya tidak salah ketik dan otomatis memakai versi terbaru.

Saat `cargo build` atau `cargo run` berikutnya, Cargo **mengunduh** crate itu (dan crate lain yang ia butuhkan), lalu meng-compile-nya. Proses ini hanya lama di awal. Setelah itu, hasilnya disimpan.

Perintah lain yang berguna:
| Perintah | Fungsi |
|---|---|
| `cargo add rand` | Menambah dependency versi terbaru |
| `cargo add rand@0.9` | Menambah dependency versi tertentu |
| `cargo remove rand` | Menghapus dependency dari `Cargo.toml` |
| `cargo search kata` | Mencari crate di crates.io |
| `cargo info rand` | Menampilkan info sebuah crate |
| `cargo doc --open` | Membuat dan membuka dokumentasi semua crate yang kamu pakai, secara offline |

### 2.6 Semantic versioning
Nomor versi crate memakai aturan **Semantic Versioning** (*SemVer*): tiga angka `MAJOR.MINOR.PATCH`.

```text
     0 . 10 . 5
     │    │   │
     │    │   └── PATCH : perbaikan bug kecil, aman
     │    └────── MINOR : fitur baru, kode lama tetap jalan
     └─────────── MAJOR : perubahan besar, kode lama BISA rusak
```
Analogi: **aplikasi di HP**.
- Patch: "perbaikan bug". Kamu tidak merasakan bedanya.
- Minor: "ada fitur baru". Cara pakai lama masih sama.
- Major: "tampilan baru total". Kamu mungkin harus belajar ulang.

### Arti `"0.10.5"` di Cargo.toml
Di Cargo, menulis `rand = "0.10.5"` **bukan** berarti "harus persis 0.10.5". Artinya: "versi **0.10.5 atau lebih baru**, asalkan masih **kompatibel**".

Kompatibel artinya angka **pertama yang bukan nol** tidak berubah:
| Ditulis di Cargo.toml | Versi yang boleh dipakai | Yang tidak boleh |
|---|---|---|
| `"1.2.3"` | 1.2.3 sampai sebelum 2.0.0 (misalnya 1.2.9, 1.8.0) | 2.0.0 ke atas |
| `"0.10.5"` | 0.10.5 sampai sebelum 0.11.0 (misalnya 0.10.9) | 0.11.0 ke atas |
| `"0.10"` | 0.10.0 sampai sebelum 0.11.0 | 0.11.0 ke atas |
| `"=0.10.5"` | Hanya 0.10.5 persis | Semua versi lain |

Kenapa versi `0.x` diperlakukan lebih ketat? Karena versi di bawah 1.0 dianggap "masih berkembang", jadi perubahan dari 0.10 ke 0.11 boleh merusak kode lama. Ini persis yang terjadi pada `rand`: cara pakai versi 0.8, 0.9, dan 0.10 berbeda-beda (lihat 2.8).

### 2.7 Cargo.lock, cargo update, dan cargo tree
### Cargo.lock: catatan versi persis
`Cargo.toml` berisi **keinginanmu** ("rand versi 0.10 yang kompatibel"). `Cargo.lock` berisi **kenyataan**: versi persis yang benar-benar dipakai saat ini.

Potongan `Cargo.lock`:
```toml
[[package]]
name = "rand"
version = "0.10.5"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "c3c39e495a89562f371647a166266ac5e2e5e1734a9961edbf41222eab2697d7"
dependencies = [
 "chacha20",
 "getrandom",
 "rand_core",
]
```
| | `Cargo.toml` | `Cargo.lock` |
|---|---|---|
| Ditulis oleh | Kamu (atau `cargo add`) | Cargo, otomatis |
| Isinya | Rentang versi yang diizinkan | Versi persis setiap crate, termasuk crate tidak langsung |
| Boleh diedit manual? | ✅ Boleh | ❌ Jangan |
| Analogi | **Daftar belanja**: "beli susu UHT" | **Struk belanja**: "susu UHT merek X, 1 liter, kode 123" |

Gunanya `Cargo.lock`: kalau temanmu meng-clone project-mu bulan depan, ia mendapat versi yang **persis sama** denganmu, walaupun sudah ada versi baru. Hasil compile jadi bisa diulang (*reproducible*).

> 💡 Untuk project aplikasi (binary), simpan `Cargo.lock` di git bersama kodenya.

### cargo update
Untuk memperbarui versi di `Cargo.lock` ke versi terbaru yang **masih diizinkan** `Cargo.toml`:
```bash
cargo update
```
Output kalau tidak ada versi baru:
```
    Updating crates.io index
     Locking 0 packages to highest Rust 1.99.1 compatible versions
```
`cargo update` **tidak pernah** melompati batas kompatibel. Dengan `rand = "0.10.5"`, ia tidak akan memasang 0.11. Untuk pindah ke versi major baru, ubah `Cargo.toml` sendiri (atau jalankan `cargo add rand@0.11`), lalu sesuaikan kodemu.

### cargo tree
Crate yang kamu pakai juga punya dependency sendiri. `cargo tree` menampilkan pohonnya:
```bash
cargo tree
```
Output:
```
latihan_rand v0.1.0 (/Users/kamu/latihan_rand)
└── rand v0.10.5
    ├── chacha20 v0.10.2
    │   ├── cfg-if v1.0.5
    │   └── rand_core v0.10.1
    ├── getrandom v0.4.4
    │   ├── cfg-if v1.0.5
    │   ├── libc v0.2.191
    │   └── rand_core v0.10.1
    └── rand_core v0.10.1
```
Kamu hanya menambah **satu** crate, tapi ternyata ikut terpasang beberapa crate lain. Inilah alasan kenapa compile pertama terasa lama.

### 2.8 Memakai rand dengan benar
Crate `rand` sering berubah cara pakainya antar versi. Banyak tutorial di internet masih memakai cara lama, jadi kamu perlu tahu bedanya.

| Versi rand | Cara lama yang mungkin kamu lihat di internet | Status |
|---|---|---|
| 0.8 | `rand::thread_rng().gen_range(1..=6)` dengan `use rand::Rng;` | ❌ Sudah tidak ada di 0.10 |
| 0.10 (sekarang) | `rand::rng().random_range(1..=6)` dengan `use rand::RngExt;` | ✅ Dipakai di materi ini |

Contoh lengkap dengan `rand = "0.10.5"`:
```rust
use rand::RngExt;

fn main() {
    let mut rng = rand::rng();

    let dadu = rng.random_range(1..=6);
    println!("Dadu: {dadu}");

    let suhu = rng.random_range(25.0..32.0);
    println!("Suhu Denpasar: {suhu:.1} derajat");

    let koin = rng.random_bool(0.5);
    if koin {
        println!("Koin: gambar");
    } else {
        println!("Koin: angka");
    }

    // jalan pintas tanpa membuat rng sendiri
    let undian = rand::random_range(1..=100);
    println!("Nomor undian: {undian}");
}
```
Contoh output (angkanya **acak**, pasti berbeda setiap dijalankan):
```
Dadu: 2
Suhu Denpasar: 26.2 derajat
Koin: angka
Nomor undian: 64
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `use rand::RngExt;` | Membawa **trait** `RngExt` ke dalam scope. Tanpa baris ini, method `random_range` tidak terlihat (alasannya di bagian 3.4) |
| `rand::rng()` | Membuat **pembuat angka acak** (*random number generator*, disingkat RNG) |
| `let mut rng` | Harus `mut`, karena setiap kali mengambil angka, isi RNG berubah |
| `rng.random_range(1..=6)` | Angka acak dari 1 sampai 6 (`..=` artinya angka 6 ikut) |
| `rng.random_range(25.0..32.0)` | Angka desimal acak dari 25.0 sampai sebelum 32.0 |
| `rng.random_bool(0.5)` | `true` dengan peluang 50% |
| `rand::random_range(1..=100)` | Jalan pintas, tidak perlu membuat `rng` dulu |

### Kalau lupa `use rand::RngExt;`
```
error[E0599]: no method named `random_range` found for struct `ThreadRng` in the current scope
   --> src/main.rs:3:25
    |
  3 |     let dadu: u32 = rng.random_range(1..=6);
    |                         ^^^^^^^^^^^^
...
    = help: items from traits can only be used if the trait is in scope
...
help: trait `RngExt` which provides `random_range` is implemented but not in scope; perhaps you want to import it
    |
  1 + use rand::RngExt;
    |
```
Baca baris terakhir: compiler sudah menunjukkan persis baris yang harus ditambahkan. (Bagian tengah pesan yang panjang dipotong dengan `...`.)

Kalau kamu menyalin kode lama dari internet (`rand::thread_rng()`), hasilnya:
```
error[E0425]: cannot find function `thread_rng` in crate `rand`
```
Artinya kode itu ditulis untuk versi `rand` yang lebih lama. Cek dokumentasi versi yang kamu pakai di docs.rs.

### Pola yang rapi: pisahkan bagian acak dan bagian logika
Angka acak **tidak bisa dites**, karena hasilnya berubah-ubah. Triknya: buat function yang menerima **angka** lalu mengembalikan hasil. Bagian acak cukup ada di `main`.

```rust
use rand::RngExt;

fn menu_hari_ini(nomor: u32) -> String {
    match nomor {
        1 => String::from("Nasi goreng"),
        2 => String::from("Mie ayam"),
        3 => String::from("Sate lilit"),
        _ => String::from("Puasa dulu"),
    }
}

fn main() {
    let nomor = rand::rng().random_range(1..=3);
    let menu = menu_hari_ini(nomor);
    println!("Nomor {nomor}: makan siang hari ini {menu}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_menu() {
        assert_eq!(menu_hari_ini(1), "Nasi goreng");
        assert_eq!(menu_hari_ini(3), "Sate lilit");
        assert_eq!(menu_hari_ini(7), "Puasa dulu");
    }
}
```
Contoh output:
```
Nomor 2: makan siang hari ini Mie ayam
```
`menu_hari_ini` bisa dites dengan angka apa pun, sedangkan bagian acaknya hanya satu baris di `main`. Pola ini akan kamu pakai di Challenge.

> 💡 Tipe `nomor` otomatis menjadi `u32`, karena Rust melihat `nomor` dikirim ke `menu_hari_ini` yang meminta `u32`.

### 2.9 Features
Banyak crate punya bagian **opsional** yang bisa dinyalakan atau dimatikan. Bagian opsional ini disebut **features**.

Analogi: **memesan martabak**. Martabak biasa sudah enak, tapi kamu bisa menambah "topping keju" atau "topping cokelat". Kalau tidak dipesan, tidak dibuat, jadi lebih cepat dan murah.

Di output `cargo add rand` tadi, ada daftar features:
- `+ std`, `+ thread_rng`, dan lainnya: aktif secara bawaan (*default features*).
- `- serde`, `- log`, dan lainnya: tidak aktif. Kalau butuh, nyalakan sendiri.

Cara menyalakan feature:
```bash
cargo add serde --features derive
```
Hasilnya di `Cargo.toml`:
```toml
[dependencies]
serde = { version = "1.0.230", features = ["derive"] }
```
Penulisannya berubah dari teks biasa menjadi bentuk `{ version = ..., features = [...] }`. Untuk sekarang kamu cukup tahu bentuk ini ada. Kamu akan sering melihatnya saat membuat REST API nanti.

### 2.10 Memilih crate yang baik
Siapa saja boleh mengunggah crate ke crates.io. Jadi sebelum memakai crate, cek dulu kualitasnya:

| Cek | Tanda crate yang baik | Lihat di mana |
|---|---|---|
| Jumlah download | Ratusan ribu sampai jutaan | Halaman crate di crates.io |
| Update terakhir | Masih diperbarui dalam 1 tahun terakhir | crates.io, bagian versi |
| Dokumentasi | Ada contoh penggunaan yang jelas | docs.rs |
| Repository | Ada link GitHub, issue ditanggapi | crates.io, link repository |
| Versi | Sudah 1.0 atau lebih, artinya cara pakainya stabil | crates.io |
| Jumlah dependency | Tidak berlebihan untuk tugas yang kecil | `cargo tree` |

> 💡 Jangan menambah crate untuk hal yang bisa kamu tulis dalam 3 baris. Setiap crate menambah waktu compile dan menambah kode orang lain yang harus kamu percaya.

### ⚠️ Kesalahan umum
| Kode / situasi | Pesan error / gejala | Perbaikan |
|---|---|---|
| `random_range` tanpa `use rand::RngExt;` | `E0599: no method named random_range found` | Tambahkan `use rand::RngExt;` |
| Menyalin kode `rand` versi lama | `E0425: cannot find function thread_rng in crate rand` | Pakai `rand::rng()` dan `random_range` |
| Memakai crate tanpa menambahkannya | `E0432: unresolved import rand` (compiler menyarankan `cargo add rand`) | Jalankan `cargo add rand` |
| `crate::nama` di `main.rs` untuk item milik `lib.rs` | `E0425: cannot find function ... in the crate root` | Pakai nama package: `kasir_warung::nama` |
| Menulis `mod diskon;` di `main.rs` padahal sudah ada di `lib.rs` | File di-compile dua kali sebagai dua module berbeda | Akses lewat library: `use kasir_warung::diskon;` |
| `cargo run` di package yang hanya punya `lib.rs` | `error: a bin target must be available for cargo run` | Tambahkan `src/main.rs` atau pakai `cargo test` |
| Mengedit `Cargo.lock` manual | Berantakan | Ubah `Cargo.toml`, lalu biarkan Cargo yang mengurus lock |

### ✍️ Latihan mini
1. Buat package baru dengan `cargo new tebak_dadu`. Tambahkan `rand`, lalu cetak 5 kali lemparan dadu memakai `for`.
2. Lihat `Cargo.toml` dan `Cargo.lock`. Cari versi persis `rand` di `Cargo.lock`.
3. Jalankan `cargo tree`. Berapa crate yang ikut terpasang?
4. Buat package `nilai_siswa` yang punya `src/lib.rs` berisi `pub fn predikat(nilai: u32) -> char` (A, B, C, D), lengkap dengan 3 test. Lalu pakai function itu dari `src/main.rs`.
5. Buka [docs.rs/rand](https://docs.rs/rand), cari halaman trait `RngExt`, lalu temukan method lain selain `random_range`. Coba pakai satu di antaranya.
6. Jawab: kalau `Cargo.toml` berisi `chrono = "0.4"`, apakah `cargo update` boleh memasang versi `0.4.40`? Bagaimana dengan `0.5.0`?

---

## 3. Trait

### 🤔 Apa itu?
**Trait** adalah **kumpulan kemampuan** (method) yang dijanjikan oleh sebuah tipe. Trait hanya berkata "tipe yang punya trait ini **pasti bisa** melakukan hal-hal berikut", tanpa peduli tipenya apa.

Bayangkan **sertifikat keahlian**, misalnya **SIM A**:
- SIM A tidak peduli kamu siapa: Komang, Budi, laki-laki, perempuan, tinggi, pendek.
- SIM A hanya menjamin satu hal: pemiliknya **bisa menyetir mobil**.
- Perusahaan rental mobil tidak bertanya "kamu siapa?", tapi "**punya SIM A?**". Kalau punya, boleh menyewa.

Trait juga begitu:
| Dunia nyata | Rust |
|---|---|
| Sertifikat "SIM A" dengan syarat "bisa menyetir" | `trait Menyetir { fn setir(&self); }` |
| Komang lulus ujian dan mendapat SIM A | `impl Menyetir for Orang { ... }` |
| Rental mobil hanya melayani pemilik SIM A | `fn sewa_mobil(p: &impl Menyetir)` |

Analogi lain: **kontrak kerja**. Kontrak menulis "karyawan wajib bisa: absen, membuat laporan". Siapa pun yang menandatangani kontrak itu wajib memenuhinya, walaupun caranya berbeda-beda.

### Kenapa butuh trait?
Di Day 8 kamu membuat method untuk struct. Tapi bagaimana kalau ada **banyak struct berbeda** yang punya kemampuan **serupa**? Misalnya `Kucing`, `Anjing`, dan `Burung` sama-sama bisa bersuara. Tanpa trait, kamu tidak punya cara untuk menulis **satu** function yang menerima ketiganya. Dengan trait, bisa.

Kamu juga **sudah memakai trait** tanpa sadar:
| Yang kamu pakai | Trait di baliknya |
|---|---|
| `#[derive(Debug)]` lalu `{:?}` | Trait `Debug` |
| `.clone()` | Trait `Clone` |
| `println!("{}", angka)` | Trait `Display` |
| `rng.random_range(...)` | Trait `RngExt` dari crate `rand` |
| `a == b` | Trait `PartialEq` |

### 3.1 Mendefinisikan trait
```rust
trait Perkenalan {
    fn perkenalkan(&self) -> String;
}
```
| Kode | Arti |
|---|---|
| `trait Perkenalan` | Membuat trait bernama `Perkenalan`. Nama trait memakai **PascalCase** (huruf besar di awal setiap kata), sama seperti struct |
| `fn perkenalkan(&self) -> String;` | **Tanda tangan** (*signature*) method: nama, parameter, tipe kembalian. Diakhiri `;`, **tanpa isi** |

Trait hanya berisi "daftar janji". Isinya (cara melakukannya) diserahkan ke setiap tipe.

### 3.2 Implementasi trait untuk sebuah tipe
Untuk "menandatangani kontrak", tulis `impl NamaTrait for NamaTipe { ... }`, lalu isi semua method yang dijanjikan.

```rust
trait Perkenalan {
    fn perkenalkan(&self) -> String;
}

struct Siswa {
    nama: String,
    kelas: u8,
}

struct Guru {
    nama: String,
    mapel: String,
}

impl Perkenalan for Siswa {
    fn perkenalkan(&self) -> String {
        format!("Halo, aku {}, kelas {}.", self.nama, self.kelas)
    }
}

impl Perkenalan for Guru {
    fn perkenalkan(&self) -> String {
        format!("Selamat pagi, saya Pak {}, guru {}.", self.nama, self.mapel)
    }
}

fn main() {
    let komang = Siswa {
        nama: String::from("Komang"),
        kelas: 7,
    };
    let budi = Guru {
        nama: String::from("Budi"),
        mapel: String::from("Matematika"),
    };

    println!("{}", komang.perkenalkan());
    println!("{}", budi.perkenalkan());
}
```
Output:
```
Halo, aku Komang, kelas 7.
Selamat pagi, saya Pak Budi, guru Matematika.
```
`Siswa` dan `Guru` adalah dua struct yang berbeda, dengan field berbeda. Tapi keduanya sekarang punya method `perkenalkan()` dengan tanda tangan yang **sama**. Isi method-nya boleh berbeda.

### `impl Tipe` vs `impl Trait for Tipe`
| | `impl Siswa { ... }` (Day 8) | `impl Perkenalan for Siswa { ... }` |
|---|---|---|
| Isinya | Method khusus milik `Siswa` | Method yang **dijanjikan** trait |
| Boleh menambah method sesukanya? | ✅ Boleh | ❌ Hanya method yang ada di trait |
| Boleh dipakai bersamaan? | ✅ Satu tipe boleh punya keduanya | ✅ |

### Error: lupa mengisi method yang dijanjikan
```rust
impl Perkenalan for Siswa {}
```
Error:
```
error[E0046]: not all trait items implemented, missing: `perkenalkan`
 --> src/main.rs:9:1
  |
2 |     fn perkenalkan(&self) -> String;
  |     -------------------------------- `perkenalkan` from trait
...
9 | impl Perkenalan for Siswa {}
  | ^^^^^^^^^^^^^^^^^^^^^^^^^ missing `perkenalkan` in implementation
```
Kontrak harus dipenuhi **semuanya**.

### Error: menambah method yang tidak ada di trait
```rust
impl Perkenalan for Siswa {
    fn perkenalkan(&self) -> String {
        format!("Halo, aku {}", self.nama)
    }

    fn pamit(&self) -> String {
        String::from("Dadah!")
    }
}
```
Error:
```
error[E0407]: method `pamit` is not a member of trait `Perkenalan`
  --> src/main.rs:14:5
   |
14 | /     fn pamit(&self) -> String {
15 | |         String::from("Dadah!")
16 | |     }
   | |_____^ not a member of trait `Perkenalan`
```
Kalau `Siswa` butuh method `pamit`, taruh di blok `impl Siswa { ... }` biasa.

### Error: tanda tangan tidak sama
```rust
impl Perkenalan for Siswa {
    fn perkenalkan(&self) -> &str {
        &self.nama
    }
}
```
Error:
```
error[E0053]: method `perkenalkan` has an incompatible type for trait
  --> src/main.rs:10:30
   |
10 |     fn perkenalkan(&self) -> &str {
   |                              ^^^^ expected `String`, found `&str`
   |
note: type in trait
  --> src/main.rs:2:30
   |
 2 |     fn perkenalkan(&self) -> String;
   |                              ^^^^^^
   = note: expected signature `fn(&Siswa) -> String`
              found signature `fn(&Siswa) -> &str`
```
Trait menjanjikan `String`, jadi implementasinya juga harus mengembalikan `String`.

### 3.3 Required method dan default method
Method di trait ada dua jenis:
| Jenis | Ciri | Wajib diisi oleh setiap tipe? |
|---|---|---|
| **Required method** | Hanya tanda tangan, diakhiri `;` | ✅ Wajib |
| **Default method** | Sudah punya isi `{ ... }` | ❌ Tidak. Boleh dipakai apa adanya, boleh **di-override** (ditimpa) |

Analogi: kontrak kerja berkata "jam kerja standar 8 jam" (default). Karyawan biasa ikut aturan itu. Satpam shift malam punya aturan sendiri (override).

```rust
trait Karyawan {
    // required method: wajib diisi setiap tipe
    fn nama(&self) -> String;

    // default method: sudah ada isinya, boleh dipakai apa adanya
    fn absen(&self) -> String {
        format!("{} hadir pukul 08.00", self.nama())
    }

    fn jam_kerja(&self) -> u32 {
        8
    }
}

struct Kasir {
    nama: String,
}

struct Satpam {
    nama: String,
}

impl Karyawan for Kasir {
    fn nama(&self) -> String {
        self.nama.clone()
    }
    // absen dan jam_kerja memakai versi default
}

impl Karyawan for Satpam {
    fn nama(&self) -> String {
        format!("Pak {}", self.nama)
    }

    // override: menimpa versi default
    fn absen(&self) -> String {
        format!("{} hadir pukul 22.00 (shift malam)", self.nama())
    }

    fn jam_kerja(&self) -> u32 {
        12
    }
}

fn main() {
    let kasir = Kasir {
        nama: String::from("Komang"),
    };
    let satpam = Satpam {
        nama: String::from("Budi"),
    };

    println!("{}", kasir.absen());
    println!("Jam kerja: {}", kasir.jam_kerja());
    println!("{}", satpam.absen());
    println!("Jam kerja: {}", satpam.jam_kerja());
}
```
Output:
```
Komang hadir pukul 08.00
Jam kerja: 8
Pak Budi hadir pukul 22.00 (shift malam)
Jam kerja: 12
```

### Membedah kodenya
- `Kasir` hanya mengisi `nama`. Method `absen` dan `jam_kerja` otomatis ikut dari versi default.
- `Satpam` mengisi `nama`, lalu **menimpa** `absen` dan `jam_kerja` dengan versinya sendiri.
- Perhatikan default method `absen` memanggil `self.nama()`. Default method **boleh memanggil required method**, walaupun belum tahu isinya. Saat dijalankan, Rust memakai `nama()` milik tipe yang bersangkutan. Itulah kenapa kasir dicetak `Komang` dan satpam dicetak `Pak Budi`.

> 💡 Pola "sedikit required method, banyak default method yang memanggilnya" sangat umum. Tipe baru cukup mengisi sedikit, tapi langsung mendapat banyak kemampuan. Challenge hari ini memakai pola ini.

### 3.4 Trait harus di-use supaya method-nya terlihat
Ini aturan yang sering bikin bingung: method dari trait **hanya bisa dipanggil kalau trait-nya ada di scope** (sudah di-`use` atau didefinisikan di module yang sama).

```rust
mod sekolah {
    pub trait Perkenalan {
        fn perkenalkan(&self) -> String;
    }

    pub struct Siswa {
        pub nama: String,
    }

    impl Perkenalan for Siswa {
        fn perkenalkan(&self) -> String {
            format!("Halo, aku {}", self.nama)
        }
    }
}

use sekolah::Siswa;

fn main() {
    let s = Siswa {
        nama: String::from("Komang"),
    };
    println!("{}", s.perkenalkan());
}
```
Error:
```
error[E0599]: no method named `perkenalkan` found for struct `Siswa` in the current scope
  --> src/main.rs:23:22
   |
 3 |         fn perkenalkan(&self) -> String;
   |            ----------- the method is available for `Siswa` here
...
 6 |     pub struct Siswa {
   |     ---------------- method `perkenalkan` not found for this struct
...
23 |     println!("{}", s.perkenalkan());
   |                      ^^^^^^^^^^^ method not found in `Siswa`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Perkenalan` which provides `perkenalkan` is implemented but not in scope; perhaps you want to import it
   |
 1 + use crate::sekolah::Perkenalan;
   |
```
Perbaikannya: bawa trait-nya juga.
```rust
use sekolah::{Perkenalan, Siswa};
```
Output setelah diperbaiki:
```
Halo, aku Komang
```

Sekarang kamu paham kenapa `rand` butuh `use rand::RngExt;`. `random_range` adalah method dari **trait** `RngExt`. Tanpa trait itu di scope, method-nya "tidak terlihat", persis seperti contoh di atas.

> 💡 Kenapa Rust dibuat begini? Karena dua trait berbeda boleh punya method dengan nama sama. Dengan mewajibkan `use`, Rust tahu persis method milik trait mana yang kamu maksud.

### 3.5 Trait sebagai parameter
Inilah kekuatan utama trait: kamu bisa menulis **satu function** yang menerima **tipe apa saja**, asalkan tipe itu punya trait tertentu.

```rust
trait Hewan {
    fn nama(&self) -> String;
    fn suara(&self) -> String;
}

struct Kucing;
struct Sapi;

impl Hewan for Kucing {
    fn nama(&self) -> String {
        String::from("Kucing")
    }

    fn suara(&self) -> String {
        String::from("Meong")
    }
}

impl Hewan for Sapi {
    fn nama(&self) -> String {
        String::from("Sapi")
    }

    fn suara(&self) -> String {
        String::from("Mooo")
    }
}

// "terima apa saja, asalkan tipe itu sudah implement Hewan"
fn bersuara(h: &impl Hewan) {
    println!("{} berkata: {}!", h.nama(), h.suara());
}

fn main() {
    let kucing = Kucing;
    let sapi = Sapi;

    bersuara(&kucing);
    bersuara(&sapi);
    bersuara(&kucing); // masih bisa, karena tadi hanya dipinjam
}
```
Output:
```
Kucing berkata: Meong!
Sapi berkata: Mooo!
Kucing berkata: Meong!
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `struct Kucing;` | Struct **tanpa field** (disebut *unit struct*). Cocok kalau tipe itu tidak perlu menyimpan data apa pun |
| `let kucing = Kucing;` | Membuat nilai unit struct, cukup tulis namanya |
| `h: &impl Hewan` | Parameter `h` adalah **pinjaman** (`&`, Day 7) dari **tipe apa pun yang implement `Hewan`** |
| `h.nama()` | Boleh dipanggil, karena trait `Hewan` menjamin method `nama` pasti ada |

Bandingkan dengan tanpa trait: kamu harus membuat `bersuara_kucing(k: &Kucing)` dan `bersuara_sapi(s: &Sapi)` yang isinya sama persis. Dengan trait, cukup satu function. Kalau besok ada `Bebek`, function `bersuara` tidak perlu diubah sama sekali. Cukup `impl Hewan for Bebek`.

Di dalam function, kamu **hanya** boleh memakai method yang ada di trait `Hewan`. Function `bersuara` tidak tahu (dan tidak peduli) apakah `h` itu kucing atau sapi.

### Error: tipe yang tidak punya trait-nya
```rust
struct Batu;

fn main() {
    bersuara(&Kucing);
    bersuara(&Batu);
}
```
Error:
```
error[E0277]: the trait bound `Batu: Hewan` is not satisfied
  --> src/main.rs:20:14
   |
20 |     bersuara(&Batu);
   |     -------- ^^^^^ unsatisfied trait bound
   |     |
   |     required by a bound introduced by this call
   |
help: the trait `Hewan` is not implemented for `Batu`
  --> src/main.rs:6:1
   |
 6 | struct Batu;
   | ^^^^^^^^^^^
help: the trait `Hewan` is implemented for `Kucing`
  --> src/main.rs:8:1
   |
 8 | impl Hewan for Kucing {
   | ^^^^^^^^^^^^^^^^^^^^^
note: required by a bound in `bersuara`
  --> src/main.rs:14:22
   |
14 | fn bersuara(h: &impl Hewan) {
   |                      ^^^^^ required by this bound in `bersuara`
```
"`Batu: Hewan` is not satisfied" dibaca "syarat **Batu punya trait Hewan** tidak terpenuhi". Batu tidak punya "sertifikat" Hewan, jadi ditolak, persis seperti rental mobil menolak orang tanpa SIM. Kata **trait bound** artinya "syarat trait" yang harus dipenuhi sebuah tipe.

> 💡 Di Day 10 (Generic) kamu akan melihat cara penulisan lain untuk hal yang sama: `fn bersuara<T: Hewan>(h: &T)`. Artinya sama. Untuk hari ini, `&impl Hewan` sudah cukup.

### 3.6 Mengembalikan impl Trait
`impl Trait` juga bisa dipakai sebagai **tipe kembalian**. Artinya: "function ini mengembalikan sesuatu yang punya trait ini, tapi pemanggil tidak perlu tahu tipe persisnya".

```rust
trait Minuman {
    fn nama(&self) -> String;
    fn harga(&self) -> u32;
}

struct Kopi {
    gula: bool,
}

impl Minuman for Kopi {
    fn nama(&self) -> String {
        if self.gula {
            String::from("Kopi manis")
        } else {
            String::from("Kopi pahit")
        }
    }

    fn harga(&self) -> u32 {
        8000
    }
}

// "aku mengembalikan sesuatu yang bisa diperlakukan sebagai Minuman"
fn menu_andalan() -> impl Minuman {
    Kopi { gula: false }
}

fn main() {
    let m = menu_andalan();
    println!("Menu andalan: {} ({})", m.nama(), m.harga());
}
```
Output:
```
Menu andalan: Kopi pahit (8000)
```
Analogi: **paket misteri** di warung kopi. Kamu tahu isinya "minuman", jadi pasti bisa diminum, tapi kamu tidak perlu tahu persis minuman apa. Pemanggil (`main`) hanya boleh memakai method dari trait `Minuman`.

### ⚠️ Batasan: hanya satu tipe
`impl Trait` di tipe kembalian tetap harus **satu tipe yang sama** di semua cabang:
```rust
fn pilih_minuman(pagi: bool) -> impl Minuman {
    if pagi { Kopi } else { Teh }
}
```
Error:
```
error[E0308]: `if` and `else` have incompatible types
  --> src/main.rs:21:29
   |
21 |     if pagi { Kopi } else { Teh }
   |               ----          ^^^ expected `Kopi`, found `Teh`
   |               |
   |               expected because of this
   |
help: you could change the return type to be a boxed trait object
   |
20 - fn pilih_minuman(pagi: bool) -> impl Minuman {
20 + fn pilih_minuman(pagi: bool) -> Box<dyn Minuman> {
   |
```
Compiler menyarankan `Box<dyn Minuman>`. Kata kunci `dyn` adalah cara untuk menampung "tipe apa saja yang punya trait ini" yang baru diketahui saat program berjalan. Ini dibahas di Day 14 (Smart Pointer). Untuk sekarang, ingat saja: **`impl Trait` sebagai kembalian = satu tipe tetap**.

### 3.7 Lebih dari satu trait sekaligus
Sebuah tipe boleh punya banyak trait, dan sebuah parameter boleh mensyaratkan **beberapa trait sekaligus** dengan tanda `+`.

```rust
trait Terbang {
    fn terbang(&self) -> String;
}

trait Berenang {
    fn berenang(&self) -> String;
}

struct Bebek;
struct Ikan;

impl Terbang for Bebek {
    fn terbang(&self) -> String {
        String::from("Bebek terbang rendah")
    }
}

impl Berenang for Bebek {
    fn berenang(&self) -> String {
        String::from("Bebek berenang di kolam")
    }
}

impl Berenang for Ikan {
    fn berenang(&self) -> String {
        String::from("Ikan berenang di laut")
    }
}

// parameter ini harus bisa terbang DAN berenang
fn lomba_triathlon(peserta: &(impl Terbang + Berenang)) {
    println!("{}", peserta.terbang());
    println!("{}", peserta.berenang());
}

fn main() {
    lomba_triathlon(&Bebek);
    println!("{}", Ikan.berenang());
}
```
Output:
```
Bebek terbang rendah
Bebek berenang di kolam
Ikan berenang di laut
```
- `Bebek` punya dua "sertifikat": `Terbang` dan `Berenang`. Setiap trait ditulis di blok `impl` sendiri.
- `&(impl Terbang + Berenang)` artinya "pinjaman dari tipe yang punya **kedua** trait". Tanda kurung diperlukan karena ada `&` di depannya.
- `Ikan` hanya punya `Berenang`, jadi kalau dikirim ke `lomba_triathlon`, hasilnya error `the trait bound Ikan: Terbang is not satisfied` (E0277), mirip contoh `Batu` tadi.

### 3.8 Derive: trait yang dibuatkan otomatis
Di Day 8 kamu menulis `#[derive(Debug)]` sebagai "label otomatis" supaya struct bisa dicetak dengan `{:?}`. Sekarang kamu tahu yang sebenarnya: `Debug` adalah **trait**, dan `#[derive(...)]` menyuruh compiler **menuliskan `impl` trait itu secara otomatis** untukmu.

Tanpa derive, kamu harus menulis `impl Debug for Titik { ... }` sendiri. Dengan derive, cukup satu baris.

Trait yang paling sering di-derive:
| Trait | Kemampuan yang didapat | Contoh pemakaian |
|---|---|---|
| `Debug` | Bisa dicetak untuk programmer dengan `{:?}` atau `{:#?}` | `println!("{:?}", t)` |
| `Clone` | Bisa disalin secara eksplisit dengan `.clone()` | `let b = a.clone();` |
| `Copy` | Disalin **otomatis** saat di-assign, tidak di-move (Day 6) | `let b = a;` lalu `a` masih bisa dipakai |
| `PartialEq` | Bisa dibandingkan dengan `==` dan `!=` | `a == b` |
| `Default` | Punya nilai awal "kosong" lewat `Tipe::default()` | `Titik::default()` |

```rust
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Titik {
    x: i32,
    y: i32,
}

fn main() {
    let a = Titik { x: 3, y: 4 };

    // Debug: bisa dicetak dengan {:?}
    println!("{:?}", a);

    // Copy: a disalin otomatis, a tetap bisa dipakai
    let b = a;
    println!("a = {:?}, b = {:?}", a, b);

    // PartialEq: bisa dibandingkan dengan == dan !=
    println!("a == b? {}", a == b);
    println!("a != Titik {{ x: 0, y: 0 }}? {}", a != Titik { x: 0, y: 0 });

    // Default: nilai "kosong" untuk setiap field
    let nol = Titik::default();
    println!("default = {:?}", nol);
}
```
Output:
```
Titik { x: 3, y: 4 }
a = Titik { x: 3, y: 4 }, b = Titik { x: 3, y: 4 }
a == b? true
a != Titik { x: 0, y: 0 }? true
default = Titik { x: 0, y: 0 }
```
> 💡 Di dalam teks `println!`, `{{` dan `}}` artinya mencetak tanda kurung kurawal apa adanya.

Nilai `Default` untuk tipe-tipe dasar:
| Tipe | Nilai default |
|---|---|
| Angka (`i32`, `u32`, `f64`, ...) | `0` atau `0.0` |
| `bool` | `false` |
| `String` | `""` (teks kosong) |
| `char` | karakter kosong (kode 0) |

### Struct berisi String
`Copy` hanya boleh untuk tipe yang **seluruhnya ada di stack** (Day 6). Struct yang punya field `String` cukup memakai `Clone`:
```rust
#[derive(Debug, Clone, PartialEq, Default)]
struct Siswa {
    nama: String,
    nilai: u32,
    lulus: bool,
}

fn main() {
    let komang = Siswa {
        nama: String::from("Komang"),
        nilai: 90,
        lulus: true,
    };

    let salinan = komang.clone();
    println!("{:?}", salinan);
    println!("Sama? {}", komang == salinan);

    let kosong = Siswa::default();
    println!("{:?}", kosong);

    // Default juga berguna untuk mengisi sisa field
    let budi = Siswa {
        nama: String::from("Budi"),
        ..Default::default()
    };
    println!("{:#?}", budi);
}
```
Output:
```
Siswa { nama: "Komang", nilai: 90, lulus: true }
Sama? true
Siswa { nama: "", nilai: 0, lulus: false }
Siswa {
    nama: "Budi",
    nilai: 0,
    lulus: false,
}
```
- `..Default::default()` artinya "field yang tidak kutulis, isi dengan nilai default".
- `{:#?}` adalah versi `{:?}` yang lebih rapi: setiap field di baris sendiri.

### Error: membandingkan tanpa PartialEq
```rust
struct Titik {
    x: i32,
    y: i32,
}

fn main() {
    let a = Titik { x: 1, y: 2 };
    let b = Titik { x: 1, y: 2 };
    println!("{}", a == b);
}
```
Error:
```
error[E0369]: binary operation `==` cannot be applied to type `Titik`
 --> src/main.rs:9:22
  |
9 |     println!("{}", a == b);
  |                    - ^^ - Titik
  |                    |
  |                    Titik
  |
note: an implementation of `PartialEq` might be missing for `Titik`
 --> src/main.rs:1:1
  |
1 | struct Titik {
  | ^^^^^^^^^^^^ must implement `PartialEq`
help: consider annotating `Titik` with `#[derive(PartialEq)]`
  |
1 + #[derive(PartialEq)]
2 | struct Titik {
  |
```
Rust tidak menebak cara membandingkan struct buatanmu. Kamu harus memberi kemampuan itu, dan cara termudah adalah `#[derive(PartialEq)]`.

### Error: Copy pada struct berisi String
```rust
#[derive(Debug, Clone, Copy)]
struct Siswa {
    nama: String,
    nilai: u32,
}
```
Error:
```
error[E0204]: the trait `Copy` cannot be implemented for this type
 --> src/main.rs:2:8
  |
1 | #[derive(Debug, Clone, Copy)]
  |                        ---- in this derive macro expansion
2 | struct Siswa {
  |        ^^^^^
3 |     nama: String,
  |     ------------ this field does not implement `Copy`
```
`String` menyimpan data di heap, jadi tidak boleh disalin diam-diam. Hapus `Copy`, cukup `Clone`.

Satu lagi: setiap tipe yang `Copy` **wajib** juga `Clone`. Kalau menulis `#[derive(Debug, Copy)]` saja, compiler menolak dengan error `the trait bound Titik: Clone is not satisfied` (E0277) dan menyarankan `#[derive(Clone)]`. Jadi selalu tulis berpasangan: `#[derive(Clone, Copy)]`.

> 💡 Kalau kamu memanggil `.clone()` pada tipe yang sudah `Copy`, `cargo clippy` akan memberi saran `using clone on type ... which implements the Copy trait`. Cukup tulis `let c = a;`.

### 3.9 Membuat Display sendiri
`Debug` (`{:?}`) ditujukan untuk **programmer**: menampilkan isi struct apa adanya. Untuk tampilan yang rapi bagi **pengguna**, Rust memakai trait `Display` (`{}`).

`Display` **tidak bisa di-derive**, karena Rust tidak tahu kamu ingin tampilannya seperti apa. Kamu harus menulis `impl`-nya sendiri.

Kalau struct dicetak dengan `{}` tanpa Display:
```rust
struct Uang {
    rupiah: u32,
}

fn main() {
    let harga = Uang { rupiah: 25000 };
    println!("Harga: {}", harga);
}
```
Error:
```
error[E0277]: `Uang` doesn't implement `std::fmt::Display`
 --> src/main.rs:7:27
  |
7 |     println!("Harga: {}", harga);
  |                      --   ^^^^^ `Uang` cannot be formatted with the default formatter
  |                      |
  |                      required by this formatting parameter
  |
help: the trait `std::fmt::Display` is not implemented for `Uang`
 --> src/main.rs:1:1
  |
1 | struct Uang {
  | ^^^^^^^^^^^
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
```

Implementasi `Display`:
```rust
use std::fmt;

struct Uang {
    rupiah: u32,
}

impl fmt::Display for Uang {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Rp{}", self.rupiah)
    }
}

fn main() {
    let harga = Uang { rupiah: 25000 };
    println!("Harga: {}", harga);
    println!("Harga: {harga}");

    // to_string() ikut tersedia gratis setelah Display dibuat
    let teks: String = harga.to_string();
    println!("Panjang teks: {}", teks.len());
}
```
Output:
```
Harga: Rp25000
Harga: Rp25000
Panjang teks: 7
```

### Membedah kodenya
Bagian ini terlihat seram, tapi sebenarnya selalu sama. Anggap saja **template** yang tinggal disalin:
| Kode | Arti |
|---|---|
| `use std::fmt;` | Membawa module `fmt` (*format*) dari library standar |
| `impl fmt::Display for Uang` | "Uang menandatangani kontrak Display" |
| `fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result` | Satu-satunya required method di `Display`. Tanda tangannya **harus persis** seperti ini |
| `f: &mut fmt::Formatter` | "Kertas" tempat menulis hasil tampilan |
| `fmt::Result` | Tanda berhasil atau gagal menulis. Kamu cukup mengembalikan hasil `write!` |
| `write!(f, "Rp{}", self.rupiah)` | Seperti `format!`, tapi menulis ke `f`. **Tanpa `;`** karena hasilnya dikembalikan |

Yang perlu kamu ubah setiap kali hanya dua hal: **nama tipe** setelah `for`, dan **isi `write!`**.

Bonus gratis: setiap tipe yang punya `Display` otomatis punya method `.to_string()`. Kamu sudah sering memakai `.to_string()` pada `&str` dan angka. Sekarang kamu tahu asalnya: dari trait `Display`.

### Debug dan Display bersamaan
Satu struct boleh punya keduanya. Biasanya `Debug` di-derive untuk keperluan programmer, `Display` ditulis manual untuk pengguna.
```rust
use std::fmt;

#[derive(Debug)]
struct Siswa {
    nama: String,
    nilai: u32,
}

impl fmt::Display for Siswa {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let predikat = if self.nilai >= 80 { "A" } else { "B" };
        write!(
            f,
            "{} (nilai {}, predikat {})",
            self.nama, self.nilai, predikat
        )
    }
}

fn main() {
    let komang = Siswa {
        nama: String::from("Komang"),
        nilai: 88,
    };
    let budi = Siswa {
        nama: String::from("Budi"),
        nilai: 75,
    };

    println!("{}", komang);
    println!("{}", budi);
    println!("{:?}", budi);
}
```
Output:
```
Komang (nilai 88, predikat A)
Budi (nilai 75, predikat B)
Siswa { nama: "Budi", nilai: 75 }
```
| | `Debug` | `Display` |
|---|---|---|
| Placeholder | `{:?}` dan `{:#?}` | `{}` |
| Untuk siapa | Programmer (mencari bug) | Pengguna program |
| Cara membuat | `#[derive(Debug)]` | Tulis `impl fmt::Display` sendiri |
| Bonus | Tidak ada | `.to_string()` |

### 3.10 Orphan rule
Bolehkah kamu menulis `impl` trait apa saja untuk tipe apa saja? **Tidak.** Aturannya dalam satu kalimat:

> **Kamu boleh menulis `impl Trait for Tipe` hanya kalau trait-nya ATAU tipenya buatanmu sendiri (didefinisikan di crate-mu).**

Aturan ini disebut **orphan rule** (aturan "anak yatim"): sebuah `impl` tidak boleh "yatim", ia harus punya "orang tua" di crate-mu.

Contoh yang ditolak: trait `Display` milik library standar, tipe tuple `(i32, i32)` juga milik library standar.
```rust
use std::fmt;

impl fmt::Display for (i32, i32) {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.0, self.1)
    }
}
```
Error:
```
error[E0117]: only traits defined in the current crate can be implemented for arbitrary types
 --> src/main.rs:3:1
  |
3 | impl fmt::Display for (i32, i32) {
  | ^^^^^^^^^^^^^^^^^^^^^^----------
  |                       |
  |                       this is not defined in the current crate because tuples are always foreign
  |
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: for more information see https://doc.rust-lang.org/reference/items/implementations.html#orphan-rules
  = note: define and implement a trait or new type instead
```
Baris terakhir memberi solusi: "buat trait atau tipe baru".

```rust
use std::fmt;

// tipe buatan sendiri + trait milik std: BOLEH
struct Koordinat {
    x: i32,
    y: i32,
}

impl fmt::Display for Koordinat {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// trait buatan sendiri + tipe milik std: BOLEH
trait Sapa {
    fn sapa(&self) -> String;
}

impl Sapa for i32 {
    fn sapa(&self) -> String {
        format!("Halo, aku angka {}", self)
    }
}

fn main() {
    println!("{}", Koordinat { x: 1, y: 2 });
    println!("{}", 7.sapa());
}
```
Output:
```
(1, 2)
Halo, aku angka 7
```

| Trait milik | Tipe milik | Boleh `impl`? |
|---|---|---|
| Kamu | Kamu | ✅ Boleh |
| Kamu | Orang lain (std, crate lain) | ✅ Boleh |
| Orang lain | Kamu | ✅ Boleh |
| Orang lain | Orang lain | ❌ E0117 |

Kenapa ada aturan ini? Bayangkan dua crate berbeda sama-sama menulis `impl Display for (i32, i32)` dengan isi berbeda. Kalau kamu memakai keduanya, Rust tidak tahu harus memilih yang mana. Orphan rule mencegah bentrokan seperti itu sejak awal.

### 3.11 Trait vs struct
Pemula sering tertukar antara keduanya. Ini perbandingannya:
| | Struct | Trait |
|---|---|---|
| Pertanyaan yang dijawab | "Data apa yang **disimpan**?" | "Apa yang **bisa dilakukan**?" |
| Isi | Field (data) | Tanda tangan method (dan method default) |
| Analogi | **KTP**: nama, alamat, tanggal lahir | **SIM**: bisa menyetir |
| Bisa dibuat nilainya? | ✅ `Siswa { ... }` | ❌ Trait bukan nilai, tidak bisa dibuat langsung |
| Hubungan | Satu struct boleh punya banyak trait | Satu trait boleh dimiliki banyak struct |
| Penulisan | `struct Nama { field: Tipe }` | `trait Nama { fn method(&self); }` |
| Menambah perilaku | `impl Nama { ... }` | `impl Trait for Nama { ... }` |

> 💡 Cara mudah mengingat: **struct adalah kata benda** (Kucing, Siswa, Produk), **trait adalah kata sifat atau kemampuan** (BisaBersuara, Terbang, Display).

### ⚠️ Kesalahan umum
| Kode / situasi | Pesan error | Perbaikan |
|---|---|---|
| `impl Trait for Tipe {}` tanpa mengisi required method | `E0046: not all trait items implemented` | Isi semua method yang tidak punya default |
| Menambah method yang tidak ada di trait ke blok `impl Trait for` | `E0407: method ... is not a member of trait` | Pindahkan ke blok `impl Tipe { }` biasa |
| Tanda tangan method beda dengan di trait | `E0053: method ... has an incompatible type for trait` | Salin tanda tangan persis dari trait |
| Memanggil method trait tanpa `use` trait-nya | `E0599: no method named ... found` | `use` trait-nya, misalnya `use sekolah::Perkenalan;` |
| Mengirim tipe tanpa trait ke `&impl Trait` | `E0277: the trait bound ... is not satisfied` | Tambahkan `impl Trait for Tipe` |
| Mengembalikan dua tipe berbeda dari `-> impl Trait` | `E0308: if and else have incompatible types` | Kembalikan satu tipe saja (cara lain di Day 14) |
| `{}` untuk struct tanpa Display | `E0277: ... doesn't implement std::fmt::Display` | Tulis `impl fmt::Display`, atau pakai `{:?}` dengan derive Debug |
| `==` untuk struct tanpa PartialEq | `E0369: binary operation == cannot be applied` | `#[derive(PartialEq)]` |
| `derive(Copy)` pada struct berisi `String` | `E0204: the trait Copy cannot be implemented` | Pakai `Clone` saja |
| `derive(Copy)` tanpa `Clone` | `E0277: the trait bound ...: Clone is not satisfied` | Tulis `#[derive(Clone, Copy)]` |
| `impl` trait orang lain untuk tipe orang lain | `E0117: only traits defined in the current crate ...` | Buat struct sendiri, atau trait sendiri |

### ✍️ Latihan mini
1. Buat trait `Bentuk` dengan method `luas(&self) -> f64` dan `nama(&self) -> String`. Implementasikan untuk struct `Persegi { sisi: f64 }` dan `Lingkaran { jari_jari: f64 }` (pakai `std::f64::consts::PI`).
2. Tambahkan default method `info(&self) -> String` di `Bentuk` yang mengembalikan misalnya `"Persegi dengan luas 16.00"`. Lalu override untuk `Lingkaran`.
3. Buat function `cetak_bentuk(b: &impl Bentuk)` dan panggil dengan kedua struct.
4. Buat struct `Suhu { celsius: f64 }` dengan `Display` yang mencetak `"30.5°C"`. Tes dengan `assert_eq!(suhu.to_string(), "30.5°C");`.
5. Buat struct `Nilai { angka: u32 }` dengan `#[derive(Debug, Clone, Copy, PartialEq, Default)]`. Tulis test yang mengecek `Nilai::default()` sama dengan `Nilai { angka: 0 }`.
6. Coba tulis `impl std::fmt::Display for bool`. Baca error-nya, lalu jelaskan dengan kata-katamu sendiri kenapa ditolak.

---

## 4. Rangkuman

| Topik | Inti |
|---|---|
| Module | Wadah bernama untuk mengelompokkan kode. Dibuat dengan `mod nama { ... }` atau `mod nama;` (isi dari file) |
| Privasi | Semua item privat secara default. `pub` membukanya. Module anak boleh melihat isi induknya |
| `pub struct` | Hanya nama struct yang publik. Setiap field perlu `pub` sendiri. Varian `pub enum` otomatis publik |
| Path | `crate::` dari akar, `super::` naik satu tingkat, `self::` module saat ini. Pemisahnya `::` |
| `use` dan `as` | `use` membuat jalan pintas, hanya berlaku di module tempat ditulis. `as` mengganti nama |
| Module di file | `mod hewan;` di induk, isinya di `src/hewan.rs`. Sub-module di `src/hewan/kucing.rs`. Gaya lama: `hewan/mod.rs` |
| `pub use` | Re-export: memajang ulang item supaya alamat publiknya pendek, struktur dalam tetap tersembunyi |
| Test di module | `#[cfg(test)] mod tests { use super::*; }` di setiap file. Nama test memuat path module |
| Package dan crate | Package = folder dengan `Cargo.toml`. Crate = unit compile, akarnya `main.rs` (binary) atau `lib.rs` (library) |
| `main.rs` dan `lib.rs` | Logika di library, `main.rs` memakainya lewat nama package, misalnya `kasir_warung::hitung_total` |
| Dependency | `cargo add nama` menulis ke `[dependencies]`. Cari di crates.io, baca dokumentasi di docs.rs |
| SemVer | `MAJOR.MINOR.PATCH`. `"0.10.5"` artinya 0.10.5 sampai sebelum 0.11.0 |
| `Cargo.lock` | Catatan versi persis. `cargo update` memperbarui dalam batas kompatibel. `cargo tree` melihat pohon dependency |
| `rand` 0.10 | `use rand::RngExt;` lalu `rand::rng().random_range(1..=6)` |
| Trait | Kumpulan kemampuan yang dijanjikan. `trait Nama { fn method(&self); }` lalu `impl Nama for Tipe { ... }` |
| Required dan default | Required wajib diisi. Default sudah punya isi, boleh di-override |
| Trait di scope | Method trait hanya terlihat kalau trait-nya di-`use` |
| `&impl Trait` | Parameter yang menerima tipe apa saja yang punya trait itu. `impl A + B` untuk beberapa trait |
| `-> impl Trait` | Mengembalikan satu tipe tertentu yang punya trait itu, tanpa menyebut nama tipenya |
| Derive | `Debug`, `Clone`, `Copy`, `PartialEq`, `Default` dibuatkan otomatis. `Copy` butuh `Clone` dan tidak bisa untuk `String` |
| `Display` | Ditulis manual dengan `fn fmt` dan `write!`. Membuat `{}` dan `.to_string()` bisa dipakai |
| Orphan rule | Boleh `impl` kalau trait-nya atau tipenya buatanmu sendiri |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Apa beda `mod matematika;` dan `use matematika::tambah;`?
2. Struct `pub struct Akun { pub nama: String, saldo: u32 }` ada di module `bank`. Dari `main`, bisakah kamu membaca `akun.saldo`? Bisakah kamu membuat `bank::Akun { nama: ..., saldo: ... }` langsung?
3. Di file `src/hewan/kucing.rs`, kamu ingin memanggil function `info()` yang ada di `src/hewan.rs`. Tulis path-nya dengan `super::`.
4. Compiler mencari file apa saja saat bertemu `mod toko;` di `main.rs`?
5. Apa beda binary crate dan library crate? Bolehkah satu package punya keduanya?
6. Kalau `Cargo.toml` berisi `rand = "0.10.5"`, apakah `cargo update` akan memasang `rand 0.11.0`? Kenapa?
7. Apa fungsi `Cargo.lock`, dan kenapa jangan diedit manual?
8. Kenapa `rng.random_range(1..=6)` error kalau tidak ada `use rand::RngExt;`?
9. Apa beda required method dan default method?
10. Kenapa `fn pilih(pagi: bool) -> impl Minuman` tidak bisa mengembalikan `Kopi` di satu cabang dan `Teh` di cabang lain?
11. Kenapa `Display` tidak bisa di-derive, padahal `Debug` bisa?
12. Bolehkah kamu menulis `impl std::fmt::Display for i32`? Bolehkah `impl Sapa for i32` kalau `Sapa` trait buatanmu?

<details>
<summary>Lihat jawaban</summary>

1. `mod matematika;` **mendaftarkan** module (isinya diambil dari `src/matematika.rs`) dan ditulis sekali saja di module induknya. `use matematika::tambah;` hanya membuat **jalan pintas** ke item yang sudah ada, supaya bisa ditulis `tambah(...)` saja.
2. Tidak bisa keduanya. `saldo` privat, jadi membacanya memberi error E0616 dan membuat struct secara langsung memberi error E0451. Module `bank` perlu menyediakan constructor (misalnya `Akun::baru`) dan getter (misalnya `saldo()`).
3. `super::info()`. `super` dari `kucing` adalah module `hewan`.
4. `src/toko.rs` atau `src/toko/mod.rs`. Kalau keduanya ada, error E0761. Kalau tidak ada sama sekali, error E0583.
5. Binary crate (akar `src/main.rs`) punya `fn main` dan menghasilkan program yang bisa dijalankan. Library crate (akar `src/lib.rs`) tidak punya `main` dan dipakai oleh crate lain. Satu package boleh punya satu library dan banyak binary sekaligus.
6. Tidak. Untuk versi `0.x`, yang dianggap kompatibel hanya versi dengan angka kedua yang sama, yaitu 0.10.x. Versi 0.11.0 boleh berisi perubahan yang merusak kode lama.
7. `Cargo.lock` mencatat versi **persis** setiap crate yang dipakai, sehingga hasil compile bisa diulang dengan sama di komputer lain. Ia ditulis otomatis oleh Cargo. Kalau mau mengubah versi, ubah `Cargo.toml` atau jalankan `cargo update`.
8. Karena `random_range` adalah method dari **trait** `RngExt`. Method trait hanya bisa dipanggil kalau trait-nya ada di scope.
9. Required method hanya berupa tanda tangan (diakhiri `;`) dan **wajib** diisi oleh setiap tipe. Default method sudah punya isi, sehingga tipe boleh langsung memakainya atau menimpanya (override).
10. Karena `-> impl Trait` artinya function mengembalikan **satu** tipe tertentu, hanya saja namanya disembunyikan. `Kopi` dan `Teh` adalah dua tipe berbeda. Untuk mengembalikan tipe berbeda-beda, butuh `Box<dyn Minuman>` (Day 14).
11. Karena tampilan untuk pengguna adalah keputusan kamu: Rust tidak bisa menebak apakah `Uang` harus tampil sebagai `Rp25000`, `25.000 rupiah`, atau yang lain. `Debug` bisa dibuat otomatis karena formatnya sudah baku (nama struct dan semua field).
12. `impl std::fmt::Display for i32` **tidak boleh** (E0117), karena trait dan tipenya sama-sama milik library standar (orphan rule). `impl Sapa for i32` **boleh**, karena trait `Sapa` buatanmu sendiri.

</details>

---

## 5. Challenge

### 🟡 Kebun Binatang
Buat project baru `kebun_binatang`. Program ini memperkenalkan beberapa hewan memakai **satu trait** yang sama, dengan kode yang dipecah ke beberapa **module dan file**, lalu memakai crate **`rand`** untuk mengundi hewan yang bersuara.

**Struktur folder yang diminta:**
```text
kebun_binatang/
├── Cargo.toml
└── src/
    ├── main.rs          ← fn perkenalkan, undian, dan main
    ├── hewan.rs         ← trait Hewan, daftar sub-module, pub use
    └── hewan/
        ├── kucing.rs    ← struct Kucing (+ Display)
        ├── anjing.rs    ← struct Anjing
        └── burung.rs    ← struct Burung (override deskripsi)
```

**Trait yang harus dibuat** (di `src/hewan.rs`):
```rust
pub trait Hewan {
    fn nama(&self) -> String;
    fn suara(&self) -> String;

    fn deskripsi(&self) -> String {
        // default: gabungkan nama() dan suara()
        // contoh hasil: Kucing Oyen bersuara "Meong"
    }
}
```

**Syarat:**
- Tiga struct: `Kucing`, `Anjing`, `Burung`, masing-masing punya field `nama: String` dan constructor `baru(nama: &str)`. Setiap struct ada di file sendiri di folder `src/hewan/`.
- Ketiganya implement `Hewan`. `Kucing` dan `Anjing` memakai `deskripsi` **default**. `Burung` **meng-override** `deskripsi`, misalnya `Burung Kenari terbang sambil bernyanyi "Cuit cuit"`.
- Di `src/hewan.rs`, sub-module dibuat privat (`mod kucing;`), lalu di-re-export dengan `pub use`, sehingga `main.rs` cukup menulis `use hewan::{Anjing, Burung, Hewan, Kucing};`.
- Buat function `fn perkenalkan(h: &impl Hewan)` di `main.rs` yang mencetak deskripsi hewan, lalu panggil untuk ketiga hewan.
- Implement `std::fmt::Display` untuk minimal satu struct (misalnya `Kucing` tampil sebagai `🐱 Oyen si kucing`), lalu cetak dengan `{}`.
- Tambahkan `rand` dengan `cargo add rand`. Undi angka 1 sampai 3, lalu pakai `match` di sebuah function (misalnya `fn siapa_bersuara(nomor: u32) -> String`) untuk menentukan hewan mana yang bersuara. Angka di luar 1 sampai 3 menghasilkan `"(hening...)"`.
- Minimal **5 unit test**, tersebar di beberapa file. Contoh yang bisa dites:
  - `suara()` milik `Kucing` adalah `"Meong"`
  - `deskripsi()` milik `Kucing` memakai versi default
  - `deskripsi()` milik `Burung` memakai versi override
  - `to_string()` milik `Kucing` sesuai `Display`
  - `siapa_bersuara(2)` menghasilkan suara anjing
  - `siapa_bersuara(99)` menghasilkan `"(hening...)"`
- Tidak boleh ada warning saat `cargo build` (termasuk `never used`).
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**, dan `cargo test` lulus semua.

**Contoh output** (baris terakhir acak, bisa berbeda setiap dijalankan):
```
=== Selamat datang di Kebun Binatang Rust ===
Penghuni hari ini:
- Kucing Oyen bersuara "Meong"
- Anjing Bruno bersuara "Guk guk"
- Burung Kenari terbang sambil bernyanyi "Cuit cuit"

Kartu nama: 🐱 Oyen si kucing

Undian nomor 3: "Cuit cuit"
```
Kalau dijalankan lagi, baris terakhir bisa menjadi:
```
Undian nomor 1: "Meong"
```

Contoh output `cargo test` (urutannya bisa berbeda):
```
running 8 tests
test hewan::anjing::tests::test_deskripsi_anjing ... ok
test hewan::anjing::tests::test_nama_anjing ... ok
test hewan::kucing::tests::test_display_kucing ... ok
test hewan::kucing::tests::test_suara_kucing ... ok
test tests::test_nomor_di_luar_jangkauan ... ok
test tests::test_siapa_bersuara ... ok
test hewan::kucing::tests::test_deskripsi_kucing_pakai_default ... ok
test hewan::burung::tests::test_deskripsi_burung_override ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

**Petunjuk:**
- Kerjakan bertahap. Mulai dengan semuanya di `main.rs` (trait, tiga struct, `perkenalkan`) sampai jalan. Setelah itu baru pindahkan ke file-file module. Dengan begitu kamu memisahkan "error logika" dan "error module".
- Isi `src/hewan.rs` kira-kira seperti ini:
  ```rust
  mod anjing;
  mod burung;
  mod kucing;

  pub use anjing::Anjing;
  pub use burung::Burung;
  pub use kucing::Kucing;

  pub trait Hewan {
      // ...
  }
  ```
- Di setiap file hewan (misalnya `src/hewan/kucing.rs`), trait `Hewan` ada di module induk. Bawa dengan `use super::Hewan;` sebelum menulis `impl Hewan for Kucing`.
- Di `main.rs`, jangan lupa ikut `use` trait `Hewan`. Tanpa itu, method `suara()` tidak terlihat (ingat bagian 3.4).
- Untuk membuat tanda kutip `"` di dalam teks, tulis `\"`, contohnya `format!("{} bersuara \"{}\"", self.nama(), self.suara())`.
- Untuk `Display` di `kucing.rs`, tambahkan `use std::fmt;` di atas file, lalu salin template dari bagian 3.9.
- Bagian acak cukup satu baris di `main`: `let nomor = rand::rng().random_range(1..=3);` (dengan `use rand::RngExt;` di atas). Yang dites adalah `siapa_bersuara`, bukan angka acaknya.
- Di dalam `match`, kamu boleh membuat hewan langsung lalu memanggil method-nya, misalnya `1 => Kucing::baru("Oyen").suara(),`.
- Test di `src/hewan/kucing.rs` butuh `use super::*;`. Karena `kucing.rs` sudah menulis `use super::Hewan;`, method trait juga ikut terlihat di test.

**Bonus:**
- Tambahkan struct keempat, misalnya `Sapi`, cukup dengan membuat file `src/hewan/sapi.rs`, menambah `mod sapi;` dan `pub use sapi::Sapi;` di `hewan.rs`, lalu memperbarui `siapa_bersuara` dan rentang undian. Perhatikan: function `perkenalkan` **tidak perlu diubah sama sekali**.
- Tambahkan default method `fn bersuara_n_kali(&self, n: u32) -> String` di trait yang mengulang suara sebanyak `n` kali (petunjuk: `.repeat(n as usize)` pada `String`, atau `for`), lengkap dengan test-nya.
- Tambahkan trait kedua `BisaTerbang` dengan method `ketinggian_maks(&self) -> u32`, implement hanya untuk `Burung`, lalu buat function `fn pamer_terbang(h: &(impl Hewan + BisaTerbang))`.
- Implement `Display` untuk ketiga hewan, lalu tambahkan `#[derive(Debug, Clone, PartialEq)]` dan tes bahwa `Kucing::baru("Oyen") == Kucing::baru("Oyen")`.
- Pindahkan semua module ke `src/lib.rs` (crate library), sehingga `main.rs` hanya berisi `main` dan memakai `kebun_binatang::hewan::...`.

---

⬅️ **Sebelumnya: [Day 08: Struct, Method & Enum](../D08-Struct-Enum/README.md)**

➡️ **Selanjutnya: [Day 10: Generic, Operator & Option](../D10-Generic-Option/README.md)**
