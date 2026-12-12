# 🦀 Day 14: Smart Pointer

> **Target hari ini:** kamu paham apa itu **smart pointer**, bisa memakai `Box`, `Rc`, `RefCell`, `Cell`, dan `Weak` di situasi yang tepat, mengerti bagaimana operator `*` dan trait `Deref` bekerja, bisa menulis kode pembersihan otomatis dengan trait `Drop`, lalu menutup Minggu 2 dengan **Boss Challenge: Todo CLI**.
>
> ⏱️ Perkiraan waktu: 5–6 jam untuk materi, ditambah 3–4 jam untuk Boss Challenge. Ini hari yang **berat** 🔴, jadi sangat disarankan dipecah: hari pertama bagian 1 sampai 3, hari kedua bagian 4 dan 5, hari ketiga Boss Challenge.

> 💡 Hari ini adalah "puncak" dari ownership yang kamu pelajari di Day 4, Day 6, dan Day 7. Semua smart pointer di bawah ini sebenarnya hanya **cara lain untuk mengatur siapa pemilik data dan kapan data dibersihkan**. Kalau kamu ragu soal stack, heap, move, atau borrowing, baca ulang sebentar bagian itu dulu.

## Daftar Isi
1. [Smart Pointer](#1-smart-pointer)
   - [1.1 Mengingat lagi: pointer adalah alamat](#11-mengingat-lagi-pointer-adalah-alamat)
   - [1.2 Reference vs smart pointer](#12-reference-vs-smart-pointer)
   - [1.3 Box: menyimpan data di heap](#13-box-menyimpan-data-di-heap)
   - [1.4 Tipe rekursif](#14-tipe-rekursif)
   - [1.5 Trait object: satu Vec, banyak tipe](#15-trait-object-satu-vec-banyak-tipe)
   - [1.6 Mengingat lagi Box dyn Error](#16-mengingat-lagi-box-dyn-error)
   - [1.7 Peta smart pointer](#17-peta-smart-pointer)
2. [Dereference](#2-dereference)
   - [2.1 Operator bintang pada reference](#21-operator-bintang-pada-reference)
   - [2.2 Operator bintang pada Box](#22-operator-bintang-pada-box)
   - [2.3 Membuat smart pointer sendiri](#23-membuat-smart-pointer-sendiri)
   - [2.4 Trait Deref](#24-trait-deref)
   - [2.5 Trait DerefMut](#25-trait-derefmut)
   - [2.6 Deref coercion](#26-deref-coercion)
3. [Cleanup](#3-cleanup)
   - [3.1 Trait Drop](#31-trait-drop)
   - [3.2 Urutan pembersihan](#32-urutan-pembersihan)
   - [3.3 Tidak boleh memanggil drop sebagai method](#33-tidak-boleh-memanggil-drop-sebagai-method)
   - [3.4 Membersihkan lebih awal](#34-membersihkan-lebih-awal)
   - [3.5 RAII: buka di awal, tutup otomatis](#35-raii-buka-di-awal-tutup-otomatis)
   - [3.6 Kenapa Rust tidak butuh garbage collector](#36-kenapa-rust-tidak-butuh-garbage-collector)
4. [Multiple Ownership](#4-multiple-ownership)
   - [4.1 Saat satu pemilik tidak cukup](#41-saat-satu-pemilik-tidak-cukup)
   - [4.2 Rc: pemilik bersama](#42-rc-pemilik-bersama)
   - [4.3 Menghitung pemilik dengan strong_count](#43-menghitung-pemilik-dengan-strong_count)
   - [4.4 Rc hanya bisa dibaca](#44-rc-hanya-bisa-dibaca)
   - [4.5 Rc tidak aman untuk thread](#45-rc-tidak-aman-untuk-thread)
   - [4.6 Box vs Rc](#46-box-vs-rc)
5. [Interior Mutability](#5-interior-mutability)
   - [5.1 Masalahnya: ingin mengubah data di balik reference biasa](#51-masalahnya-ingin-mengubah-data-di-balik-reference-biasa)
   - [5.2 RefCell: meminjam dengan buku catatan](#52-refcell-meminjam-dengan-buku-catatan)
   - [5.3 Aturan dicek saat program jalan](#53-aturan-dicek-saat-program-jalan)
   - [5.4 Meminjam dengan aman: try_borrow_mut](#54-meminjam-dengan-aman-try_borrow_mut)
   - [5.5 Cell: untuk nilai kecil yang bisa di-copy](#55-cell-untuk-nilai-kecil-yang-bisa-di-copy)
   - [5.6 Gabungan Rc dan RefCell](#56-gabungan-rc-dan-refcell)
   - [5.7 Contoh nyata: pengirim palsu di test](#57-contoh-nyata-pengirim-palsu-di-test)
   - [5.8 Reference cycle dan memory leak](#58-reference-cycle-dan-memory-leak)
   - [5.9 Weak: menunjuk tanpa memiliki](#59-weak-menunjuk-tanpa-memiliki)
   - [5.10 Memilih smart pointer yang tepat](#510-memilih-smart-pointer-yang-tepat)
6. [Rangkuman](#6-rangkuman)
7. [Challenge](#7-challenge)

---

## 1. Smart Pointer

### 🤔 Apa itu?
**Smart pointer** adalah **pointer yang punya kemampuan tambahan**. Ia tidak hanya menyimpan alamat data, tapi juga **memiliki** data itu dan **mengurusnya**: kapan dibersihkan, siapa saja yang boleh memakai, dan bagaimana cara mengubahnya.

Kata "smart" (pintar) membedakannya dari pointer biasa yang "bodoh": pointer biasa hanya tahu alamat, tidak peduli apa yang terjadi dengan datanya.

### 1.1 Mengingat lagi: pointer adalah alamat
Di Day 4 kamu belajar tentang **heap** sebagai **gudang dengan nomor rak**. Saat kamu menyimpan barang di gudang, kamu mendapat **kertas berisi nomor rak**. Kertas itu disebut **pointer**: sebuah **alamat** yang menunjuk ke lokasi data di memori.

```text
     STACK                         HEAP (gudang)
  ┌────────────────┐
  │ kertas:        │             ┌──────────────┐
  │  rak no. 0x7A ─┼────────────▶│ barang       │  rak 0x7A
  └────────────────┘             └──────────────┘
```

Pointer-nya sendiri kecil (8 byte di komputer 64-bit) dan disimpan di **stack**. Barangnya bisa besar dan disimpan di **heap**.

Kamu sebenarnya sudah memakai pointer sejak Day 7: **reference** (`&`) adalah pointer.

```rust
fn main() {
    let nama = String::from("Komang");
    let r = &nama; // r menyimpan ALAMAT nama, bukan salinannya
    println!("{r}");
}
```
Output:
```
Komang
```

### 1.2 Reference vs smart pointer
| | Reference (`&T`) | Smart pointer |
|---|---|---|
| Analogi | **Meminjam** kertas nomor rak milik orang lain | **Memegang sendiri** kertas nomor rak, dan bertanggung jawab atas barangnya |
| Memiliki data? | ❌ Hanya meminjam | ✅ Memiliki (atau ikut memiliki) |
| Membersihkan data? | ❌ Tidak pernah | ✅ Saat smart pointer-nya dibersihkan |
| Kemampuan tambahan | Tidak ada | Ada: menghitung pemilik, mengecek pinjaman saat program jalan, dan lain-lain |
| Contoh | `&String`, `&str`, `&mut Vec<i32>` | `Box<T>`, `Rc<T>`, `RefCell<T>`, `String`, `Vec<T>` |

Kejutan kecil: **`String` dan `Vec` adalah smart pointer!** Coba ingat isinya:

```text
   String di STACK                    HEAP
  ┌──────────────────┐
  │ pointer ─────────┼──────────▶ [ K o m a n g ]
  │ panjang  = 6     │
  │ kapasitas = 6    │
  └──────────────────┘
```

`String` menyimpan pointer ke heap, **memiliki** teks di heap, dan punya kemampuan tambahan (mencatat panjang, bisa bertambah dengan `push_str`, membersihkan heap saat dibuang). Itu persis definisi smart pointer. Jadi kamu sudah memakai smart pointer sejak Day 4 tanpa sadar.

Ciri teknis sebuah smart pointer di Rust: biasanya ia berupa **struct** yang mengimplementasikan dua trait:

| Trait | Fungsinya | Dibahas di |
|---|---|---|
| `Deref` | Supaya smart pointer bisa dipakai **seperti reference** (pakai `*`) | Bagian 2 |
| `Drop` | Menentukan **apa yang terjadi saat smart pointer dibuang** | Bagian 3 |

### 1.3 Box: menyimpan data di heap
`Box<T>` adalah smart pointer paling sederhana. Tugasnya hanya satu: **menaruh data di heap**, dan menyimpan pointer-nya di stack.

Analogi: kamu punya **kotak di gudang dengan nomor rak**. Barangnya ada di gudang (heap), kamu hanya memegang kertas nomor raknya (pointer di stack). Saat kamu membuang kertasnya, petugas gudang otomatis mengosongkan raknya.

```rust
fn main() {
    let angka = Box::new(5);
    println!("angka = {angka}");

    let total = *angka + 10;
    println!("total = {total}");
}
```
Output:
```
angka = 5
total = 15
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `Box::new(5)` | Taruh angka `5` di heap, kembalikan sebuah `Box<i32>` yang menunjuk ke sana |
| `println!("{angka}")` | `Box` bisa langsung dicetak, hasilnya isi kotaknya |
| `*angka` | "Ambil isi kotaknya". Tanda `*` disebut **dereference**, dibahas di bagian 2 |
| Akhir `main` | `angka` keluar dari scope: pointer di stack dibuang **dan** angka di heap ikut dibersihkan |

```text
     STACK                    HEAP
  ┌──────────────┐          ┌─────┐
  │ angka ───────┼─────────▶│  5  │
  └──────────────┘          └─────┘
```

Menaruh satu angka `i32` di heap sebenarnya tidak berguna (angka kecil lebih cepat di stack). Contoh di atas hanya untuk melihat cara kerjanya. `Box` berguna di **tiga situasi**:

| Situasi | Contoh | Dibahas di |
|---|---|---|
| Data **besar** yang ingin dipindah-pindah tanpa menyalin isinya | Array berisi ribuan angka | Di bawah ini |
| Ukuran tipe **tidak bisa diketahui** saat compile | Tipe rekursif | 1.4 |
| Ingin menyimpan **berbagai tipe berbeda** yang punya trait yang sama | `Vec<Box<dyn Bentuk>>` | 1.5 |

### Data besar: yang dipindah hanya kertas nomor raknya
```rust
use std::mem::size_of_val;

fn main() {
    let biasa: [u8; 1000] = [0; 1000];
    let di_heap: Box<[u8; 1000]> = Box::new([0; 1000]);

    println!("Array biasa di stack : {} byte", size_of_val(&biasa));
    println!("Box di stack         : {} byte", size_of_val(&di_heap));
    println!("Isi Box di heap      : {} byte", di_heap.len());
}
```
Output:
```
Array biasa di stack : 1000 byte
Box di stack         : 8 byte
Isi Box di heap      : 1000 byte
```
`size_of_val` adalah function bawaan yang memberi tahu **berapa byte** sebuah nilai di tempatnya. Array biasa memakan 1000 byte di stack. `Box` hanya memakan 8 byte di stack (pointer-nya saja), karena isinya ada di heap. Saat `Box` dipindah (move) ke function lain, yang disalin hanya 8 byte itu, bukan 1000 byte.

> 💡 `di_heap.len()` bisa dipanggil langsung dari `Box`, padahal `len` adalah method milik array. Ini berkat **deref coercion**, yang dibahas di bagian 2.6.

### 1.4 Tipe rekursif
**Tipe rekursif** adalah tipe yang **di dalamnya berisi dirinya sendiri**. Contoh di dunia nyata: **gerbong kereta**. Setiap gerbong berisi penumpang dan **gerbong berikutnya** (atau tidak ada lagi, kalau itu gerbong terakhir).

Kita coba tulis daftar angka berbentuk gerbong seperti itu:
```rust
enum Daftar {
    Isi(i32, Daftar),
    Kosong,
}

fn main() {}
```
Error:
```
error[E0072]: recursive type `Daftar` has infinite size
 --> src/main.rs:1:1
  |
1 | enum Daftar {
  | ^^^^^^^^^^^
2 |     Isi(i32, Daftar),
  |              ------ recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 |     Isi(i32, Box<Daftar>),
  |              ++++      +
```
Artinya: "tipe rekursif `Daftar` ukurannya **tak terhingga**".

Kenapa tak terhingga? Rust harus tahu ukuran setiap tipe saat compile (supaya bisa ditaruh di stack). Coba hitung ukuran `Daftar`:

```text
Daftar = i32 + Daftar
       = i32 + (i32 + Daftar)
       = i32 + (i32 + (i32 + Daftar))
       = ... tidak pernah selesai
```

Seperti cermin yang saling berhadapan: bayangannya tidak ada ujungnya. Solusinya ada di pesan `help`: beri **indirection** (penunjuk tidak langsung). Daripada menaruh gerbong berikutnya **di dalam** gerbong ini, simpan saja **nomor rak** gerbong berikutnya. Nomor rak (pointer) ukurannya selalu 8 byte, berapa pun panjang keretanya.

```rust
#[derive(Debug)]
enum Daftar {
    Isi(i32, Box<Daftar>),
    Kosong,
}

use Daftar::{Isi, Kosong};

fn jumlahkan(daftar: &Daftar) -> i32 {
    match daftar {
        Isi(nilai, sisa) => nilai + jumlahkan(sisa),
        Kosong => 0,
    }
}

fn main() {
    let daftar = Isi(1, Box::new(Isi(2, Box::new(Isi(3, Box::new(Kosong))))));
    println!("{daftar:?}");
    println!("Jumlah: {}", jumlahkan(&daftar));
}
```
Output:
```
Isi(1, Isi(2, Isi(3, Kosong)))
Jumlah: 6
```

Sekarang ukuran `Daftar` sudah pasti: `i32` (4 byte) ditambah `Box` (8 byte), plus sedikit penanda varian. Bentuknya di memori:

```text
  STACK               HEAP
┌──────────┐      ┌──────────┐      ┌──────────┐      ┌────────┐
│ Isi(1, ──┼─────▶│ Isi(2, ──┼─────▶│ Isi(3, ──┼─────▶│ Kosong │
└──────────┘      └──────────┘      └──────────┘      └────────┘
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `Box<Daftar>` | Gerbong berikutnya disimpan di heap, di sini hanya nomor raknya |
| `use Daftar::{Isi, Kosong};` | Supaya bisa menulis `Isi(...)` saja, bukan `Daftar::Isi(...)` (Day 9) |
| `jumlahkan(sisa)` | `sisa` bertipe `&Box<Daftar>`, tapi function meminta `&Daftar`. Rust mengubahnya otomatis (deref coercion, bagian 2.6) |
| `Kosong => 0` | **Base case** dari recursion (Day 6). Tanpa ini, recursion tidak pernah berhenti |

> 💡 Daftar bergaya gerbong seperti ini disebut **linked list**. Di Rust sehari-hari kamu hampir selalu memakai `Vec`, yang jauh lebih cepat. Linked list di sini hanya contoh paling sederhana dari tipe rekursif. Contoh tipe rekursif yang lebih nyata: **struktur folder** (folder berisi folder), **pohon keluarga**, atau **komentar yang punya balasan** (balasan bisa punya balasan lagi).

### 1.5 Trait object: satu Vec, banyak tipe
Ingat aturan `Vec` di Day 12: **semua isinya harus bertipe sama**. Bagaimana kalau kita ingin satu daftar berisi persegi **dan** segitiga?

```rust
struct Persegi {
    sisi: f64,
}

struct Segitiga {
    alas: f64,
    tinggi: f64,
}

fn main() {
    let semua = vec![
        Persegi { sisi: 4.0 },
        Segitiga {
            alas: 6.0,
            tinggi: 3.0,
        },
    ];
}
```
Error:
```
error[E0308]: mismatched types
  --> src/main.rs:13:9
   |
13 | /         Segitiga {
14 | |             alas: 6.0,
15 | |             tinggi: 3.0,
16 | |         },
   | |_________^ expected `Persegi`, found `Segitiga`
```
Rust melihat isi pertama adalah `Persegi`, jadi ia mengharapkan semuanya `Persegi`.

Solusinya: buat **trait** (Day 9) yang dimiliki keduanya, lalu simpan sebagai **trait object**.

```rust
trait Bentuk {
    fn nama(&self) -> String;
    fn luas(&self) -> f64;
}

struct Persegi {
    sisi: f64,
}

struct Segitiga {
    alas: f64,
    tinggi: f64,
}

impl Bentuk for Persegi {
    fn nama(&self) -> String {
        String::from("Persegi")
    }
    fn luas(&self) -> f64 {
        self.sisi * self.sisi
    }
}

impl Bentuk for Segitiga {
    fn nama(&self) -> String {
        String::from("Segitiga")
    }
    fn luas(&self) -> f64 {
        self.alas * self.tinggi / 2.0
    }
}

fn main() {
    let semua: Vec<Box<dyn Bentuk>> = vec![
        Box::new(Persegi { sisi: 4.0 }),
        Box::new(Segitiga {
            alas: 6.0,
            tinggi: 3.0,
        }),
        Box::new(Persegi { sisi: 2.5 }),
    ];

    let mut total = 0.0;
    for bentuk in &semua {
        println!("{}: {:.2}", bentuk.nama(), bentuk.luas());
        total += bentuk.luas();
    }
    println!("Total luas: {total:.2}");
}
```
Output:
```
Persegi: 16.00
Segitiga: 9.00
Persegi: 6.25
Total luas: 31.25
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `dyn Bentuk` | "**Sesuatu** yang mengimplementasikan trait `Bentuk`, tipe aslinya baru diketahui saat program jalan". `dyn` singkatan dari *dynamic* (dinamis) |
| `Box<dyn Bentuk>` | Kotak di heap berisi "sesuatu yang bisa jadi `Bentuk`". Disebut **trait object** |
| `Vec<Box<dyn Bentuk>>` | Daftar berisi kotak-kotak. Semua elemennya bertipe **sama**, yaitu `Box<dyn Bentuk>`, jadi `Vec` senang |
| `bentuk.luas()` | Saat program jalan, Rust melihat isi kotaknya. Kalau `Persegi`, dipanggil `luas` milik `Persegi`. Kalau `Segitiga`, milik `Segitiga` |

Kenapa harus pakai `Box`? Karena `Persegi` dan `Segitiga` **ukurannya berbeda** (1 angka vs 2 angka). `Vec` butuh semua elemennya berukuran sama. Dengan `Box`, setiap elemen hanyalah pointer (ukurannya selalu sama), sedangkan isinya yang berbeda-beda ukuran ditaruh di heap.

```text
  Vec<Box<dyn Bentuk>>              HEAP
  ┌─────────────────┐           ┌───────────────────┐
  │ [0] pointer ────┼──────────▶│ Persegi { 4.0 }   │
  │ [1] pointer ────┼─────┐     └───────────────────┘
  │ [2] pointer ──┐ │     │     ┌───────────────────┐
  └───────────────┼─┘     └────▶│ Segitiga {6.0,3.0}│
                  │             └───────────────────┘
                  │             ┌───────────────────┐
                  └────────────▶│ Persegi { 2.5 }   │
                                └───────────────────┘
```

Kalau kamu mencoba tanpa `Box`:
```rust
trait Bentuk {
    fn luas(&self) -> f64;
}

fn main() {
    let semua: Vec<dyn Bentuk> = Vec::new();
}
```
Error (dipotong, aslinya lebih panjang):
```
error[E0277]: the size for values of type `dyn Bentuk` cannot be known at compilation time
   --> src/main.rs:6:16
    |
  6 |     let semua: Vec<dyn Bentuk> = Vec::new();
    |                ^^^^^^^^^^^^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `dyn Bentuk`
```
Artinya: "ukuran `dyn Bentuk` tidak bisa diketahui saat compile". `Sized` adalah trait bawaan yang artinya "ukurannya pasti". `dyn Bentuk` tidak punya ukuran pasti, jadi ia harus selalu berada **di balik pointer** (`Box<dyn Bentuk>` atau `&dyn Bentuk`).

### Generic vs `dyn`
Di Day 10 kamu belajar generic dengan trait bound, misalnya `fn cetak<T: Bentuk>(b: &T)`. Apa bedanya dengan `dyn`?

```rust
trait Bentuk {
    fn luas(&self) -> f64;
}

struct Persegi {
    sisi: f64,
}

impl Bentuk for Persegi {
    fn luas(&self) -> f64 {
        self.sisi * self.sisi
    }
}

// generic: compiler membuat versi khusus untuk setiap tipe
fn cetak_generic<T: Bentuk>(bentuk: &T) {
    println!("Luas (generic): {}", bentuk.luas());
}

// dyn: satu versi, tipe asli dicek saat program jalan
fn cetak_dyn(bentuk: &dyn Bentuk) {
    println!("Luas (dyn): {}", bentuk.luas());
}

fn main() {
    let p = Persegi { sisi: 3.0 };
    cetak_generic(&p);
    cetak_dyn(&p);
}
```
Output:
```
Luas (generic): 9
Luas (dyn): 9
```

| | Generic (`T: Bentuk`) | Trait object (`dyn Bentuk`) |
|---|---|---|
| Kapan tipe asli diketahui | Saat **compile** | Saat program **jalan** |
| Nama teknisnya | *Static dispatch* | *Dynamic dispatch* |
| Cara kerja | Compiler menyalin function untuk setiap tipe (`cetak_generic` versi `Persegi`, versi `Segitiga`, ...) | Satu function saja. Saat jalan, Rust melihat "tabel method" milik isinya untuk mencari `luas` yang tepat |
| Kecepatan | Sedikit lebih cepat | Sedikit lebih lambat (ada langkah mencari di tabel) |
| Satu `Vec` berisi tipe campur? | ❌ Tidak bisa | ✅ Bisa |
| Kapan dipakai | Default, kalau tipenya seragam | Saat butuh **koleksi berisi tipe berbeda**, atau tipe baru diketahui saat jalan |

> 💡 *Dispatch* artinya "memilih method mana yang dijalankan". Untuk pemula, aturannya sederhana: **pakai generic dulu**. Pakai `Box<dyn Trait>` saat kamu butuh satu wadah berisi tipe-tipe yang berbeda.

### 1.6 Mengingat lagi Box dyn Error
Di Day 13 kamu sudah melihat `Box<dyn Error>`. Sekarang kamu bisa membacanya utuh: "kotak di heap berisi **error apa saja** yang mengimplementasikan trait `Error`".

```rust
use std::error::Error;

fn ambil_umur(teks: &str) -> Result<u8, Box<dyn Error>> {
    let umur: u8 = teks.trim().parse()?;
    if umur < 17 {
        return Err("umur minimal 17 tahun".into());
    }
    Ok(umur)
}

fn main() {
    println!("{:?}", ambil_umur("21"));
    match ambil_umur("abc") {
        Ok(umur) => println!("Umur: {umur}"),
        Err(e) => println!("Error: {e}"),
    }
    match ambil_umur("12") {
        Ok(umur) => println!("Umur: {umur}"),
        Err(e) => println!("Error: {e}"),
    }
}
```
Output:
```
Ok(21)
Error: invalid digit found in string
Error: umur minimal 17 tahun
```
Function ini bisa gagal dengan **dua jenis error berbeda**: `ParseIntError` (dari `parse`) dan teks biasa (dari `.into()`). Keduanya muat di `Box<dyn Error>`, persis seperti `Persegi` dan `Segitiga` muat di `Box<dyn Bentuk>`. Tanda `?` otomatis memasukkan error-nya ke dalam kotak.

### 1.7 Peta smart pointer
Ini semua smart pointer yang akan kamu temui hari ini dan nanti. Tidak perlu dihafal sekarang, tabel ini akan masuk akal setelah bagian 5.

| Smart pointer | Fungsi singkat | Analogi | Dibahas di |
|---|---|---|---|
| `Box<T>` | Menaruh data di heap, satu pemilik | Kotak di gudang dengan nomor rak | Bagian 1 |
| `Rc<T>` | **Banyak pemilik**, hanya bisa dibaca | Satu dokumen dibaca beberapa orang | Bagian 4 |
| `Arc<T>` | Seperti `Rc`, tapi aman dipakai banyak **thread** | Dokumen bersama yang dikunci rapat | Minggu 3 (async) |
| `RefCell<T>` | Mengubah data di balik `&`, aturan pinjam dicek **saat program jalan** | Buku perpustakaan dengan buku catatan peminjaman | Bagian 5 |
| `Cell<T>` | Mengubah nilai kecil (`Copy`) di balik `&` | Papan skor yang angkanya diganti | Bagian 5 |
| `Weak<T>` | Menunjuk data milik `Rc` **tanpa** ikut memiliki | Alamat rumah teman di buku catatan | Bagian 5 |
| `Mutex<T>` | Seperti `RefCell`, tapi untuk banyak thread | Kamar mandi dengan kunci pintu | Minggu 3 |

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `enum Daftar { Isi(i32, Daftar), Kosong }` | `recursive type Daftar has infinite size` | Bungkus bagian rekursifnya: `Box<Daftar>` |
| `vec![Persegi {..}, Segitiga {..}]` | `mismatched types` | Pakai `Vec<Box<dyn Bentuk>>` dan bungkus setiap isi dengan `Box::new(...)` |
| `Vec<dyn Bentuk>` | `the size for values of type dyn Bentuk cannot be known at compilation time` | Taruh di balik pointer: `Vec<Box<dyn Bentuk>>` |
| `let x: Box<dyn Bentuk> = Persegi { sisi: 1.0 };` | `mismatched types` (expected `Box<dyn Bentuk>`) | Bungkus dulu: `Box::new(Persegi { sisi: 1.0 })` |
| Memakai `Box` untuk semua hal | Tidak error, tapi lebih lambat | Pakai `Box` hanya untuk 3 situasi di 1.3. Angka dan struct kecil biarkan di stack |

### ✍️ Latihan mini
1. Buat `let nilai = Box::new(90);` lalu cetak `nilai + 5` (hint: perlu `*`).
2. Tambahkan varian ketiga ke `Bentuk`: `Lingkaran { jari_jari: f64 }` dengan luas `std::f64::consts::PI * r * r`. Masukkan ke `Vec<Box<dyn Bentuk>>` dan cetak total luasnya.
3. Buat tipe rekursif `enum Folder { Isi(String, Box<Folder>), Kosong }` yang mewakili `src` berisi `bin` berisi `Kosong`. Tulis function `kedalaman(f: &Folder) -> u32` yang menghitung berapa folder di dalamnya (jawabannya `2`).
4. Jelaskan dengan bahasamu sendiri: kenapa `Vec<dyn Bentuk>` ditolak tapi `Vec<Box<dyn Bentuk>>` diterima?

---

## 2. Dereference

### 🤔 Apa itu?
**Dereference** artinya "**ikuti alamatnya, lalu ambil isinya**". Di Rust ditulis dengan tanda bintang `*` di depan pointer.

Analogi: kamu memegang kertas bertuliskan "rak no. 7". Kertasnya sendiri bukan barang. Dereference adalah **berjalan ke rak no. 7 lalu mengambil barangnya**.

```text
   r  ──────▶  [ 5 ]
   r   = kertas nomor rak (alamat)
   *r  = barang di rak itu (isinya: 5)
```

### 2.1 Operator bintang pada reference
Kamu sudah sempat melihat `*` di Day 7 saat mengubah nilai lewat `&mut`. Sekarang kita lihat lebih teliti:

```rust
fn main() {
    let x = 5;
    let r = &x;
    let b = Box::new(x);

    assert_eq!(5, x);
    assert_eq!(5, *r);
    assert_eq!(5, *b);
    println!("x = {x}, *r = {}, *b = {}", *r, *b);
}
```
Output:
```
x = 5, *r = 5, *b = 5
```

Bagaimana kalau `*`-nya lupa ditulis?
```rust
fn main() {
    let x = 5;
    let r = &x;
    assert_eq!(5, r);
}
```
Error:
```
error[E0277]: can't compare `{integer}` with `&{integer}`
 --> src/main.rs:4:5
  |
4 |     assert_eq!(5, r);
  |     ^^^^^^^^^^^^^^^^ no implementation for `{integer} == &{integer}`
  |
  = help: the trait `PartialEq<&{integer}>` is not implemented for `{integer}`
```
Artinya: "tidak bisa membandingkan **angka** dengan **alamat angka**". `5` adalah barang, `r` adalah kertas nomor rak. Keduanya berbeda jenis. Dengan `*r`, kita membandingkan barang dengan barang.

> 💡 Kenapa `println!("{r}")` bisa tanpa `*`? Karena `println!` dibuat cukup pintar untuk mengikuti reference sendiri. Tapi `assert_eq!`, operator `+`, dan `==` tidak melakukannya untukmu.

### 2.2 Operator bintang pada Box
Contoh di atas juga menunjukkan bahwa `*b` bekerja pada `Box`, **persis seperti** pada reference. Itu yang membuat `Box` terasa seperti reference biasa:

| | Reference `&x` | `Box::new(x)` |
|---|---|---|
| Ambil isinya | `*r` | `*b` |
| Siapa pemilik data | `x` (r hanya meminjam) | `b` sendiri |
| Data ada di | Di mana pun `x` berada | Heap |

Pertanyaannya: **bagaimana** `*` tahu cara membuka sebuah `Box`? `Box` adalah struct biasa yang ditulis di library standar. Jawabannya adalah trait `Deref`. Untuk melihatnya, kita buat smart pointer sendiri.

### 2.3 Membuat smart pointer sendiri
Kita buat `KotakSaya<T>`: struct berbentuk **tuple struct** (Day 8) yang membungkus satu nilai bertipe apa saja (`T`, generic dari Day 10).

```rust
struct KotakSaya<T>(T);

impl<T> KotakSaya<T> {
    fn new(isi: T) -> KotakSaya<T> {
        KotakSaya(isi)
    }
}

fn main() {
    let kotak = KotakSaya::new(5);
    assert_eq!(5, *kotak);
}
```
Error:
```
error[E0614]: type `KotakSaya<{integer}>` cannot be dereferenced
  --> src/main.rs:11:19
   |
11 |     assert_eq!(5, *kotak);
   |                   ^^^^^^ can't be dereferenced
```
Artinya: "tipe `KotakSaya` **tidak bisa di-dereference**". Rust tidak tahu harus "membuka" kotak ini dengan cara apa. Kita harus mengajarinya.

> 💡 Catatan: `KotakSaya` ini menyimpan isinya di **stack**, bukan di heap seperti `Box` asli. Tujuannya hanya untuk belajar cara kerja `*`.

### 2.4 Trait Deref
Trait `Deref` (dari `std::ops`, modul yang sama dengan trait operator `Add` di Day 10) mengajari Rust cara membuka kotak:

```rust
use std::ops::Deref;

struct KotakSaya<T>(T);

impl<T> KotakSaya<T> {
    fn new(isi: T) -> KotakSaya<T> {
        KotakSaya(isi)
    }
}

impl<T> Deref for KotakSaya<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn main() {
    let kotak = KotakSaya::new(5);
    assert_eq!(5, *kotak);
    println!("Isi kotak: {}", *kotak);
    println!("Sama saja dengan: {}", *(kotak.deref()));
}
```
Output:
```
Isi kotak: 5
Sama saja dengan: 5
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `impl<T> Deref for KotakSaya<T>` | "Ajari `KotakSaya` cara di-dereference" |
| `type Target = T;` | **Associated type**: "kalau kotak ini dibuka, isinya bertipe `T`". Mirip mengisi kolom "isi paket" di label kiriman |
| `fn deref(&self) -> &Self::Target` | Method yang mengembalikan **reference ke isinya**. `Self::Target` di sini sama dengan `T` |
| `&self.0` | Ambil reference ke field pertama tuple struct (`.0`) |

Yang terjadi di balik layar: setiap kali kamu menulis `*kotak`, Rust diam-diam mengubahnya menjadi:
```text
*kotak   ──diubah Rust menjadi──▶   *(kotak.deref())
```
1. `kotak.deref()` menghasilkan `&i32` (sebuah reference biasa)
2. `*` pada reference biasa sudah bisa dilakukan (2.1)

Kenapa `deref` mengembalikan **reference**, bukan isinya langsung? Karena kalau mengembalikan isinya, isi kotak akan **pindah pemilik** (move, Day 6) keluar dari kotak. Kita hanya ingin **melihat** isinya, bukan mengambilnya.

### 2.5 Trait DerefMut
`Deref` hanya untuk **membaca**. Untuk **mengubah** isi lewat `*`, butuh trait pasangannya: `DerefMut`.

Tanpa `DerefMut`:
```rust
use std::ops::Deref;

struct KotakSaya<T>(T);

impl<T> Deref for KotakSaya<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

fn main() {
    let mut skor = KotakSaya(10);
    *skor += 5;
}
```
Error:
```
error[E0594]: cannot assign to data in dereference of `KotakSaya<i32>`
  --> src/main.rs:15:5
   |
15 |     *skor += 5;
   |     ^^^^^^^^^^ cannot assign
   |
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `KotakSaya<i32>`
```
Pesan `help`-nya sudah sangat jelas: "butuh trait `DerefMut` untuk mengubah lewat dereference".

Dengan `DerefMut`:
```rust
use std::ops::{Deref, DerefMut};

struct KotakSaya<T>(T);

impl<T> Deref for KotakSaya<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for KotakSaya<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

fn main() {
    let mut skor = KotakSaya(10);
    *skor += 5;
    println!("Skor: {}", *skor);

    let mut nama = KotakSaya(String::from("Komang"));
    nama.push_str(" Apriana");
    println!("Nama: {}", *nama);
    println!("Panjang: {}", nama.len());
}
```
Output:
```
Skor: 15
Nama: Komang Apriana
Panjang: 14
```

| Trait | Method | Mengembalikan | Dipakai saat |
|---|---|---|---|
| `Deref` | `deref(&self)` | `&Target` | Membaca: `*kotak`, `kotak.len()` |
| `DerefMut` | `deref_mut(&mut self)` | `&mut Target` | Mengubah: `*kotak += 5`, `kotak.push_str(...)` |

`DerefMut` **mewajibkan** `Deref` sudah ada (tidak ada `type Target` lagi di `DerefMut`, karena memakai milik `Deref`).

### 2.6 Deref coercion
Ini fitur yang paling sering kamu nikmati tanpa sadar. **Deref coercion** (coercion = "perubahan paksa otomatis") artinya: saat kamu memberi **reference ke sebuah smart pointer** ke function yang meminta **reference ke isinya**, Rust otomatis memanggil `deref` berkali-kali sampai tipenya cocok.

```rust
use std::ops::Deref;

struct KotakSaya<T>(T);

impl<T> Deref for KotakSaya<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

fn sapa(nama: &str) {
    println!("Halo, {nama}!");
}

fn main() {
    let a: &str = "Budi";
    let b: String = String::from("Komang");
    let c: Box<String> = Box::new(String::from("Wayan"));
    let d: KotakSaya<String> = KotakSaya(String::from("Made"));

    sapa(a); // &str, sudah cocok
    sapa(&b); // &String -> &str
    sapa(&c); // &Box<String> -> &String -> &str
    sapa(&d); // &KotakSaya<String> -> &String -> &str

    // tanpa deref coercion, kita harus menulis seperti ini:
    sapa(&(*d)[..]);
}
```
Output:
```
Halo, Budi!
Halo, Komang!
Halo, Wayan!
Halo, Made!
Halo, Made!
```

### Akhirnya terjawab: kenapa `&String` bisa masuk ke `&str`?
Sejak Day 7 kamu sudah menulis `fn sapa(nama: &str)` lalu memanggilnya dengan `&nama` yang bertipe `&String`, dan itu selalu berhasil. Sekarang kamu tahu alasannya: **`String` mengimplementasikan `Deref` dengan `Target = str`**. Jadi Rust bisa mengubah `&String` menjadi `&str` dengan memanggil `deref` sekali.

Untuk `&c` (`&Box<String>`), Rust melakukannya **dua kali**:
```text
&Box<String>  ──deref──▶  &String  ──deref──▶  &str   ✅ cocok dengan parameter
```

Semua ini terjadi **saat compile**, jadi tidak ada biaya tambahan saat program jalan.

Tanpa deref coercion, kita harus menulis `&(*d)[..]`:
- `*d` membuka `KotakSaya` menjadi `String`
- `[..]` mengambil slice seluruh isi (Day 7) menjadi `str`
- `&` menjadikannya reference

Sulit dibaca, kan? Itulah kenapa fitur ini ada.

### Method juga ikut terbuka otomatis
Saat memanggil method dengan titik, Rust juga mengikuti `deref` sampai menemukan method-nya:
```rust
fn main() {
    let kotak = Box::new(String::from("rust itu seru"));

    // method milik String bisa dipanggil langsung dari Box<String>
    println!("{}", kotak.len());
    println!("{}", kotak.to_uppercase());

    let daftar = Box::new(vec![3, 1, 2]);
    println!("{}", daftar.contains(&2));
}
```
Output:
```
13
RUST ITU SERU
true
```
`Box<String>` tidak punya method `len`, tapi `String` punya. Rust otomatis mencoba `(*kotak).len()`.

### Aturan deref coercion, versi sederhana
| Kamu punya | Function meminta | Boleh? | Alasan |
|---|---|---|---|
| `&T` | `&U` (kalau `T` deref ke `U`) | ✅ | Pinjam baca jadi pinjam baca |
| `&mut T` | `&mut U` (kalau `T` deref-mut ke `U`) | ✅ | Pinjam ubah jadi pinjam ubah |
| `&mut T` | `&U` | ✅ | Pinjam ubah boleh "diturunkan" jadi pinjam baca |
| `&T` | `&mut U` | ❌ | Pinjam baca **tidak boleh** dinaikkan jadi pinjam ubah. Ini sesuai aturan borrowing Day 7 |

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `assert_eq!(5, r);` dengan `r = &x` | `can't compare {integer} with &{integer}` | Tulis `*r` |
| `*kotak` pada struct buatan sendiri | `type KotakSaya<...> cannot be dereferenced` | Implementasikan `Deref` |
| `*kotak += 1` dengan `Deref` saja | `cannot assign to data in dereference of ...` | Implementasikan juga `DerefMut`, dan variabelnya harus `let mut` |
| `fn deref(&self) -> T { self.0 }` | `method deref has an incompatible type for trait` dan `cannot move out of self which is behind a shared reference` | `deref` selalu mengembalikan **reference**: `&self.0` |
| Lupa `use std::ops::Deref;` | `cannot find trait Deref in this scope` | Tambahkan `use` di atas file |

### ✍️ Latihan mini
1. Buat `let skor = Box::new(80);` lalu buat `let lulus = *skor >= 75;`. Cetak hasilnya.
2. Buat struct `Nama(String)` dengan `Deref<Target = String>`. Panggil `nama.len()` dan `nama.to_uppercase()` langsung dari `Nama`.
3. Buat function `fn hitung_huruf(teks: &str) -> usize`. Panggil dengan `&String`, `&Box<String>`, dan `&KotakSaya<String>`. Kenapa ketiganya berhasil?
4. Coba ubah `deref` di `KotakSaya` supaya mengembalikan `T` (bukan `&T`). Baca pesan errornya, lalu kembalikan seperti semula.

---

## 3. Cleanup

### 🤔 Apa itu?
**Cleanup** (pembersihan) adalah kode yang dijalankan **saat sebuah nilai dibuang**. Di Rust, kamu menulisnya lewat trait **`Drop`**.

Analogi: sebuah hotel punya **petugas kebersihan otomatis**. Setiap kali tamu check-out dari kamar, petugas langsung datang membersihkan kamar itu. Tamu tidak perlu menelepon, tidak mungkin lupa, dan kamar tidak pernah dibersihkan dua kali.

Di Day 4 dan Day 6 kamu sudah tahu bahwa Rust membersihkan memori saat pemiliknya keluar dari scope. Dengan `Drop`, kamu bisa **menambahkan tugas sendiri** ke petugas kebersihan itu: menutup file, memutus koneksi database, menyimpan data, atau sekadar mencetak pesan.

### 3.1 Trait Drop
```rust
struct Kamar {
    nama: String,
}

impl Drop for Kamar {
    fn drop(&mut self) {
        println!("🧹 Membersihkan kamar {}", self.nama);
    }
}

fn main() {
    println!("Mulai main");
    {
        let _kamar = Kamar {
            nama: String::from("Melati"),
        };
        println!("Tamu menginap di kamar Melati");
    }
    println!("Selesai main");
}
```
Output:
```
Mulai main
Tamu menginap di kamar Melati
🧹 Membersihkan kamar Melati
Selesai main
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `impl Drop for Kamar` | "Saat sebuah `Kamar` dibuang, jalankan kode ini" |
| `fn drop(&mut self)` | Satu-satunya method di trait `Drop`. Menerima `&mut self`, jadi masih bisa membaca dan mengubah field |
| `_kamar` | Awalan `_` memberi tahu compiler "aku tahu variabel ini tidak dipakai", supaya tidak ada warning |
| `}` setelah `println!("Tamu ...")` | `_kamar` keluar dari scope di sini, jadi `drop` dipanggil otomatis |

Kamu **tidak pernah** memanggil `drop` sendiri. Rust yang memanggilnya, di titik yang sama dengan tempat ia membebaskan memori. Setelah `drop` milikmu selesai, Rust tetap membersihkan field-field-nya seperti biasa (misalnya memori `String` milik `nama`).

### Jebakan: `_` sendirian langsung membuang
```rust
struct Kamar {
    nama: String,
}

impl Drop for Kamar {
    fn drop(&mut self) {
        println!("🧹 Membersihkan kamar {}", self.nama);
    }
}

fn main() {
    let _ = Kamar {
        nama: String::from("X"),
    };
    let _y = Kamar {
        nama: String::from("Y"),
    };
    println!("Akhir main");
}
```
Output:
```
🧹 Membersihkan kamar X
Akhir main
🧹 Membersihkan kamar Y
```
`let _ = ...` artinya "aku tidak mau menyimpan nilai ini sama sekali", jadi nilainya **langsung dibuang** di baris itu juga. Sedangkan `_y` adalah variabel sungguhan yang hidup sampai akhir scope. Bedanya kecil di tulisan, tapi besar di perilaku.

### 3.2 Urutan pembersihan
Variabel dibersihkan dengan urutan **terbalik** dari urutan pembuatannya. Ingat tumpukan piring di Day 4: piring terakhir ditaruh, diambil pertama.

```rust
struct Kamar {
    nama: String,
}

impl Drop for Kamar {
    fn drop(&mut self) {
        println!("🧹 Membersihkan kamar {}", self.nama);
    }
}

fn main() {
    let _a = Kamar {
        nama: String::from("A"),
    };
    let _b = Kamar {
        nama: String::from("B"),
    };
    let _c = Kamar {
        nama: String::from("C"),
    };
    println!("Semua kamar sudah dibuat");
}
```
Output:
```
Semua kamar sudah dibuat
🧹 Membersihkan kamar C
🧹 Membersihkan kamar B
🧹 Membersihkan kamar A
```

Kenapa terbalik? Karena nilai yang dibuat belakangan **boleh jadi bergantung** pada nilai yang dibuat lebih dulu (misalnya `_c` meminjam sesuatu dari `_a`). Dengan membersihkan dari belakang, yang dipinjam selalu masih ada saat peminjamnya dibersihkan.

### Bagaimana dengan field di dalam struct?
```rust
struct Benda {
    nama: &'static str,
}

impl Drop for Benda {
    fn drop(&mut self) {
        println!("  buang {}", self.nama);
    }
}

struct Kamar {
    lampu: Benda,
    kasur: Benda,
}

impl Drop for Kamar {
    fn drop(&mut self) {
        println!(
            "Kamar (isi: {} dan {}) dibersihkan, lalu isinya:",
            self.lampu.nama, self.kasur.nama
        );
    }
}

fn main() {
    let _kamar = Kamar {
        lampu: Benda { nama: "lampu" },
        kasur: Benda { nama: "kasur" },
    };
    let _alat = [Benda { nama: "sapu" }, Benda { nama: "ember" }];
    println!("Akhir main");
}
```
Output:
```
Akhir main
  buang sapu
  buang ember
Kamar (isi: lampu dan kasur) dibersihkan, lalu isinya:
  buang lampu
  buang kasur
```

| Yang dibersihkan | Urutannya |
|---|---|
| Variabel di satu scope | **Terbalik** dari urutan dibuat (`_alat` dulu, baru `_kamar`) |
| Struct dan field-nya | `drop` milik struct **dulu**, baru field-field-nya |
| Field-field di dalam struct | **Sesuai** urutan ditulis di definisi struct (`lampu`, lalu `kasur`) |
| Isi array, `Vec`, dan koleksi lain | **Sesuai** urutan indeks (`[0]`, lalu `[1]`, ...) |

`&'static str` di `Benda` adalah teks literal yang hidup sepanjang program (lifetime `'static`, Day 13). Dipakai di sini supaya contohnya pendek.

> 💡 Kamu tidak perlu menghafal tabel ini. Yang penting: **pembersihan selalu terjadi, tepat sekali, di titik yang bisa ditebak**.

### Box juga ikut membersihkan isinya
```rust
struct Kamar {
    nama: String,
}

impl Drop for Kamar {
    fn drop(&mut self) {
        println!("🧹 Membersihkan kamar {}", self.nama);
    }
}

fn buat_kamar(nama: &str) -> Box<Kamar> {
    Box::new(Kamar {
        nama: nama.to_string(),
    })
}

fn main() {
    let a = buat_kamar("Anggrek");
    let b = a; // pindah pemilik, TIDAK dibersihkan
    println!("Kamar {} sekarang milik b", b.nama);
    let c = buat_kamar("Kenanga");
    println!("Kamar {} dibuat", c.nama);
}
```
Output:
```
Kamar Anggrek sekarang milik b
Kamar Kenanga dibuat
🧹 Membersihkan kamar Kenanga
🧹 Membersihkan kamar Anggrek
```
Perhatikan: saat `let b = a;`, tidak ada pesan pembersihan. Kepemilikan hanya **pindah** (move, Day 6), kamarnya tetap sama. Kamar Anggrek baru dibersihkan saat pemilik terakhirnya (`b`) keluar dari scope. Inilah `Drop` milik `Box`: membuang isi kotaknya, lalu mengembalikan raknya ke gudang.

### 3.3 Tidak boleh memanggil drop sebagai method
Bagaimana kalau kita ingin membersihkan kamar **sekarang juga**? Coba panggil method `drop` langsung:
```rust
struct Kamar {
    nama: String,
}

impl Drop for Kamar {
    fn drop(&mut self) {
        println!("🧹 Membersihkan kamar {}", self.nama);
    }
}

fn main() {
    let kamar = Kamar {
        nama: String::from("Melati"),
    };
    kamar.drop();
}
```
Error:
```
error[E0040]: explicit use of destructor method
  --> src/main.rs:15:11
   |
15 |     kamar.drop();
   |           ^^^^ explicit destructor calls not allowed
   |
help: consider using `drop` function
   |
15 -     kamar.drop();
15 +     drop(kamar);
   |
```
Artinya: "memanggil **destructor** secara langsung tidak diizinkan". **Destructor** adalah istilah umum untuk "kode pembersih" (lawan dari *constructor* seperti `new`).

Kenapa dilarang? Kalau kamu boleh memanggil `kamar.drop()`, Rust **tetap** akan memanggil `drop` lagi di akhir scope. Kamar dibersihkan **dua kali**, ini adalah bug **double free** yang kamu pelajari di Day 4. Rust mencegahnya sejak compile.

### 3.4 Membersihkan lebih awal
Pesan `help` di atas sudah memberi jalan keluarnya: function `drop(...)` (lengkapnya `std::mem::drop`, sudah otomatis tersedia tanpa `use`). Kamu sudah melihatnya sekilas di Day 6.

```rust
struct Kamar {
    nama: String,
}

impl Drop for Kamar {
    fn drop(&mut self) {
        println!("🧹 Membersihkan kamar {}", self.nama);
    }
}

fn main() {
    let kamar = Kamar {
        nama: String::from("Melati"),
    };
    println!("Tamu check-out lebih awal");
    drop(kamar);
    println!("Akhir main");
}
```
Output:
```
Tamu check-out lebih awal
🧹 Membersihkan kamar Melati
Akhir main
```

Kenapa `drop(kamar)` aman, padahal `kamar.drop()` dilarang? Karena `drop(kamar)` **mengambil kepemilikan** `kamar` (move). Setelah baris itu, `kamar` sudah tidak ada, jadi Rust tidak akan membersihkannya lagi di akhir scope. Isi function `drop` sebenarnya **kosong**:

```text
pub fn drop<T>(_x: T) {}
```
Ia hanya menerima nilai, lalu selesai. Karena `_x` keluar dari scope di akhir function itu, pembersihan terjadi di sana. Cerdik, kan?

| | `kamar.drop()` | `drop(kamar)` |
|---|---|---|
| Boleh? | ❌ Error E0040 | ✅ |
| Kepemilikan | Tidak berpindah, jadi akan dibersihkan lagi | Pindah ke function `drop`, jadi hanya dibersihkan sekali |
| Setelahnya `kamar` bisa dipakai? | (tidak bisa di-compile) | ❌ `borrow of moved value` |

Kapan perlu membersihkan lebih awal? Contohnya melepas **kunci** (lock) secepatnya supaya bagian program lain bisa memakainya, atau menutup file sebelum program lanjut mengerjakan hal yang lama. Di bagian 5, kamu akan memakai `drop` untuk mengembalikan pinjaman `RefCell`.

### 3.5 RAII: buka di awal, tutup otomatis
**RAII** singkatan dari *Resource Acquisition Is Initialization*. Namanya memang membingungkan, tapi idenya sederhana:

> Saat membuat nilai, **ambil sumber daya**. Saat nilai dibuang (lewat `Drop`), **kembalikan sumber daya**.

**Sumber daya** (*resource*) adalah apa saja yang harus "dikembalikan" setelah dipakai: memori, file yang dibuka, koneksi ke database, kunci. Dengan RAII, mustahil lupa mengembalikannya, karena `Drop` selalu dipanggil.

Contoh: kunci ruang rapat yang otomatis terkunci lagi, bahkan saat rapat bubar karena masalah.
```rust
struct KunciRuangan {
    ruangan: String,
}

impl KunciRuangan {
    fn buka(ruangan: &str) -> KunciRuangan {
        println!("🔓 Ruangan {ruangan} dibuka");
        KunciRuangan {
            ruangan: ruangan.to_string(),
        }
    }
}

impl Drop for KunciRuangan {
    fn drop(&mut self) {
        println!("🔒 Ruangan {} dikunci lagi", self.ruangan);
    }
}

fn rapat(ada_masalah: bool) -> Result<(), String> {
    let _kunci = KunciRuangan::buka("Rapat");
    println!("Rapat dimulai");
    if ada_masalah {
        return Err(String::from("proyektor rusak"));
    }
    println!("Rapat selesai dengan lancar");
    Ok(())
}

fn main() {
    println!("{:?}", rapat(false));
    println!("---");
    println!("{:?}", rapat(true));
}
```
Output:
```
🔓 Ruangan Rapat dibuka
Rapat dimulai
Rapat selesai dengan lancar
🔒 Ruangan Rapat dikunci lagi
Ok(())
---
🔓 Ruangan Rapat dibuka
Rapat dimulai
🔒 Ruangan Rapat dikunci lagi
Err("proyektor rusak")
```
Lihat kasus kedua: function keluar lebih awal lewat `return Err(...)`, tapi ruangan **tetap** dikunci lagi. Kamu tidak perlu menulis "kunci lagi" di setiap jalan keluar. Ini sangat berguna bersama operator `?` (Day 13), yang bisa keluar dari function di banyak titik.

Di library standar, RAII ada di mana-mana:

| Tipe | Diambil saat dibuat | Dikembalikan otomatis saat di-drop |
|---|---|---|
| `String`, `Vec`, `Box` | Memori di heap | Memori dikembalikan |
| `std::fs::File` | File dibuka | File ditutup |
| `MutexGuard` (Minggu 3) | Kunci data bersama | Kunci dilepas |
| Koneksi database (Minggu 4) | Koneksi dipinjam dari "kolam koneksi" | Koneksi dikembalikan ke kolam |

### 3.6 Kenapa Rust tidak butuh garbage collector
Di Day 4 kamu membandingkan tiga cara mengatur memori. Sekarang kamu bisa melihat gambaran utuhnya:

| | Manual (C) | Garbage Collector (Java, Go, Python) | Rust |
|---|---|---|---|
| Siapa yang membersihkan | Programmer menulis `free` | Program GC berkeliling saat program jalan | Compiler menyisipkan panggilan `drop` di akhir scope |
| Kapan dibersihkan | Kapan pun programmer ingat | Tidak pasti, terserah GC | **Pasti dan bisa ditebak**: di `}` milik pemilik terakhir |
| Membersihkan selain memori (file, kunci) | Manual juga | Sering tetap manual (misalnya `close()` atau `finally`) | Otomatis lewat `Drop` (RAII) |
| Biaya saat jalan | Tidak ada | Ada (CPU, memori, jeda) | Tidak ada |

Kuncinya adalah **ownership**: karena setiap nilai punya tepat satu pemilik, compiler selalu tahu **di `}` mana** nilai itu harus dibuang. Tidak perlu petugas yang berkeliling memeriksa.

"Tapi bagaimana kalau sebuah nilai butuh **lebih dari satu** pemilik?" Itulah bagian berikutnya.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / akibat | Perbaikan |
|---|---|---|
| `kamar.drop();` | `explicit use of destructor method` | Pakai `drop(kamar);` |
| Memakai `kamar` setelah `drop(kamar)` | `borrow of moved value: kamar` | Pindahkan `drop` ke setelah pemakaian terakhir |
| `let _ = KunciRuangan::buka("A");` | Tidak error, tapi kunci **langsung** dilepas di baris itu | Pakai nama variabel: `let _kunci = ...` |
| Mengharapkan urutan drop sama dengan urutan dibuat | Bug logika | Ingat: variabel dibuang **terbalik** |
| Menaruh kode yang bisa gagal atau lama di `drop` | Sulit dilacak, `drop` tidak bisa mengembalikan `Result` | Jaga isi `drop` tetap sederhana |

### ✍️ Latihan mini
1. Buat struct `Lampu { ruangan: String }` dengan `Drop` yang mencetak "Lampu {ruangan} dimatikan". Buat tiga lampu di `main`, lalu tebak urutan outputnya sebelum menjalankan.
2. Dari soal 1, matikan lampu kedua lebih awal dengan `drop`. Bagaimana urutannya sekarang?
3. Buat struct `Timer { nama: String }` yang mencetak "Timer {nama} mulai" saat dibuat (lewat function `mulai`) dan "Timer {nama} selesai" saat di-drop. Pakai di dalam sebuah blok `{ }` untuk "mengukur" bagian program.
4. Simpan `Box<Lampu>` di dalam `Vec`, lalu panggil `.clear()` pada `Vec`-nya. Apa yang tercetak?

---

## 4. Multiple Ownership

### 🤔 Apa itu?
**Multiple ownership** (kepemilikan ganda) artinya **satu data dimiliki beberapa pemilik sekaligus**. Data baru dibersihkan saat **pemilik terakhir** pergi.

Analogi: sebuah **dokumen rapat** dibaca beberapa orang. Budi membaca, Komang ikut membaca. Kalau Budi selesai lebih dulu, dokumen jangan dibuang, karena Komang masih membaca. Dokumen baru disimpan ke laci saat **orang terakhir** selesai.

Analogi lain yang sering dipakai: **lampu ruang keluarga**. Siapa pun yang masuk menyalakan lampu. Yang keluar tidak boleh mematikan lampu kalau masih ada orang lain di dalam. **Orang terakhir yang keluar** yang mematikannya.

### 4.1 Saat satu pemilik tidak cukup
Aturan ownership Day 6 berbunyi: **setiap nilai punya tepat satu pemilik**. Biasanya ini sudah cukup. Tapi ada struktur data yang secara alami punya **beberapa pemilik**.

Contoh: dua daftar gerbong (`b` dan `c`) yang **sama-sama** menyambung ke daftar `a`:

```text
   b: [3] ──┐
            ├──▶ a: [5] ──▶ [10] ──▶ Kosong
   c: [4] ──┘
```
`a` harus hidup selama `b` **atau** `c` masih ada. Siapa pemilik `a`? Keduanya!

Coba dengan `Box` dari bagian 1.4:
```rust
enum Daftar {
    Isi(i32, Box<Daftar>),
    Kosong,
}

use Daftar::{Isi, Kosong};

fn main() {
    let a = Isi(5, Box::new(Isi(10, Box::new(Kosong))));
    let b = Isi(3, Box::new(a));
    let c = Isi(4, Box::new(a));
}
```
Error (bagian warning dipotong):
```
error[E0382]: use of moved value: `a`
  --> src/main.rs:11:29
   |
 9 |     let a = Isi(5, Box::new(Isi(10, Box::new(Kosong))));
   |         - move occurs because `a` has type `Daftar`, which does not implement the `Copy` trait
10 |     let b = Isi(3, Box::new(a));
   |                             - value moved here
11 |     let c = Isi(4, Box::new(a));
   |                             ^ value used here after move
```
Error yang sangat kamu kenal dari Day 6: `a` sudah **pindah** ke `b`, jadi tidak bisa dipindah lagi ke `c`. `Box` hanya punya **satu** pemilik.

Pilihan yang sudah kamu tahu:
| Cara | Masalahnya |
|---|---|
| `clone()` daftar `a` | Data disalin dua kali. Kalau `a` besar, boros memori. Dan `b` dan `c` tidak benar-benar berbagi data yang **sama** |
| Pakai reference `&Daftar` | Harus mengurus lifetime (Day 13). Sulit kalau kita tidak tahu siapa yang hidup paling lama |

Rust punya jawaban ketiga: `Rc<T>`.

### 4.2 Rc: pemilik bersama
`Rc<T>` singkatan dari **Reference Counted** (dihitung jumlah pemiliknya). `Rc` menaruh data di heap bersama sebuah **penghitung**. Setiap ada pemilik baru, penghitung naik. Setiap pemilik pergi, penghitung turun. Saat penghitung jadi **0**, datanya dibersihkan.

```rust
use std::rc::Rc;

#[derive(Debug)]
enum Daftar {
    Isi(i32, Rc<Daftar>),
    Kosong,
}

use Daftar::{Isi, Kosong};

fn jumlahkan(daftar: &Daftar) -> i32 {
    match daftar {
        Isi(nilai, sisa) => nilai + jumlahkan(sisa),
        Kosong => 0,
    }
}

fn main() {
    let a = Rc::new(Isi(5, Rc::new(Isi(10, Rc::new(Kosong)))));
    let b = Isi(3, Rc::clone(&a));
    let c = Isi(4, Rc::clone(&a));

    println!("b = {b:?}, jumlah {}", jumlahkan(&b));
    println!("c = {c:?}, jumlah {}", jumlahkan(&c));
    println!("Pemilik a sekarang: {}", Rc::strong_count(&a));
}
```
Output:
```
b = Isi(3, Isi(5, Isi(10, Kosong))), jumlah 18
c = Isi(4, Isi(5, Isi(10, Kosong))), jumlah 19
Pemilik a sekarang: 3
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `use std::rc::Rc;` | `Rc` tidak otomatis tersedia, harus di-`use` dulu |
| `Rc::new(...)` | Taruh data di heap dengan penghitung = 1 |
| `Rc::clone(&a)` | Buat **pemilik baru** untuk data yang **sama**. Penghitung naik 1. **Isinya tidak disalin** |
| `Rc::strong_count(&a)` | Lihat nilai penghitung. Di sini 3: `a`, `b`, dan `c` |

```text
  STACK                     HEAP
  a ─────────────┐      ┌──────────────────────────────┐
  b: Isi(3, ─────┼─────▶│ penghitung: 3                │
  c: Isi(4, ─────┘      │ data: Isi(5, ──▶ Isi(10, ..))│
                        └──────────────────────────────┘
```

### `Rc::clone` itu murah
Kata `clone` mungkin membuatmu khawatir, karena di Day 6 `clone()` artinya **menyalin seluruh isi**. `Rc::clone` berbeda: ia hanya **menambah angka penghitung** dan membuat pointer baru ke data yang sama.

```rust
use std::rc::Rc;

fn main() {
    let asli = Rc::new(String::from("data besar"));
    let lewat_rc = Rc::clone(&asli);
    let salinan_penuh = Rc::new((*asli).clone());

    println!(
        "lewat_rc sama dengan asli?      {}",
        Rc::ptr_eq(&asli, &lewat_rc)
    );
    println!(
        "salinan_penuh sama dengan asli? {}",
        Rc::ptr_eq(&asli, &salinan_penuh)
    );
    println!("Pemilik asli: {}", Rc::strong_count(&asli));
}
```
Output:
```
lewat_rc sama dengan asli?      true
salinan_penuh sama dengan asli? false
Pemilik asli: 2
```
`Rc::ptr_eq` mengecek apakah dua `Rc` menunjuk ke **alamat yang sama**. `lewat_rc` menunjuk ke data yang sama persis. `salinan_penuh` adalah salinan baru di tempat lain (dan tidak menambah penghitung `asli`).

| | `Rc::clone(&a)` | `(*a).clone()` |
|---|---|---|
| Yang terjadi | Penghitung +1, pointer baru ke data yang **sama** | Seluruh isi disalin ke tempat **baru** |
| Biaya | Sangat murah, berapa pun ukuran datanya | Sebanding dengan ukuran data |

> 💡 Sebenarnya `a.clone()` pada sebuah `Rc` juga hanya menambah penghitung. Tapi komunitas Rust sepakat menulis `Rc::clone(&a)` supaya **jelas terlihat** bahwa ini clone murah, bukan clone mahal. Saat membaca kode orang lain, kamu bisa langsung membedakannya.

### 4.3 Menghitung pemilik dengan strong_count
Kita lihat penghitungnya naik turun mengikuti scope:

```rust
use std::rc::Rc;

fn main() {
    let dokumen = Rc::new(String::from("Laporan Keuangan 2026"));
    println!("1. Dokumen dibuat      : {}", Rc::strong_count(&dokumen));

    let budi = Rc::clone(&dokumen);
    println!("2. Budi ikut membaca   : {}", Rc::strong_count(&dokumen));

    {
        let komang = Rc::clone(&dokumen);
        println!("3. Komang ikut membaca : {}", Rc::strong_count(&dokumen));
        println!("   Komang membaca: {komang}");
    } // komang keluar dari scope

    println!("4. Komang selesai      : {}", Rc::strong_count(&dokumen));
    println!("   Budi membaca: {budi}");

    drop(budi);
    println!("5. Budi selesai        : {}", Rc::strong_count(&dokumen));
}
```
Output:
```
1. Dokumen dibuat      : 1
2. Budi ikut membaca   : 2
3. Komang ikut membaca : 3
   Komang membaca: Laporan Keuangan 2026
4. Komang selesai      : 2
   Budi membaca: Laporan Keuangan 2026
5. Budi selesai        : 1
```
Penghitung turun otomatis karena `Rc` punya `Drop` (bagian 3): setiap kali sebuah `Rc` dibuang, `drop`-nya mengurangi penghitung, dan kalau penghitung jadi 0, ia membersihkan datanya. Perhatikan juga `println!("{komang}")` langsung mencetak isinya, berkat `Deref` (bagian 2).

Kita buktikan dengan `Drop` buatan sendiri:
```rust
use std::rc::Rc;

struct Dokumen {
    judul: String,
}

impl Drop for Dokumen {
    fn drop(&mut self) {
        println!("🗑️ Dokumen '{}' dihapus dari memori", self.judul);
    }
}

fn main() {
    let asli = Rc::new(Dokumen {
        judul: String::from("Proposal"),
    });
    let salinan_budi = Rc::clone(&asli);

    println!("Pembaca: {}", Rc::strong_count(&asli));
    drop(asli);
    println!("Pemilik pertama pergi, dokumen masih ada");
    println!("Budi masih bisa membaca: {}", salinan_budi.judul);
    drop(salinan_budi);
    println!("Akhir main");
}
```
Output:
```
Pembaca: 2
Pemilik pertama pergi, dokumen masih ada
Budi masih bisa membaca: Proposal
🗑️ Dokumen 'Proposal' dihapus dari memori
Akhir main
```
Pemilik **pertama** pergi, dokumen tetap ada. Dokumen baru dihapus saat pemilik **terakhir** pergi. Persis seperti lampu ruang keluarga.

### 4.4 Rc hanya bisa dibaca
Ada satu batasan penting: data di dalam `Rc` **tidak bisa diubah**.

```rust
use std::rc::Rc;

fn main() {
    let belanja = Rc::new(vec![String::from("beras")]);
    let budi = Rc::clone(&belanja);
    budi.push(String::from("telur"));
}
```
Error:
```
error[E0596]: cannot borrow data in an `Rc` as mutable
 --> src/main.rs:6:5
  |
6 |     budi.push(String::from("telur"));
  |     ^^^^ cannot borrow as mutable
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<Vec<String>>`
```
Artinya: "tidak bisa meminjam data di dalam `Rc` untuk diubah". Pesan `help` menyebut `DerefMut` yang kamu pelajari di bagian 2.5: `Rc` sengaja **tidak** mengimplementasikannya.

Kenapa? Ingat aturan borrowing Day 7: **boleh banyak pembaca, atau satu penulis, tapi tidak keduanya**. `Rc` artinya ada banyak pemilik yang bisa membaca kapan saja. Kalau salah satunya boleh menulis, aturan itu langsung dilanggar. Jadi `Rc` hanya memberi akses **baca**.

Bagaimana kalau kita benar-benar perlu daftar belanja bersama yang bisa ditambah oleh Budi dan Komang? Jawabannya di bagian 5.6: `Rc<RefCell<T>>`.

### 4.5 Rc tidak aman untuk thread
**Thread** adalah "jalur kerja" di dalam program. Program bisa menjalankan beberapa thread **bersamaan** (misalnya satu thread melayani user A, thread lain melayani user B). Kamu akan mempelajarinya di Minggu 3, saat masuk ke `async`.

Penghitung di dalam `Rc` diubah dengan cara biasa, tanpa pengaman. Kalau dua thread menambah penghitung **di saat yang persis sama**, hitungannya bisa kacau, lalu data dibersihkan padahal masih dipakai. Karena itu Rust **menolak** mengirim `Rc` ke thread lain:

```rust
use std::rc::Rc;
use std::thread;

fn main() {
    let dokumen = Rc::new(String::from("rahasia"));
    let salinan = Rc::clone(&dokumen);
    thread::spawn(move || {
        println!("{salinan}");
    });
}
```
Error (dipotong):
```
error[E0277]: `Rc<String>` cannot be sent between threads safely
...
    = help: within `{closure@src/main.rs:7:19: 7:26}`, the trait `Send` is not implemented for `Rc<String>`
```
Tidak perlu memahami `thread::spawn` sekarang. Cukup ingat: `Rc` hanya untuk **satu thread**. Untuk banyak thread, ada kembarannya: **`Arc<T>`** (*Atomic Reference Counted*), yang penghitungnya diubah dengan cara aman (*atomic*). Cara pakainya hampir sama (`Arc::new`, `Arc::clone`), sedikit lebih lambat. Kamu akan sering memakainya di Minggu 3 dan 4, misalnya untuk berbagi koneksi database di web server.

### 4.6 Box vs Rc
| | `Box<T>` | `Rc<T>` |
|---|---|---|
| Jumlah pemilik | **Satu** | **Banyak** |
| Kapan data dibersihkan | Saat pemiliknya pergi | Saat pemilik **terakhir** pergi (penghitung = 0) |
| Bisa mengubah isi? | ✅ Kalau variabelnya `mut` | ❌ Hanya baca |
| "Menyalin" | `clone()` menyalin seluruh isi | `Rc::clone` hanya menambah penghitung |
| Biaya tambahan | Tidak ada | Sedikit: penghitung harus dijaga |
| Aman untuk thread | ✅ | ❌ (pakai `Arc`) |
| Perlu `use` | Tidak | `use std::rc::Rc;` |
| Contoh pemakaian | Tipe rekursif, trait object | Data bersama: graf, cache, konfigurasi yang dibaca banyak bagian |

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / akibat | Perbaikan |
|---|---|---|
| Memberi `Box` yang sama ke dua pemilik | `use of moved value` | Ganti `Box` dengan `Rc`, lalu pakai `Rc::clone(&a)` |
| `Rc::clone(a)` (tanpa `&`) | `mismatched types` (expected `&Rc<_, _>`) | `Rc::clone` meminta reference: `Rc::clone(&a)` |
| Lupa `use std::rc::Rc;` | `cannot find type Rc in this scope` | Tambahkan `use` |
| `budi.push(...)` pada `Rc<Vec<_>>` | `cannot borrow data in an Rc as mutable` | Pakai `Rc<RefCell<Vec<_>>>` (bagian 5.6) |
| Mengirim `Rc` ke thread lain | `Rc<...> cannot be sent between threads safely` | Pakai `Arc` (Minggu 3) |
| Memakai `Rc` padahal pemiliknya cuma satu | Tidak error, tapi tidak perlu | Pakai nilai biasa atau `Box` |

### ✍️ Latihan mini
1. Buat `Rc<String>` berisi nama kelas. Buat tiga "murid" dengan `Rc::clone`, cetak `strong_count` setelah setiap murid dibuat.
2. Taruh salah satu murid di dalam blok `{ }`. Cetak `strong_count` sebelum dan sesudah blok itu.
3. Buat `struct Murid { nama: String, kelas: Rc<String> }`. Buat `Vec<Murid>` berisi 3 murid yang berbagi kelas yang sama. Berapa `strong_count` kelasnya? Apa yang terjadi pada angka itu setelah `Vec`-nya di-`drop`?
4. Gambar diagram stack/heap (pakai kotak dan panah seperti di atas) untuk soal 3.

---

## 5. Interior Mutability

### 🤔 Apa itu?
**Interior mutability** (kemampuan berubah dari dalam) adalah pola yang memungkinkan kamu **mengubah data walaupun yang kamu pegang hanya reference biasa** (`&`, bukan `&mut`).

Kedengarannya seperti melanggar aturan borrowing Day 7, kan? Tidak juga. Aturannya **tetap sama** (banyak pembaca **atau** satu penulis). Bedanya hanya **kapan aturan itu diperiksa**:

| | Borrowing biasa (`&` dan `&mut`) | Interior mutability (`RefCell`) |
|---|---|---|
| Aturan | Banyak pembaca atau satu penulis | **Sama** |
| Kapan dicek | Saat **compile** | Saat program **jalan** |
| Kalau dilanggar | Program tidak bisa di-compile | Program **panic** (berhenti dengan error) |

Analogi: **perpustakaan**.
- Borrowing biasa seperti **jadwal peminjaman yang disusun sebelum perpustakaan buka**. Petugas mengecek semua jadwal di awal, dan menolak jadwal yang bentrok. Aman, tapi kaku.
- `RefCell` seperti **petugas yang mencatat di buku catatan setiap kali ada yang datang**. "Buku ini sedang dibaca 2 orang, jadi belum boleh dibawa pulang untuk dicoret-coret." Lebih fleksibel, tapi kalau ada yang melanggar, ketahuannya saat itu juga, di tengah jalan.

### 5.1 Masalahnya: ingin mengubah data di balik reference biasa
Misalnya kita membuat pencatat log. Kita ingin method `catat` cukup memakai `&self`, supaya pencatat bisa dibagikan ke banyak bagian program yang hanya memegang reference biasa.

```rust
struct Pencatat {
    pesan: Vec<String>,
}

impl Pencatat {
    fn catat(&self, teks: &str) {
        self.pesan.push(teks.to_string());
    }
}

fn main() {
    let p = Pencatat { pesan: Vec::new() };
    p.catat("halo");
}
```
Error:
```
error[E0596]: cannot borrow `self.pesan` as mutable, as it is behind a `&` reference
 --> src/main.rs:7:9
  |
7 |         self.pesan.push(teks.to_string());
  |         ^^^^^^^^^^ `self` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
6 |     fn catat(&mut self, teks: &str) {
  |               +++
```
Compiler menyarankan `&mut self`. Biasanya saran itu benar, dan kamu **sebaiknya mengikutinya**. Tapi ada situasi di mana `&mut self` tidak mungkin:
- Datanya dipegang oleh **banyak pemilik** lewat `Rc` (yang hanya memberi akses baca, bagian 4.4)
- Trait-nya sudah ditentukan memakai `&self` dan tidak bisa kamu ubah (contohnya di bagian 5.7)
- Kamu ingin mencatat sesuatu (misalnya jumlah dibaca) di dalam method yang sifatnya "hanya membaca"

### 5.2 RefCell: meminjam dengan buku catatan
`RefCell<T>` (dari `std::cell`) membungkus data dan menyediakan dua method:

| Method | Artinya | Mengembalikan |
|---|---|---|
| `.borrow()` | Pinjam untuk **membaca** | `Ref<T>` (bekerja seperti `&T`) |
| `.borrow_mut()` | Pinjam untuk **mengubah** | `RefMut<T>` (bekerja seperti `&mut T`) |

Keduanya bisa dipanggil lewat **`&self` biasa**.

```rust
use std::cell::RefCell;

struct Pencatat {
    pesan: RefCell<Vec<String>>,
}

impl Pencatat {
    fn catat(&self, teks: &str) {
        self.pesan.borrow_mut().push(teks.to_string());
    }

    fn jumlah(&self) -> usize {
        self.pesan.borrow().len()
    }
}

fn main() {
    let p = Pencatat {
        pesan: RefCell::new(Vec::new()),
    };
    p.catat("server menyala");
    p.catat("user login");

    println!("Jumlah catatan: {}", p.jumlah());
    for baris in p.pesan.borrow().iter() {
        println!("- {baris}");
    }
}
```
Output:
```
Jumlah catatan: 2
- server menyala
- user login
```
Perhatikan: `p` bahkan **tidak** ditulis `let mut`, dan `catat` hanya memakai `&self`. Tapi isinya bisa bertambah.

Melihat cara kerjanya lebih dekat:
```rust
use std::cell::RefCell;

fn main() {
    let angka = RefCell::new(10); // perhatikan: TANPA mut

    {
        let baca1 = angka.borrow();
        let baca2 = angka.borrow(); // boleh: banyak pembaca sekaligus
        println!("baca1 = {}, baca2 = {}", *baca1, *baca2);
    } // baca1 dan baca2 dikembalikan di sini

    {
        let mut tulis = angka.borrow_mut();
        *tulis += 5;
    } // tulis dikembalikan di sini

    println!("Sekarang: {}", angka.borrow());
}
```
Output:
```
baca1 = 10, baca2 = 10
Sekarang: 15
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `RefCell::new(10)` | Bungkus angka 10, lengkap dengan "buku catatan peminjaman" |
| `angka.borrow()` | Catat "+1 pembaca", lalu berikan akses baca |
| `angka.borrow_mut()` | Cek dulu: tidak boleh ada pembaca atau penulis lain. Kalau aman, catat "ada penulis", lalu berikan akses ubah |
| `*baca1`, `*tulis += 5` | `Ref` dan `RefMut` mengimplementasikan `Deref` (dan `DerefMut`), jadi dibuka dengan `*` seperti reference |
| `}` | `Ref` dan `RefMut` punya `Drop`: saat dibuang, mereka **menghapus catatan** peminjamannya. Lagi-lagi RAII! |

Lihat bagaimana tiga bagian hari ini bekerja sama: `RefCell` memakai **Deref** (bagian 2) untuk membuka isinya dan **Drop** (bagian 3) untuk mengembalikan pinjaman secara otomatis.

### 5.3 Aturan dicek saat program jalan
Apa yang terjadi kalau aturannya dilanggar? Compiler **tidak** akan menghentikanmu, karena pengecekannya dipindah ke saat program jalan:

```rust
use std::cell::RefCell;

fn main() {
    let angka = RefCell::new(10);

    let baca = angka.borrow();
    let mut tulis = angka.borrow_mut(); // ❌ masih ada yang membaca
    *tulis += 1;
    println!("{}", *baca);
}
```
Program berhasil di-compile, tapi saat dijalankan:
```

thread 'main' (12345) panicked at src/main.rs:7:27:
RefCell already borrowed
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
Angka dalam kurung `(12345)` adalah nomor thread. Angkanya akan berbeda di komputermu, abaikan saja.

Artinya: "`RefCell` sudah sedang dipinjam". `baca` masih memegang pinjaman baca, lalu kita meminta pinjaman tulis. Petugas perpustakaan menolak, dan programnya **panic**.

Kebalikannya juga panic (meminjam baca saat ada yang sedang menulis):
```rust
use std::cell::RefCell;

fn main() {
    let angka = RefCell::new(10);
    let mut tulis = angka.borrow_mut();
    *tulis += 1;
    println!("{}", angka.borrow());
}
```
Output saat dijalankan:
```

thread 'main' (12345) panicked at src/main.rs:7:26:
RefCell already mutably borrowed
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
"Sudah dipinjam untuk **diubah**". `tulis` belum dikembalikan saat kita meminta `borrow()`.

| Sedang ada | Minta `borrow()` | Minta `borrow_mut()` |
|---|---|---|
| Tidak ada pinjaman | ✅ | ✅ |
| 1 atau lebih pembaca | ✅ | ❌ panic `RefCell already borrowed` |
| 1 penulis | ❌ panic `RefCell already mutably borrowed` | ❌ panic `RefCell already borrowed` |

Cara menghindarinya:
1. **Pinjam sesingkat mungkin.** Pola `self.pesan.borrow_mut().push(...)` dalam satu baris itu ideal: pinjamannya dikembalikan di akhir baris.
2. Kalau harus menyimpan pinjaman di variabel, taruh di dalam blok `{ }` atau kembalikan dengan `drop(...)` (bagian 3.4) sebelum meminjam lagi.

> 💡 Ini harga yang dibayar untuk fleksibilitas: kesalahan yang dulu ditangkap compiler sekarang baru ketahuan saat program jalan. Karena itu, **pakai `RefCell` hanya kalau memang perlu**, dan selalu tulis test untuk kode yang memakainya.

### 5.4 Meminjam dengan aman: try_borrow_mut
Kalau kamu tidak yakin apakah sedang ada pinjaman, pakai versi yang mengembalikan `Result` (Day 13), bukan panic:

```rust
use std::cell::RefCell;

fn main() {
    let angka = RefCell::new(10);

    let baca = angka.borrow();
    match angka.try_borrow_mut() {
        Ok(mut tulis) => *tulis += 1,
        Err(e) => println!("Gagal meminjam untuk menulis: {e}"),
    }
    println!("Nilai: {}", *baca);
    drop(baca);

    match angka.try_borrow_mut() {
        Ok(mut tulis) => {
            *tulis += 1;
            println!("Berhasil menulis");
        }
        Err(e) => println!("Gagal: {e}"),
    }
    println!("Nilai akhir: {}", angka.borrow());
}
```
Output:
```
Gagal meminjam untuk menulis: RefCell already borrowed
Nilai: 10
Berhasil menulis
Nilai akhir: 11
```
| Panic kalau gagal | Mengembalikan `Result` |
|---|---|
| `borrow()` | `try_borrow()` |
| `borrow_mut()` | `try_borrow_mut()` |

Pada percobaan pertama, `baca` masih aktif, jadi kita mendapat `Err`. Setelah `drop(baca)`, percobaan kedua berhasil.

### 5.5 Cell: untuk nilai kecil yang bisa di-copy
`Cell<T>` adalah versi yang lebih sederhana dari `RefCell`. Ia **tidak pernah meminjamkan** isinya. Yang bisa kamu lakukan hanya:
- `.get()`: ambil **salinan** isinya
- `.set(nilai)`: **ganti** isinya dengan nilai baru

Karena tidak ada pinjaman, tidak ada yang perlu dicatat, dan **tidak mungkin panic**. Syaratnya: untuk `get`, isinya harus tipe **`Copy`** (angka, `bool`, `char`, Day 6).

Analogi: **papan skor** di pertandingan. Kamu tidak "meminjam" angkanya. Kamu hanya **melihat** angkanya (get) atau **mengganti** angkanya dengan yang baru (set).

```rust
use std::cell::Cell;

struct Artikel {
    judul: String,
    dilihat: Cell<u32>,
}

impl Artikel {
    fn baca(&self) -> &str {
        self.dilihat.set(self.dilihat.get() + 1);
        &self.judul
    }
}

fn main() {
    let artikel = Artikel {
        judul: String::from("Belajar Rust 14 Hari"),
        dilihat: Cell::new(0),
    };

    println!("{}", artikel.baca());
    println!("{}", artikel.baca());
    println!("{}", artikel.baca());
    println!("Dilihat {} kali", artikel.dilihat.get());
}
```
Output:
```
Belajar Rust 14 Hari
Belajar Rust 14 Hari
Belajar Rust 14 Hari
Dilihat 3 kali
```
`baca` hanya memakai `&self` (dari luar terlihat "hanya membaca"), tapi tetap bisa menambah penghitung `dilihat`.

Kalau isinya bukan `Copy`:
```rust
use std::cell::Cell;

fn main() {
    let nama = Cell::new(String::from("Budi"));
    let isi = nama.get();
}
```
Error (dipotong):
```
error[E0599]: the method `get` exists for struct `Cell<String>`, but its trait bounds were not satisfied
...
    = note: the following trait bounds were not satisfied:
            `String: Copy`
```
`String` bukan `Copy`, jadi `get` tidak tersedia. Untuk `String`, `Vec`, atau struct besar, pakai `RefCell`.

| | `Cell<T>` | `RefCell<T>` |
|---|---|---|
| Cara akses | `get` (salinan) dan `set` (ganti) | `borrow` dan `borrow_mut` (pinjam) |
| Cocok untuk | Angka, `bool`, `char` (tipe `Copy`) | `String`, `Vec`, struct, apa saja |
| Bisa panic? | ❌ Tidak pernah | ✅ Kalau aturan pinjam dilanggar |
| Biaya | Hampir nol | Sedikit (mencatat pinjaman) |

### 5.6 Gabungan Rc dan RefCell
Sekarang kita gabungkan dua kemampuan:
- `Rc<T>`: **banyak pemilik**, tapi hanya bisa dibaca
- `RefCell<T>`: bisa **diubah** lewat `&`

`Rc<RefCell<T>>` = **banyak pemilik yang semuanya bisa mengubah data yang sama**. Ini pola yang sangat sering muncul.

Contoh: Budi dan Komang punya **rekening bersama**.
```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Rekening {
    saldo: i64,
}

struct Pengguna {
    nama: String,
    rekening: Rc<RefCell<Rekening>>,
}

impl Pengguna {
    fn setor(&self, jumlah: i64) {
        self.rekening.borrow_mut().saldo += jumlah;
        println!("{} setor {jumlah}", self.nama);
    }

    fn tarik(&self, jumlah: i64) -> Result<(), String> {
        let mut rek = self.rekening.borrow_mut();
        if rek.saldo < jumlah {
            return Err(format!("{}: saldo tidak cukup", self.nama));
        }
        rek.saldo -= jumlah;
        println!("{} tarik {jumlah}", self.nama);
        Ok(())
    }
}

fn main() {
    let rekening_bersama = Rc::new(RefCell::new(Rekening { saldo: 0 }));

    let budi = Pengguna {
        nama: String::from("Budi"),
        rekening: Rc::clone(&rekening_bersama),
    };
    let komang = Pengguna {
        nama: String::from("Komang"),
        rekening: Rc::clone(&rekening_bersama),
    };

    budi.setor(100_000);
    komang.setor(50_000);
    if let Err(e) = komang.tarik(30_000) {
        println!("{e}");
    }
    if let Err(e) = budi.tarik(500_000) {
        println!("{e}");
    }

    println!("Saldo akhir: {:?}", rekening_bersama.borrow());
    println!("Pemilik rekening: {}", Rc::strong_count(&rekening_bersama));
}
```
Output:
```
Budi setor 100000
Komang setor 50000
Komang tarik 30000
Budi: saldo tidak cukup
Saldo akhir: Rekening { saldo: 120000 }
Pemilik rekening: 3
```

```text
  budi.rekening ─────┐
                     │      ┌─────────────────────────────┐
  komang.rekening ───┼─────▶│ Rc   (penghitung: 3)        │
                     │      │ └─ RefCell (catatan pinjam) │
  rekening_bersama ──┘      │     └─ Rekening { saldo }   │
                            └─────────────────────────────┘
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `Rc::new(RefCell::new(Rekening { .. }))` | Bungkus dari dalam ke luar: data → `RefCell` (bisa diubah) → `Rc` (bisa dibagi) |
| `Rc::clone(&rekening_bersama)` | Budi dan Komang masing-masing jadi pemilik |
| `self.rekening.borrow_mut()` | `Rc` dibuka otomatis (deref), lalu `RefCell` dipinjam untuk diubah |
| `let mut rek = ...borrow_mut();` di `tarik` | Pinjaman disimpan di variabel karena dipakai beberapa baris. Dikembalikan otomatis saat function selesai, termasuk saat `return Err(...)` |

> 💡 Urutan pembungkusnya penting. `Rc<RefCell<T>>` artinya "satu data yang bisa diubah, dibagi ke banyak pemilik". Kebalikannya, `RefCell<Rc<T>>`, artinya "satu tempat yang isinya bisa diganti dengan `Rc` lain", dan itu jarang dibutuhkan.

### 5.7 Contoh nyata: pengirim palsu di test
Situasi klasik di dunia kerja: kamu ingin mengetes kode yang **mengirim notifikasi** (email, SMS), tapi saat test kamu tidak mau benar-benar mengirim email. Solusinya: buat **pengirim palsu** (*mock*) yang hanya **mencatat** pesan yang seharusnya terkirim.

Masalahnya, trait `Pengirim` sudah ditentukan memakai `&self`, jadi pengirim palsu tidak bisa memakai `&mut self` untuk mencatat. `RefCell` menyelesaikannya.

```rust
trait Pengirim {
    fn kirim(&self, pesan: &str);
}

struct PengawasKuota<'a, P: Pengirim> {
    pengirim: &'a P,
    batas: u32,
}

impl<'a, P: Pengirim> PengawasKuota<'a, P> {
    fn cek(&self, terpakai: u32) {
        let persen = terpakai * 100 / self.batas;
        if persen >= 100 {
            self.pengirim.kirim("Kuota habis!");
        } else if persen >= 80 {
            self.pengirim.kirim("Kuota hampir habis");
        }
    }
}

struct PengirimLayar;

impl Pengirim for PengirimLayar {
    fn kirim(&self, pesan: &str) {
        println!("📨 {pesan}");
    }
}

fn main() {
    let layar = PengirimLayar;
    let pengawas = PengawasKuota {
        pengirim: &layar,
        batas: 100,
    };
    pengawas.cek(50);
    pengawas.cek(85);
    pengawas.cek(120);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct PengirimPalsu {
        terkirim: RefCell<Vec<String>>,
    }

    impl Pengirim for PengirimPalsu {
        fn kirim(&self, pesan: &str) {
            self.terkirim.borrow_mut().push(pesan.to_string());
        }
    }

    #[test]
    fn kirim_peringatan_saat_80_persen() {
        let palsu = PengirimPalsu {
            terkirim: RefCell::new(Vec::new()),
        };
        let pengawas = PengawasKuota {
            pengirim: &palsu,
            batas: 100,
        };

        pengawas.cek(85);

        assert_eq!(palsu.terkirim.borrow().len(), 1);
        assert_eq!(palsu.terkirim.borrow()[0], "Kuota hampir habis");
    }

    #[test]
    fn diam_saat_masih_aman() {
        let palsu = PengirimPalsu {
            terkirim: RefCell::new(Vec::new()),
        };
        let pengawas = PengawasKuota {
            pengirim: &palsu,
            batas: 100,
        };

        pengawas.cek(10);

        assert!(palsu.terkirim.borrow().is_empty());
    }
}
```
Output `cargo run`:
```
📨 Kuota hampir habis
📨 Kuota habis!
```
Output `cargo test`:
```
running 2 tests
test tests::diam_saat_masih_aman ... ok
test tests::kirim_peringatan_saat_80_persen ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `PengawasKuota<'a, P: Pengirim>` | Struct generic (Day 10) yang meminjam sebuah pengirim (lifetime `'a`, Day 13) |
| `PengirimLayar` | Pengirim "asli" untuk program: mencetak ke layar |
| `PengirimPalsu` | Pengirim palsu untuk test: hanya mencatat ke `RefCell<Vec<String>>` |
| `self.terkirim.borrow_mut().push(...)` | Mengubah catatan walaupun `kirim` hanya punya `&self` |
| `use std::cell::RefCell;` di dalam `mod tests` | `RefCell` hanya dipakai di test, jadi `use`-nya ditaruh di sana supaya tidak ada warning `unused import` |

`PengawasKuota` tidak tahu dan tidak peduli apakah pengirimnya asli atau palsu. Inilah kekuatan trait + interior mutability untuk testing. Kamu akan menemui pola ini lagi saat mengetes REST API di Minggu 4.

### 5.8 Reference cycle dan memory leak
Rust sangat aman soal memori, tapi ada satu celah: dengan `Rc` dan `RefCell`, kamu bisa membuat **lingkaran** pemilik (*reference cycle*).

Bayangkan Budi memegang kunci rumah Komang, dan Komang memegang kunci rumah Budi. Aturan `Rc`: rumah baru dibongkar saat **tidak ada lagi** yang memegang kuncinya. Budi menunggu Komang melepas kunci, Komang menunggu Budi. Tidak ada yang mau duluan, jadi **kedua rumah tidak pernah dibongkar**.

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Orang {
    nama: String,
    teman: RefCell<Option<Rc<Orang>>>,
}

impl Drop for Orang {
    fn drop(&mut self) {
        println!("👋 {} dibersihkan", self.nama);
    }
}

fn main() {
    let budi = Rc::new(Orang {
        nama: String::from("Budi"),
        teman: RefCell::new(None),
    });
    let komang = Rc::new(Orang {
        nama: String::from("Komang"),
        teman: RefCell::new(None),
    });

    // Budi menunjuk Komang, Komang menunjuk Budi
    *budi.teman.borrow_mut() = Some(Rc::clone(&komang));
    *komang.teman.borrow_mut() = Some(Rc::clone(&budi));

    println!("Pemilik Budi  : {}", Rc::strong_count(&budi));
    println!("Pemilik Komang: {}", Rc::strong_count(&komang));
    println!("Akhir main");
}
```
Output:
```
Pemilik Budi  : 2
Pemilik Komang: 2
Akhir main
```
Perhatikan: pesan `👋 ... dibersihkan` **tidak pernah muncul**!

```text
  variabel budi ──▶ ┌──────────────┐ teman ──▶ ┌──────────────┐ ◀── variabel komang
                    │ Budi   (2)   │           │ Komang (2)   │
                    └──────────────┘ ◀── teman └──────────────┘

  Akhir main: variabel budi dan komang dibuang, penghitung turun jadi 1 dan 1.
  Tapi Budi masih "dimiliki" Komang, Komang masih "dimiliki" Budi.
  Penghitung tidak pernah 0  ──▶  tidak pernah dibersihkan  ──▶  memory leak
```
Ini adalah **memory leak** (Day 4): memori yang tidak dipakai siapa pun, tapi tidak pernah dikembalikan. Rust **tidak** mencegah ini saat compile. Di program yang berjalan lama (misalnya web server), leak seperti ini membuat memori terus membengkak.

> 💡 Leak tidak membuat program crash seketika dan tidak merusak data, jadi Rust menganggapnya "aman" (*memory safe*), hanya boros. Tetap saja, kamu harus menghindarinya.

### 5.9 Weak: menunjuk tanpa memiliki
Solusinya: salah satu arah jangan **memiliki**, cukup **menunjuk**. Itulah `Weak<T>` (lemah): sebuah pointer ke data milik `Rc` yang **tidak ikut dihitung sebagai pemilik**.

Analogi: kamu menyimpan **alamat rumah teman** di buku catatanmu. Alamat itu tidak membuatmu jadi pemilik rumahnya. Kalau rumahnya dibongkar, alamatmu jadi tidak berguna, dan kamu harus mengecek dulu sebelum berkunjung.

| | `Rc<T>` (strong) | `Weak<T>` |
|---|---|---|
| Ikut memiliki? | ✅ | ❌ |
| Mencegah data dibersihkan? | ✅ | ❌ |
| Dihitung di | `Rc::strong_count` | `Rc::weak_count` |
| Cara membuat | `Rc::clone(&rc)` | `Rc::downgrade(&rc)` |
| Cara memakai isinya | Langsung | `.upgrade()` dulu, hasilnya `Option<Rc<T>>` |

```rust
use std::rc::{Rc, Weak};

fn main() {
    let lemari: Weak<String>;
    {
        let asli = Rc::new(String::from("jaket"));
        lemari = Rc::downgrade(&asli);

        println!(
            "strong = {}, weak = {}",
            Rc::strong_count(&asli),
            Rc::weak_count(&asli)
        );
        match lemari.upgrade() {
            Some(isi) => println!("Di dalam blok: masih ada {isi}"),
            None => println!("Di dalam blok: sudah hilang"),
        }
    } // asli dibersihkan di sini (strong jadi 0)

    match lemari.upgrade() {
        Some(isi) => println!("Di luar blok: masih ada {isi}"),
        None => println!("Di luar blok: sudah hilang"),
    }
}
```
Output:
```
strong = 1, weak = 1
Di dalam blok: masih ada jaket
Di luar blok: sudah hilang
```
`upgrade()` mengembalikan `Option` (Day 10) karena datanya **mungkin sudah tidak ada**. Rust memaksamu menangani kemungkinan `None`, jadi tidak ada dangling pointer.

### Contoh nyata: pohon folder dengan induk dan anak
Struktur folder adalah contoh sempurna:
- **Induk memiliki anak**: kalau folder `src` dihapus, isinya ikut terhapus. Jadi induk memegang anak dengan `Rc` (strong).
- **Anak hanya menunjuk induk**: file `main.rs` perlu tahu ia ada di folder mana, tapi tidak boleh membuat folder induknya tetap hidup. Jadi anak memegang induk dengan `Weak`.

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Simpul {
    nama: String,
    induk: RefCell<Weak<Simpul>>,
    anak: RefCell<Vec<Rc<Simpul>>>,
}

impl Simpul {
    fn baru(nama: &str) -> Rc<Simpul> {
        Rc::new(Simpul {
            nama: nama.to_string(),
            induk: RefCell::new(Weak::new()),
            anak: RefCell::new(Vec::new()),
        })
    }
}

fn tambah_anak(induk: &Rc<Simpul>, anak: &Rc<Simpul>) {
    induk.anak.borrow_mut().push(Rc::clone(anak));
    *anak.induk.borrow_mut() = Rc::downgrade(induk);
}

fn nama_induk(simpul: &Simpul) -> String {
    match simpul.induk.borrow().upgrade() {
        Some(induk) => induk.nama.clone(),
        None => String::from("(tidak ada)"),
    }
}

impl Drop for Simpul {
    fn drop(&mut self) {
        println!("🗑️ {} dibersihkan", self.nama);
    }
}

fn main() {
    let src = Simpul::baru("src");
    let main_rs = Simpul::baru("main.rs");
    let todo_rs = Simpul::baru("todo.rs");

    tambah_anak(&src, &main_rs);
    tambah_anak(&src, &todo_rs);

    for anak in src.anak.borrow().iter() {
        println!("{} ada di dalam {}", anak.nama, nama_induk(anak));
    }
    println!("Induk dari src: {}", nama_induk(&src));

    println!(
        "src: strong = {}, weak = {}",
        Rc::strong_count(&src),
        Rc::weak_count(&src)
    );
    println!(
        "main.rs: strong = {}, weak = {}",
        Rc::strong_count(&main_rs),
        Rc::weak_count(&main_rs)
    );

    drop(src);
    println!(
        "Setelah src di-drop, induk main.rs: {}",
        nama_induk(&main_rs)
    );
    println!("Akhir main");
}
```
Output:
```
main.rs ada di dalam src
todo.rs ada di dalam src
Induk dari src: (tidak ada)
src: strong = 1, weak = 2
main.rs: strong = 2, weak = 0
🗑️ src dibersihkan
Setelah src di-drop, induk main.rs: (tidak ada)
Akhir main
🗑️ todo.rs dibersihkan
🗑️ main.rs dibersihkan
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `induk: RefCell<Weak<Simpul>>` | Penunjuk ke induk. `Weak` supaya tidak ada lingkaran. `RefCell` supaya bisa diisi **setelah** simpul dibuat |
| `anak: RefCell<Vec<Rc<Simpul>>>` | Daftar anak yang **dimiliki**. `RefCell` supaya bisa ditambah lewat `&` |
| `Weak::new()` | `Weak` kosong yang belum menunjuk apa pun. `upgrade()`-nya selalu `None` |
| `Rc::downgrade(induk)` | Buat `Weak` dari `Rc`. `weak_count` naik, `strong_count` tetap |
| `src: strong = 1, weak = 2` | Pemilik `src` hanya variabel `src`. Dua anak hanya menunjuk (weak) |
| `main.rs: strong = 2` | Pemilik `main.rs`: variabel `main_rs` dan daftar anak milik `src` |
| `drop(src)` | `strong_count` `src` jadi 0, jadi `src` **benar-benar** dibersihkan, walaupun masih ada 2 `Weak` yang menunjuknya |

```text
             ┌──────────────┐
             │     src      │
             └──────────────┘
          Rc │   ▲       ▲  │ Rc
     (memiliki)  │ Weak  │  (memiliki)
             ▼   │       │  ▼
      ┌──────────────┐ ┌──────────────┐
      │   main.rs    │ │   todo.rs    │
      └──────────────┘ └──────────────┘
```
Panah ke bawah (memiliki) memakai `Rc`, panah ke atas (menunjuk) memakai `Weak`. Tidak ada lingkaran strong, jadi semua simpul dibersihkan dengan benar. Bandingkan dengan contoh Budi dan Komang yang tidak pernah dibersihkan.

> 💡 Aturan praktis: dalam hubungan **induk dan anak**, induk memegang anak dengan `Rc`, anak memegang induk dengan `Weak`. Pemilik "ke bawah", penunjuk "ke atas".

### 5.10 Memilih smart pointer yang tepat
Ini tabel paling penting hari ini. Mulai dari baris paling atas, pilih yang **paling sederhana** yang sudah cukup:

| Kebutuhanmu | Pakai | Contoh |
|---|---|---|
| Satu pemilik, data biasa | Nilai biasa (tanpa smart pointer) | `let skor = 90;`, `let nama = String::from("Budi");` |
| Hanya perlu meminjam sebentar | Reference `&T` atau `&mut T` | `fn cetak(nama: &str)` |
| Data harus di heap, satu pemilik (tipe rekursif, trait object, data besar) | `Box<T>` | `Box<Daftar>`, `Vec<Box<dyn Bentuk>>` |
| Banyak pemilik, hanya membaca | `Rc<T>` | Konfigurasi yang dibaca banyak bagian |
| Mengubah angka atau `bool` lewat `&self` | `Cell<T>` | Penghitung "dilihat" |
| Mengubah data apa saja lewat `&self`, satu pemilik | `RefCell<T>` | Pengirim palsu di test |
| Banyak pemilik, **dan** semuanya bisa mengubah | `Rc<RefCell<T>>` | Rekening bersama, riwayat bersama |
| Menunjuk data milik `Rc` tanpa ikut memiliki (mencegah lingkaran) | `Weak<T>` | Anak menunjuk induk |
| Banyak pemilik di banyak **thread** | `Arc<T>`, `Arc<Mutex<T>>` | Minggu 3 |

```text
  Butuh banyak pemilik?
  ├── Tidak ─▶ Butuh di heap (rekursif / dyn Trait)?
  │            ├── Ya    ─▶ Box<T>
  │            └── Tidak ─▶ nilai biasa atau &T
  └── Ya ───▶ Perlu mengubah isinya?
               ├── Tidak ─▶ Rc<T>
               └── Ya    ─▶ Rc<RefCell<T>>  (+ Weak<T> untuk arah "ke atas")
```

> 💡 Pemula Rust sering tergoda membungkus semuanya dengan `Rc<RefCell<...>>` supaya "compiler tidak rewel". Hindari itu. Setiap `RefCell` memindahkan pengecekan dari compile ke saat jalan, dan setiap `Rc` menambah kemungkinan lingkaran. Kalau desain dengan ownership biasa masih bisa, pakai itu.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / akibat | Perbaikan |
|---|---|---|
| `self.pesan.push(..)` di method `&self` | `cannot borrow self.pesan as mutable, as it is behind a & reference` | Kalau bisa, ubah ke `&mut self`. Kalau tidak bisa, bungkus field dengan `RefCell` |
| `borrow_mut()` saat masih ada `borrow()` aktif | Panic: `RefCell already borrowed` | Pinjam sesingkat mungkin, pakai blok `{ }` atau `drop(...)` |
| `borrow()` saat masih ada `borrow_mut()` aktif | Panic: `RefCell already mutably borrowed` | Sama seperti di atas |
| `Cell<String>` lalu `.get()` | `the method get exists for struct Cell<String>, but its trait bounds were not satisfied` | Pakai `RefCell<String>` |
| Lupa `use std::cell::RefCell;` | `cannot find type RefCell in this scope` | Tambahkan `use` |
| Dua `Rc` saling menunjuk | Tidak error, tapi **memory leak** (`Drop` tidak pernah dipanggil) | Satu arah pakai `Weak` |
| Memakai hasil `upgrade()` langsung | `no field nama on type Option<Rc<...>>` | Tangani `Option`-nya dengan `match` atau `if let` |

### ✍️ Latihan mini
1. Buat struct `Penghitung { nilai: Cell<i32> }` dengan method `tambah(&self)` dan `ambil(&self) -> i32`. Panggil `tambah` 5 kali.
2. Sengaja buat program yang panic dengan `RefCell already borrowed`. Lalu perbaiki dengan memindahkan pinjaman ke dalam blok `{ }`.
3. Buat `Rc<RefCell<Vec<String>>>` bernama `belanja`. Buat dua pemilik, `budi` dan `komang`, yang masing-masing menambah 2 barang. Cetak isi daftar dari variabel `belanja`.
4. Tambahkan field `jumlah_baca: Cell<u32>` ke `Simpul` di contoh pohon folder. Setiap kali `nama_induk` dipanggil, tambah `jumlah_baca` milik simpul yang ditanya.
5. Dari contoh Budi dan Komang (5.8), ubah `teman` menjadi `RefCell<Option<Weak<Orang>>>`. Apakah pesan `👋 ... dibersihkan` sekarang muncul?

---

## 6. Rangkuman

| Topik | Inti |
|---|---|
| Smart pointer | Pointer yang **memiliki** datanya dan punya kemampuan tambahan. `String` dan `Vec` juga smart pointer |
| `Box<T>` | Menaruh data di heap, satu pemilik. Untuk tipe rekursif, trait object (`Box<dyn Trait>`), dan data besar |
| `dyn Trait` | "Tipe apa saja yang punya trait ini", dicek saat program jalan (dynamic dispatch). Harus di balik pointer |
| Dereference `*` | Ikuti alamat, ambil isinya. Bekerja pada `&T`, `Box<T>`, dan apa pun yang punya `Deref` |
| `Deref` dan `DerefMut` | Mengajari Rust cara membuka smart pointer untuk dibaca (`Deref`) dan diubah (`DerefMut`) |
| Deref coercion | `&Box<String>` dan `&String` otomatis jadi `&str`. Method juga ikut terbuka otomatis |
| `Drop` | Kode yang otomatis jalan saat nilai dibuang. Urutan buang: terbalik dari urutan dibuat |
| `drop(x)` | Membuang lebih awal. `x.drop()` dilarang (E0040) supaya tidak terjadi double free |
| RAII | Ambil sumber daya saat dibuat, kembalikan otomatis di `Drop`. Itu sebabnya Rust tidak butuh garbage collector |
| `Rc<T>` | Banyak pemilik, hanya baca. `Rc::clone` murah (hanya menambah penghitung). Data dibersihkan saat `strong_count` jadi 0 |
| `Arc<T>` | Seperti `Rc`, tapi aman untuk banyak thread (Minggu 3) |
| `RefCell<T>` | Mengubah data lewat `&`. `borrow` dan `borrow_mut` dicek saat jalan, panic kalau melanggar aturan |
| `Cell<T>` | `get` dan `set` untuk tipe `Copy`. Tidak pernah panic |
| `Rc<RefCell<T>>` | Banyak pemilik yang semuanya bisa mengubah data yang sama |
| `Weak<T>` | Menunjuk tanpa memiliki. `upgrade()` mengembalikan `Option`. Dipakai untuk mencegah lingkaran (memory leak) |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Kenapa `enum Daftar { Isi(i32, Daftar), Kosong }` ditolak, dan bagaimana `Box` menyelesaikannya?
2. Apa beda `fn f<T: Bentuk>(b: &T)` dan `fn f(b: &dyn Bentuk)`?
3. Apa yang sebenarnya dilakukan Rust saat kamu menulis `*kotak` pada struct yang mengimplementasikan `Deref`?
4. Kenapa `sapa(&nama)` berhasil padahal `nama` bertipe `String` dan `sapa` meminta `&str`?
5. Kenapa `kamar.drop()` dilarang, tapi `drop(kamar)` boleh?
6. Apa bedanya `Rc::clone(&a)` dengan `(*a).clone()`?
7. Kenapa data di dalam `Rc<T>` tidak bisa diubah?
8. `RefCell` tetap mengikuti aturan borrowing. Lalu apa bedanya dengan `&` dan `&mut` biasa?
9. Kapan kamu memakai `Cell` dan bukan `RefCell`?
10. Bagaimana memory leak bisa terjadi di Rust, dan bagaimana `Weak` mencegahnya?

<details>
<summary>Lihat jawaban</summary>

1. Karena ukurannya tak terhingga: `Daftar` berisi `Daftar` yang berisi `Daftar` dan seterusnya, padahal Rust harus tahu ukuran setiap tipe saat compile. `Box<Daftar>` hanya berupa pointer (8 byte), sedangkan isinya ditaruh di heap, jadi ukuran `Daftar` menjadi pasti.
2. Versi generic diselesaikan saat **compile** (compiler membuat versi khusus untuk setiap tipe, static dispatch). Versi `dyn` hanya satu function, dan method yang tepat dicari saat program **jalan** (dynamic dispatch). `dyn` memungkinkan satu koleksi berisi tipe berbeda, misalnya `Vec<Box<dyn Bentuk>>`.
3. Rust mengubahnya menjadi `*(kotak.deref())`: memanggil `deref` untuk mendapat reference ke isinya, lalu melakukan `*` pada reference biasa itu.
4. Karena deref coercion: `String` mengimplementasikan `Deref<Target = str>`, jadi Rust otomatis mengubah `&String` menjadi `&str` saat compile.
5. Kalau `kamar.drop()` diizinkan, Rust tetap akan memanggil `drop` lagi di akhir scope, jadi kamar dibersihkan dua kali (double free). `drop(kamar)` **memindahkan** kepemilikan ke function `drop`, sehingga `kamar` tidak ada lagi dan hanya dibersihkan sekali.
6. `Rc::clone(&a)` hanya menambah penghitung dan membuat pointer baru ke data yang **sama** (murah). Menyalin isinya membuat data **baru** di tempat lain (biaya sebanding ukuran data), dan kedua salinan tidak lagi berbagi perubahan.
7. Karena `Rc` berarti banyak pemilik yang bisa membaca kapan saja. Kalau salah satunya boleh mengubah, aturan "banyak pembaca **atau** satu penulis" langsung dilanggar. Karena itu `Rc` tidak mengimplementasikan `DerefMut`.
8. Bedanya hanya **kapan dicek**. `&` dan `&mut` dicek saat compile (kode yang salah tidak bisa di-compile). `RefCell` mencatat pinjaman saat program jalan, dan kalau aturannya dilanggar, programnya panic.
9. Saat isinya tipe `Copy` yang kecil (angka, `bool`, `char`) dan kamu cukup mengambil salinan atau mengganti nilainya. `Cell` tidak pernah panic dan hampir tanpa biaya. Untuk `String`, `Vec`, dan struct, pakai `RefCell`.
10. Saat dua (atau lebih) `Rc` saling menunjuk membentuk lingkaran: penghitung masing-masing tidak pernah jadi 0, jadi datanya tidak pernah dibersihkan. `Weak` menunjuk tanpa ikut dihitung sebagai pemilik, jadi kalau satu arah lingkaran memakai `Weak`, penghitung strong bisa mencapai 0 dan data dibersihkan dengan benar.

</details>

---

## 7. Challenge

### 🔴 Boss Minggu 2: Todo CLI
Selamat datang di Boss pertamamu! Challenge ini menggabungkan **hampir semua** yang kamu pelajari selama 2 minggu: struct, enum, `match`, module, trait, `Result`, error buatan sendiri, closure, `Vec`, `HashMap`, iterator, test, dan smart pointer.

Buat project baru `todo_cli`: sebuah program **REPL** untuk mengelola daftar tugas. **REPL** (*Read, Eval, Print, Loop*) adalah program yang terus-menerus: **membaca** perintah, **menjalankannya**, **mencetak** hasilnya, lalu **mengulang** lagi. Contoh REPL yang kamu kenal: terminal itu sendiri.

### Perintah yang harus didukung
| Perintah | Fungsi | Contoh |
|---|---|---|
| `tambah <judul>` | Menambah todo baru. Judul boleh berisi spasi | `tambah beli susu di warung` |
| `selesai <id>` | Menandai todo sebagai selesai | `selesai 2` |
| `hapus <id>` | Menghapus todo | `hapus 3` |
| `daftar` | Menampilkan semua todo | `daftar` |
| `statistik` | Menampilkan total, selesai, belum, dan 5 kata yang paling sering muncul di judul | `statistik` |
| `keluar` | Keluar dari program | `keluar` |

### Struktur folder
```
todo_cli/
├── Cargo.toml
└── src/
    ├── main.rs       ← REPL: baca input, panggil parse, panggil TodoList, cetak hasil
    ├── perintah.rs   ← enum Perintah, enum ParseError (dengan Display), fn parse
    └── todo.rs       ← struct Todo, struct TodoList, enum TodoError (dengan Display)
```

### Contoh sesi
Tulisan setelah `> ` adalah yang diketik user:
```
📝 Todo CLI. Ketik perintah (tambah, selesai, hapus, daftar, statistik, keluar)
> tambah Beli susu di warung
✅ Todo #1 ditambahkan
> tambah Belajar Rust bab smart pointer
✅ Todo #2 ditambahkan
> tambah beli pulsa
✅ Todo #3 ditambahkan
> tambah Belajar Rust bab trait
✅ Todo #4 ditambahkan
> tambah
❌ argumen kurang, contoh: tambah beli susu
> daftar
[ ] #1 Beli susu di warung
[ ] #2 Belajar Rust bab smart pointer
[ ] #3 beli pulsa
[ ] #4 Belajar Rust bab trait
> selesai 2
🎉 'Belajar Rust bab smart pointer' selesai
> selesai 2
❌ todo #2 sudah selesai sebelumnya
> selesai abc
❌ 'abc' bukan id yang valid
> hapus 9
❌ todo #9 tidak ditemukan
> hapus 3
🗑️ 'beli pulsa' dihapus
> terbang
❌ perintah 'terbang' tidak dikenal
> daftar
[ ] #1 Beli susu di warung
[x] #2 Belajar Rust bab smart pointer
[ ] #4 Belajar Rust bab trait
> statistik
Total: 3 | Selesai: 1 | Belum: 2
Kata terbanyak:
  bab: 2
  belajar: 2
  rust: 2
  beli: 1
  di: 1
> keluar
Sampai jumpa! 3 todo tersimpan
```
Perhatikan beberapa detail:
- Id **tidak dipakai ulang**: setelah `#3` dihapus, todo berikutnya tetap `#5`, bukan `#3`.
- Kata dihitung **tanpa membedakan huruf besar kecil** (`Beli` dan `beli` dihitung sama).
- Kata dengan jumlah sama diurutkan **sesuai abjad** (`bab`, `belajar`, `rust`), supaya hasilnya selalu sama setiap dijalankan.
- Semua kesalahan input ditangani dengan pesan yang ramah, programnya **tidak pernah panic**.

### Syarat
- [ ] Dipisah menjadi 3 file: `main.rs`, `todo.rs`, `perintah.rs` (module, Day 9)
- [ ] `perintah.rs` memakai desain parser dari challenge Day 13: `enum Perintah`, `enum ParseError` yang mengimplementasikan `Display`, dan `fn parse(input: &str) -> Result<Perintah, ParseError>`
- [ ] `todo.rs` berisi `struct Todo { id, judul, selesai }` dan `struct TodoList`
- [ ] Method `TodoList` yang bisa gagal mengembalikan `Result<_, TodoError>`, misalnya:
  - `tambah(&mut self, judul: &str) -> Result<u32, TodoError>` (gagal kalau judul kosong)
  - `selesaikan(&mut self, id: u32) -> Result<&Todo, TodoError>` (gagal kalau id tidak ada atau sudah selesai)
  - `hapus(&mut self, id: u32) -> Result<Todo, TodoError>` (gagal kalau id tidak ada)
- [ ] `TodoError` mengimplementasikan `Display`
- [ ] **Nol** `unwrap()` dan `expect()` di luar kode test. Semua error ditangani dengan `match`, `if let`, atau `?`
- [ ] `statistik` menampilkan total, selesai, belum, dan **5 kata terbanyak** di semua judul (pakai `HashMap`, lalu diurutkan)
- [ ] Memakai **minimal satu** konsep Day 14 secara bermakna. Pilih salah satu atau lebih:
  - **A.** `fn main() -> Result<(), Box<dyn Error>>`, supaya error dari `read_line` dan `flush` bisa memakai `?`
  - **B.** `impl Drop for TodoList` yang mencetak `Sampai jumpa! N todo tersimpan` saat program selesai
  - **C.** Riwayat bersama `Rc<RefCell<Vec<String>>>` yang dipegang oleh `TodoList` (mencatat setiap aksi) **dan** oleh `main` (untuk menampilkannya lewat perintah tambahan `riwayat`)
- [ ] Minimal **8 unit test** untuk `TodoList` dan `parse`
- [ ] `cargo fmt` sudah dijalankan, `cargo clippy` **tanpa warning**, `cargo test` lulus semua

### Petunjuk
**1. Mulai dari `perintah.rs`.** Kamu sudah punya desainnya dari Day 13. Untuk `tambah`, ambil **semua** sisa teks sebagai judul. method `split_once(' ')` milik `str` sangat membantu: ia memotong teks di spasi **pertama** dan mengembalikan `Option` berisi dua bagian:
```rust
let (kata, sisa) = match input.split_once(' ') {
    Some((kata, sisa)) => (kata, sisa.trim()),
    None => (input, ""),
};
```

**2. Lalu `todo.rs`, lengkap dengan test-nya**, sebelum menyentuh `main.rs`. Bagian logika yang tidak membaca keyboard jauh lebih mudah dites. Simpan `id_berikutnya: u32` di dalam `TodoList` supaya id tidak pernah dipakai ulang. Untuk mencari todo berdasarkan id, pakai iterator (Day 12):
```rust
let todo = self
    .todos
    .iter_mut()
    .find(|t| t.id == id)
    .ok_or(TodoError::TidakDitemukan(id))?;
```
`ok_or` mengubah `Option` menjadi `Result`: `Some(x)` jadi `Ok(x)`, `None` jadi `Err(...)`. Untuk `hapus`, pakai `.position(...)` lalu `self.todos.remove(posisi)`.

**3. Menghitung kata.** Pola `entry` dari Day 12, lalu ubah `HashMap` menjadi `Vec` supaya bisa diurutkan:
```rust
let mut kata_teratas: Vec<(String, usize)> = hitungan.into_iter().collect();
kata_teratas.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
kata_teratas.truncate(5);
```
`b.1.cmp(&a.1)` mengurutkan jumlah dari **besar ke kecil** (perhatikan `b` di depan). `then_with` artinya "kalau jumlahnya sama, urutkan berdasarkan kata, dari A ke Z". `truncate(5)` membuang semua elemen setelah elemen ke-5.

**4. REPL di `main.rs`.** Kerangkanya:
```rust
fn main() -> Result<(), Box<dyn Error>> {
    // ... buat TodoList ...
    loop {
        print!("> ");
        io::stdout().flush()?;

        let mut baris = String::new();
        if io::stdin().read_line(&mut baris)? == 0 {
            break; // input habis (Ctrl+D)
        }

        let perintah = match parse(&baris) {
            Ok(p) => p,
            Err(e) => {
                println!("❌ {e}");
                continue;
            }
        };

        // ... match perintah { ... } ...
    }
    Ok(())
}
```
`read_line` mengembalikan **jumlah byte** yang dibaca. Kalau `0`, artinya input sudah habis (user menekan `Ctrl+D`, atau input dikirim lewat file). Tanpa pengecekan ini, programmu akan berputar selamanya. Kamu butuh `use std::io::{self, Write};` dan `use std::error::Error;`.

**5. Pilihan B (Drop).** Cukup beberapa baris:
```rust
impl Drop for TodoList {
    fn drop(&mut self) {
        println!("Sampai jumpa! {} todo tersimpan", self.todos.len());
    }
}
```
Saat `keluar` memanggil `break`, `main` selesai, `TodoList` keluar dari scope, dan pesannya tercetak otomatis. Tidak perlu memanggil apa pun.

**6. Pilihan C (riwayat bersama).** Buat riwayat di `main`, lalu berikan satu pemilik ke `TodoList`:
```rust
let riwayat: Riwayat = Rc::new(RefCell::new(Vec::new()));
let mut list = TodoList::new(Rc::clone(&riwayat));
```
`Riwayat` di sini adalah **type alias** (Day 8) supaya tidak menulis tipe panjang berulang kali: `pub type Riwayat = Rc<RefCell<Vec<String>>>;`. Di dalam method `TodoList`, catat dengan `self.riwayat.borrow_mut().push(format!("hapus #{id}"));`. Di test, kamu bisa mengecek `riwayat.borrow().len()` dan `Rc::strong_count(&riwayat)`.

**7. Test.** Di dalam `#[cfg(test)] mod tests`, `unwrap()` **boleh** dipakai, karena kalau gagal, memang test-nya yang seharusnya gagal. Function bantuan seperti ini mengurangi kode berulang:
```rust
fn list_baru() -> (TodoList, Riwayat) {
    let riwayat: Riwayat = Rc::new(RefCell::new(Vec::new()));
    (TodoList::new(Rc::clone(&riwayat)), riwayat)
}
```
Ide test: id berurutan, judul kosong ditolak, `selesaikan` mengubah status, `selesaikan` dua kali error, id tidak ada error, id tidak dipakai ulang setelah `hapus`, statistik menghitung kata dengan benar, `parse` untuk setiap perintah, `parse` dengan id bukan angka, `parse` perintah tidak dikenal.

**8. Mencoba tanpa mengetik.** Kamu bisa mengirim beberapa perintah sekaligus lewat terminal:
```bash
printf 'tambah beli susu\ntambah cuci motor\nselesai 1\ndaftar\nstatistik\nkeluar\n' | cargo run
```
Karena input datang dari `printf`, teks perintahnya tidak tampil di layar, hanya jawabannya. Itu normal.

### Bonus
- **Simpan ke file.** Saat keluar, simpan semua todo ke `todo.txt` dengan `std::fs::write`, satu todo per baris, misalnya `1|false|Beli susu di warung`. Saat program mulai, baca kembali dengan `std::fs::read_to_string`. Kalau file belum ada, mulai dengan daftar kosong (jangan panic!). Pesan `Sampai jumpa! N todo tersimpan` sekarang benar-benar bermakna.
- **Undo.** Tambahkan perintah `undo` yang membatalkan aksi terakhir (`tambah`, `selesai`, atau `hapus`). Simpan aksi-aksi terakhir di `VecDeque` (Day 12), maksimal 10 aksi: kalau sudah 10, buang yang paling lama dengan `pop_front`. Pikirkan: informasi apa yang perlu disimpan supaya `hapus` bisa dibatalkan?
- **Perintah `cari <kata>`** yang menampilkan todo yang judulnya mengandung kata tersebut (tanpa membedakan huruf besar kecil), memakai `filter` dan closure.

---

🎉 **Selamat, 2 minggu selesai!** Kamu sudah berangkat dari "apa itu program?" sampai bisa membangun program CLI utuh yang terbagi ke beberapa module, punya error sendiri, dites otomatis, dan memakai smart pointer. Itu perjalanan yang sangat jauh untuk 14 hari. Konsep yang paling sulit di Rust (ownership, borrowing, lifetime, trait, smart pointer) sudah kamu lewati semua. Mulai minggu depan, kamu akan memakai semua fondasi ini untuk hal yang lebih seru: mengambil data dari internet dan membangun REST API sungguhan. Istirahat sebentar, kamu layak mendapatkannya. 🦀

⬅️ **Sebelumnya: [Day 13: Error Handling, Lifetime & Macro](../D13-Error-Lifetime-Macro/README.md)**

➡️ **Selanjutnya: [Minggu 3: Menuju REST API](../ROADMAP.md)**
