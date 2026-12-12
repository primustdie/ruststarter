# 🦀 Day 03: Function, Recursion & Testing

> **Target hari ini:** bisa memecah program menjadi function yang rapi, memahami recursion, menulis unit test, memakai crate eksternal pertama (`rand`), lalu menyelesaikan **Boss Fase 1: Tebak Angka**.

## Persiapan

Folder ini sudah berisi `README.md`, jadi pakai `cargo init` (bukan `cargo new`):
```bash
cd D03-Function
cargo init --vcs none
```

## Daftar Isi
1. [Function](#1-function)
2. [Recursion](#2-recursion)
3. [Overflow & Option (lanjutan kasus factorial)](#3-overflow--option-lanjutan-kasus-factorial)
   - [3b. Studi Kasus: Factorial `i32` yang Aman dari Overflow](#3b-studi-kasus-factorial-i32-yang-aman-dari-overflow)
4. [Unit Testing](#4-unit-testing)
   - [4b. Kenapa Muncul Warning `function is never used`?](#4b-kenapa-muncul-warning-function-is-never-used)
5. [Crate Eksternal: `rand`](#5-crate-eksternal-rand)
6. [Error yang Sering Muncul](#6-error-yang-sering-muncul)
7. [Rangkuman](#7-rangkuman)
8. [Challenge](#8-challenge)

---

## 1. Function

### Definisi
**Function** adalah blok kode bernama yang bisa dipanggil berulang kali. Function membuat program:
- **Tidak berulang** (*DRY: Don't Repeat Yourself*)
- **Mudah dibaca**, karena nama function menjelaskan apa yang dikerjakan
- **Mudah diuji**, karena tiap function bisa dites sendiri-sendiri

### 1.1 Anatomi function
```rust
fn hitung_luas(panjang: f64, lebar: f64) -> f64 {
    panjang * lebar
}
```

| Bagian | Arti |
|---|---|
| `fn` | Kata kunci untuk membuat function |
| `hitung_luas` | Nama function, ditulis `snake_case` |
| `(panjang: f64, lebar: f64)` | **Parameter**, tipenya **wajib** ditulis |
| `-> f64` | **Tipe return** (hasil function) |
| `panjang * lebar` | Baris terakhir **tanpa `;`** menjadi nilai return |

### 1.2 Jenis-jenis function

**Tanpa parameter, tanpa return**
```rust
fn sapa() {
    println!("Halo!");
}
```

**Dengan parameter, tanpa return**
```rust
fn sapa_nama(nama: &str, umur: u32) {
    println!("Halo {nama}, umur {umur}");
}
```

**Dengan parameter dan return**
```rust
fn kuadrat(x: i32) -> i32 {
    x * x
}
```

### 1.3 Parameter

| Aturan | Contoh |
|---|---|
| Tipe **wajib** ditulis | `fn f(x: i32)` ✅, `fn f(x)` ❌ |
| Dipisah koma | `fn f(a: i32, b: &str, c: bool)` |
| Parameter juga immutable secara default | Pakai `mut` kalau mau diubah di dalam function |
| Tidak ada nilai default (lihat [1.9](#19-default-parameter-tidak-ada-di-rust)) | `fn f(x: i32 = 5)` ❌ |
| Tidak ada overloading (nama sama, parameter berbeda) | Pakai nama berbeda: `luas_persegi`, `luas_lingkaran` |

```rust
fn tambah_satu(mut a: i32) -> i32 {
    a += 1;          // boleh karena parameternya `mut`
    a
}
// tambah_satu(5) → 6
```

> 💡 **Parameter vs argumen:** *parameter* adalah variabel di definisi function (`x` di `fn kuadrat(x: i32)`), sedangkan *argumen* adalah nilai yang dikirim saat memanggil (`4` di `kuadrat(4)`).

> 💡 Untuk parameter teks, pakai **`&str`**, bukan `String`, supaya function bisa menerima keduanya (lihat README Day 01).

### 1.4 Return

**a. Expression di baris terakhir (cara utama)**
```rust
fn kuadrat(x: i32) -> i32 {
    x * x            // ✅ tanpa `;`
}
```

**b. `return` untuk keluar lebih awal (early return)**
```rust
fn cek_umur(umur: i32) -> &'static str {
    if umur < 0 {
        return "tidak valid";    // langsung keluar dari function
    }
    if umur >= 17 { "dewasa" } else { "anak" }
}
```
> 💡 Pakai `return` hanya untuk keluar **lebih awal**. Di baris terakhir cukup tulis nilainya. `cargo clippy` akan memberi peringatan `needless_return` kalau `return` dipakai di baris terakhir.

**c. Tanpa return → `()` (unit)**
```rust
fn sapa() { }            // sama dengan: fn sapa() -> () { }
let x = sapa();          // x = ()
```
Tidak perlu menulis `-> ()`, karena clippy akan memberi peringatan `unused_unit`.

**d. Return beberapa nilai sekaligus (multiple return value)**

Rust **tidak punya** sintaks khusus seperti `return a, b` di Go atau Python. Caranya adalah membungkus beberapa nilai dalam **satu tuple**, lalu membongkarnya saat function dipanggil.

*Cara 1: Tuple ⭐ paling umum*
```rust
fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b { (a, b) } else { (b, a) }
}

let (kecil, besar) = min_max(9, 3);   // kecil = 3, besar = 9
```

Tipe nilainya **boleh berbeda**:
```rust
fn info_user() -> (&'static str, u32, bool) {
    ("Apriana", 23, true)
}

let (nama, umur, aktif) = info_user();
```

Cara mengambil hasilnya:
```rust
let hasil = min_max(9, 3);
println!("{} {}", hasil.0, hasil.1);   // akses dengan index

let (kecil, besar) = min_max(9, 3);    // bongkar ke beberapa variabel (destructuring)
let (kecil, _) = min_max(9, 3);        // abaikan salah satu nilai dengan _
```

Contoh dari standard library:
```rust
let (kiri, kanan) = [1, 2, 3, 4].split_at(2);                 // ([1, 2], [3, 4])
let (hasil, overflow) = 255_u8.overflowing_add(1);            // (0, true)
let (key, value) = "nama=Apriana".split_once('=').unwrap();   // ("nama", "Apriana")
```

*Cara 2: Struct (kalau nilainya banyak)*

Kalau nilainya lebih dari 3, tuple jadi membingungkan, karena `hasil.3` tidak menjelaskan isinya apa. Pakai **struct** supaya setiap nilai punya nama (materi Fase 3):
```rust
struct Statistik {
    total: i32,
    rata_rata: f64,
    tertinggi: i32,
    terendah: i32,
}

fn hitung(nilai: &[i32]) -> Statistik {
    // ...
}

let s = hitung(&[78, 92, 65]);
println!("{}", s.rata_rata);   // lebih jelas daripada s.1
```

*Cara 3: Digabung dengan `Option` / `Result` (kalau bisa gagal)*
```rust
fn bagi_sisa(a: i32, b: i32) -> Option<(i32, i32)> {
    if b == 0 {
        return None;
    }
    Some((a / b, a % b))   // (hasil bagi, sisa)
}

match bagi_sisa(17, 5) {
    Some((hasil, sisa)) => println!("{hasil} sisa {sisa}"),   // 3 sisa 2
    None => println!("❌ tidak bisa dibagi nol"),
}
```

Perbandingan dengan bahasa lain:
| Bahasa | Cara |
|---|---|
| Go | `func f() (int, int) { return 1, 2 }` |
| Python | `def f(): return 1, 2` (sebenarnya juga tuple) |
| JavaScript | `return [1, 2]` atau `return { a, b }` |
| **Rust** | `fn f() -> (i32, i32) { (1, 2) }` |

Kapan pakai yang mana:
| Kebutuhan | Pakai |
|---|---|
| 2–3 nilai yang artinya jelas (min/max, x/y, key/value) | Tuple |
| Lebih dari 3 nilai, atau artinya tidak jelas | Struct |
| Hasilnya bisa gagal | `Option<(A, B)>` atau `Result<(A, B), E>` |

**e. Return yang mungkin gagal dengan `Option`**
```rust
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        return None;       // tidak ada hasil
    }
    Some(a / b)            // ada hasil
}
// bagi(10, 2) → Some(5)
// bagi(1, 0)  → None
```
Detail `Option` ada di bagian 3.

**f. Return teks hasil format: pakai `format!`**
```rust
fn hello_return(first_name: &str, last_name: &str) -> String {
    "Hello {first_name} {last_name}".to_string()   // ⚠️ hasilnya teks apa adanya
}
```
Function di atas mengembalikan `Hello {first_name} {last_name}` persis seperti diketik, dan compiler memberi warning `unused variable` untuk kedua parameter:
```
help: string interpolation only works in `format!` invocations
```
Perbaikannya:
```rust
fn hello_return(first_name: &str, last_name: &str) -> String {
    format!("Hello {first_name} {last_name}")      // ✅ "Hello Komang Apriana"
}
```

> 💡 `{nama}` hanya diganti dengan isi variabel di dalam **macro format** (`println!`, `format!`, `print!`, `panic!`). `format!` sudah menghasilkan `String`, jadi tidak perlu `.to_string()` lagi.

### 1.5 Function memanggil function lain
```rust
fn luas_persegi(sisi: f64) -> f64 {
    sisi * sisi
}

fn total_luas(a: f64, b: f64) -> f64 {
    luas_persegi(a) + luas_persegi(b)
}
// total_luas(2.0, 3.0) → 13.0
```
- Urutan penulisan **bebas**. Function boleh memanggil function yang ditulis di bawahnya
- Function **boleh** dibuat di dalam function lain, tapi hanya bisa dipakai di dalamnya

### 1.6 Function di file terpisah (ulangan)
```rust
// src/math.rs
pub fn kuadrat(x: i32) -> i32 { x * x }   // `pub` agar bisa dipakai dari luar

// src/main.rs
mod math;                                  // daftarkan file
use math::kuadrat;                         // opsional, supaya lebih singkat

fn main() {
    println!("{}", kuadrat(4));
}
```

### 1.7 Doc comment
Dokumentasikan function dengan `///`. Isinya akan muncul saat function di-hover di VS Code.
```rust
/// Menghitung luas persegi panjang.
///
/// # Contoh
/// ```
/// let l = hitung_luas(2.0, 3.0); // 6.0
/// ```
fn hitung_luas(panjang: f64, lebar: f64) -> f64 {
    panjang * lebar
}
```

### 1.8 Tips menulis function yang baik
| Tips | Contoh |
|---|---|
| Nama berupa **kata kerja** yang jelas | `hitung_total`, `is_prima`, `cari_terbesar` |
| Function yang menghasilkan `bool` diawali `is_` / `has_` / `can_` | `is_genap(n)`, `has_akses(user)` |
| Satu function = **satu tugas** | Pisahkan "baca input", "hitung", dan "tampilkan" |
| Function sebaiknya pendek | Kalau lebih dari ±30 baris, pertimbangkan untuk dipecah |
| Pisahkan logika dari input/output | `fn c_ke_f(c: f64) -> f64` lebih mudah dites daripada function yang langsung `println!` |

### 1.9 Default Parameter (tidak ada di Rust)

Rust **tidak punya** default parameter, dan juga **tidak punya `null`**. Jumlah argumen saat memanggil function harus selalu lengkap.

```rust
fn sapa(nama: &str = "Tamu") { }   // ❌ error: parameter defaults are not supported
sapa();                             // ❌ argumen tidak boleh dihilangkan
```

Ada 3 cara penggantinya:

#### Cara 1: `Option` + `unwrap_or` ⭐ paling umum
Parameter dibuat bertipe `Option<T>`, yang bisa diisi `Some(nilai)` atau `None` (pengganti `null`).
```rust
fn sapa(nama: Option<&str>) {
    let nama = nama.unwrap_or("Tamu");   // kalau None, pakai "Tamu"
    println!("Halo, {nama}!");
}

sapa(Some("Apriana"));   // Halo, Apriana!
sapa(None);              // Halo, Tamu!
```

```rust
fn pangkat(basis: i32, eksponen: Option<u32>) -> i32 {
    basis.pow(eksponen.unwrap_or(2))     // default: kuadrat
}

pangkat(3, None);      // 9
pangkat(3, Some(3));   // 27
```

> ⚠️ Pemanggil **tetap harus menulis** `Some(...)` atau `None`. Argumen tidak bisa dihilangkan.

**Method untuk mengisi nilai default:**
| Method | Kalau `None` | Contoh |
|---|---|---|
| `unwrap_or(nilai)` | Pakai `nilai` | `x.unwrap_or(2)` |
| `unwrap_or_default()` | Pakai nilai default tipenya (`0`, `""`, `false`) | `x.unwrap_or_default()` → `0` |
| `unwrap_or_else(\|\| ...)` | Jalankan function, dan **hanya** saat `None` | `x.unwrap_or_else(hitung_mahal)` |

> 💡 Pakai `unwrap_or_else` kalau nilai default-nya **mahal dihitung** (membaca file, database, dsb.). Kalau isinya `Some`, function-nya tidak dijalankan sama sekali.

Bisa juga ditangani dengan `match` atau `if let`:
```rust
fn sapa(nama: Option<&str>) {
    match nama {
        Some(n) => println!("Halo, {n}!"),
        None => println!("Halo, Tamu!"),
    }
}
```

#### Cara 2: Buat dua function
Pola ini sering dipakai di standard library (`Vec::new()` dan `Vec::with_capacity(n)`, `String::new()` dan `String::from(...)`):
```rust
fn sapa() {
    sapa_dengan("Tamu");          // versi default
}

fn sapa_dengan(nama: &str) {
    println!("Halo, {nama}!");
}

sapa();                  // Halo, Tamu!
sapa_dengan("Ana");      // Halo, Ana!
```

#### Cara 3: Struct + `Default` (untuk banyak parameter opsional)
Kumpulkan parameter dalam satu struct. Materi struct ada di Fase 3, ini sekadar gambaran:
```rust
#[derive(Debug)]
struct Opsi {
    nama: String,
    umur: u32,
    aktif: bool,
}

impl Default for Opsi {
    fn default() -> Self {
        Opsi { nama: "Tamu".into(), umur: 0, aktif: true }
    }
}

fn daftar(o: Opsi) {
    println!("{o:?}");
}

// Isi sebagian saja, sisanya pakai default
daftar(Opsi { nama: "Apriana".into(), ..Default::default() });
// Opsi { nama: "Apriana", umur: 0, aktif: true }
```

#### Kenapa Rust tidak punya `null` dan default parameter?
| Bahasa lain | Masalah | Rust |
|---|---|---|
| `null` bisa masuk ke mana saja | Error `null pointer` / `undefined` baru ketahuan **saat program jalan** | `Option` memaksa kasus `None` ditangani, dan **compiler** yang mengecek |
| Default parameter | Pemanggil tidak sadar ada nilai tersembunyi | Semua argumen terlihat jelas saat function dipanggil |

Kalau tipenya `&str`, nilainya **pasti ada**. Kalau `Option<&str>`, nilainya **mungkin kosong**, dan compiler tidak membiarkanmu memakai isinya sebelum `None` ditangani.

#### Ringkasan
| Kebutuhan | Cara |
|---|---|
| 1 parameter opsional | `Option<T>` + `unwrap_or(default)` |
| Default dari nilai bawaan tipe | `unwrap_or_default()` |
| Default yang mahal dihitung | `unwrap_or_else(\|\| ...)` |
| Versi tanpa argumen | Dua function: `sapa()` dan `sapa_dengan(nama)` |
| Banyak parameter opsional | Struct + `Default` + `..Default::default()` |

### 1.10 Pass by Value vs Pass by Reference

Ada 3 cara mengirim data ke function:

| Cara | Parameter | Saat memanggil | Function bisa mengubah data asli? |
|---|---|---|---|
| **By value** (salin / pindahkan) | `x: i32` | `f(a)` | ❌ Yang diubah hanya salinannya |
| **By reference** (pinjam, hanya baca) | `x: &i32` | `f(&a)` | ❌ |
| **By mutable reference** (pinjam, boleh ubah) | `x: &mut i32` | `f(&mut a)` | ✅ |

#### a. By value: function menerima salinan
```rust
fn tambah_value(mut x: i32) -> i32 {
    x += 1;          // yang berubah hanya salinan di dalam function
    x
}

let a = 5;
let b = tambah_value(a);
println!("a={a} b={b}");   // a=5 b=6 → `a` tidak berubah
```

#### b. By reference (`&`): hanya meminjam untuk dibaca
```rust
fn tampilkan(x: &i32) {
    println!("lihat {x}");
}

fn panjang(s: &str) -> usize {
    s.len()
}

let a = 5;
tampilkan(&a);              // pinjamkan `a`

let s = String::from("halo");
println!("{}", panjang(&s));   // 4, dan `s` masih bisa dipakai setelahnya
```
Mengubah data lewat `&` akan error:
```rust
fn salah(x: &i32) {
    *x += 1;   // ❌ error[E0594]: cannot assign to `*x`, which is behind a `&` reference
}
```

#### c. By mutable reference (`&mut`): meminjam dan boleh mengubah
```rust
fn tambah_ref(x: &mut i32) {
    *x += 1;            // * = "ubah nilai yang ditunjuk"
}

fn tambah_kata(s: &mut String) {
    s.push_str(" dunia");
}

let mut c = 5;          // variabelnya juga harus `mut`
tambah_ref(&mut c);
println!("{c}");        // 6 → data asli berubah

let mut t = String::from("halo");
tambah_kata(&mut t);
println!("{t}");        // halo dunia
```

**Tiga syarat `&mut`:**
1. Parameter bertipe `&mut T`
2. Variabel aslinya dibuat dengan `let mut`
3. Saat memanggil, tulis `&mut variabel`

> 💡 Ini alasan `io::stdin().read_line(&mut input)` memakai `&mut`: function `read_line` perlu **mengisi** String milikmu.

> 💡 Simbol `*` (dereference) diperlukan untuk angka (`*x += 1`). Untuk method seperti `s.push_str()`, Rust menambahkan `*` secara otomatis.

**Kapan pakai yang mana:**
| Kebutuhan | Pakai |
|---|---|
| Angka, bool, char (tipe kecil) | By value: `x: i32` |
| Membaca teks | `&str` |
| Membaca array atau Vec | `&[T]` |
| Mengubah data milik pemanggil | `&mut T` |
| Function perlu memiliki datanya (menyimpan, mengembalikan) | By value: `s: String` |

Kenapa `String` yang dikirim by value tidak bisa dipakai lagi setelahnya? Itu dibahas di **Day 4: Ownership**.

### 1.11 Scope & Shadowing di Function

**Variabel di dalam function hanya hidup di dalam function itu:**
```rust
fn hitung() {
    let hasil = 10;
}

fn main() {
    hitung();
    // println!("{hasil}");   // ❌ cannot find value `hasil` in this scope
}
```
Untuk mengirim nilai keluar, gunakan **return**.

**Function biasa tidak bisa memakai variabel di luarnya** (kecuali `const` atau `static`):
```rust
fn main() {
    let bonus = 10;
    fn hitung() -> i32 {
        bonus      // ❌ error[E0434]: can't capture dynamic environment in a fn item
    }
}
```
Kalau butuh "menangkap" variabel di sekitarnya, pakai **closure** (bagian 1.13).

**Parameter boleh di-shadow:**
```rust
fn sapa(nama: &str) -> String {
    let nama = nama.trim();          // shadowing: nama baru, isinya sudah di-trim
    format!("Halo {nama}")
}
// sapa("  Apriana  ") → "Halo Apriana"
```

### 1.12 Function sebagai Nilai (Function Pointer)

Di Rust, function juga bisa **disimpan di variabel** dan **dikirim ke function lain**. Tipenya ditulis `fn(parameter) -> return`.

```rust
fn kuadrat(x: i32) -> i32 { x * x }
fn kali_dua(x: i32) -> i32 { x * 2 }

// Simpan function di variabel (tanpa tanda kurung!)
let f: fn(i32) -> i32 = kuadrat;
println!("{}", f(4));                 // 16

// Kirim function sebagai parameter
fn terapkan(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

terapkan(kuadrat, 3);    // 9
terapkan(kali_dua, 3);   // 6
```

**Function yang mengembalikan function:**
```rust
fn pilih_operasi(op: char) -> fn(i32, i32) -> i32 {
    fn tambah(a: i32, b: i32) -> i32 { a + b }
    fn kurang(a: i32, b: i32) -> i32 { a - b }

    match op {
        '-' => kurang,
        _ => tambah,
    }
}

pilih_operasi('+')(5, 3);   // 8
pilih_operasi('-')(5, 3);   // 2
```

> ⚠️ `kuadrat` (tanpa kurung) adalah **function-nya**. `kuadrat(4)` (dengan kurung) adalah **hasil memanggilnya**.

> 💡 Ini bisa dipakai untuk Boss Menu Kalkulator Day 2: setiap pilihan menu dipetakan ke function operasinya.

### 1.13 Closure (sekilas)

**Closure** adalah function kecil **tanpa nama** yang ditulis dengan `|parameter| ekspresi`. Kamu sudah sering melihatnya: `.map(|x| x * 2)` dan `.unwrap_or_else(|| ...)`.

```rust
let kali2 = |x: i32| x * 2;          // 1 parameter
let tambah = |a, b| a + b;           // tipe boleh tidak ditulis (ditebak compiler)
let sapa = || println!("hai");       // tanpa parameter
let banyak = |x: i32| {              // isi banyak baris → pakai { }
    let y = x * 2;
    y + 1
};

kali2(4);        // 8
tambah(2, 3);    // 5
sapa();          // hai
banyak(3);       // 7
```

#### Function vs closure
| | `fn` | Closure |
|---|---|---|
| Penulisan | `fn kali2(x: i32) -> i32 { x * 2 }` | `\|x\| x * 2` |
| Punya nama | ✅ Wajib | ❌ (bisa disimpan di variabel) |
| Tipe parameter & return | Wajib ditulis | Boleh ditebak compiler |
| Bisa memakai variabel di sekitarnya | ❌ | ✅ **Bisa menangkap** |

#### Kelebihan utama: menangkap variabel di sekitarnya
```rust
let bonus = 10;
let tambah_bonus = |n: i32| n + bonus;   // `bonus` diambil dari luar closure
tambah_bonus(5);                          // 15
```

Closure juga bisa mengubah variabel di luarnya (closure-nya harus `mut`):
```rust
let mut counter = 0;
let mut naik = || counter += 1;
naik();
naik();
println!("{counter}");   // 2
```

#### Closure sebagai argumen
```rust
terapkan(|x| x + 100, 1);   // 101, closure tanpa tangkapan bisa dipakai sebagai `fn`

let v: Vec<i32> = vec![1, 2, 3].into_iter().map(|x| x * 10).collect();   // [10, 20, 30]
```

Detail closure (`Fn`, `FnMut`, `FnOnce`, `move`) dibahas di Fase 4.

### 1.14 Function yang Tidak Pernah Return (`-> !`)

Tipe **`!`** (*never*) berarti function itu **tidak pernah selesai secara normal**. Programnya berhenti (panic atau exit) atau mengulang selamanya.

```rust
fn gagal(pesan: &str) -> ! {
    panic!("{pesan}");
}

fn cek(n: i32) -> i32 {
    if n >= 0 {
        n
    } else {
        gagal("angka negatif")   // ✅ `!` bisa dipakai di tempat tipe apa pun
    }
}
```

**Contoh yang bertipe `!`:**
| Kode | Keterangan |
|---|---|
| `panic!("...")` | Hentikan program dengan error |
| `std::process::exit(1)` | Keluar dari program dengan kode tertentu |
| `loop { }` tanpa `break` | Mengulang selamanya (misalnya server) |
| `todo!()` | Penanda "belum dikerjakan". Kode bisa di-compile, tapi panic saat dijalankan |
| `unimplemented!()` | Mirip `todo!()` |
| `unreachable!()` | Penanda "seharusnya tidak pernah sampai sini" |

> 💡 `todo!()` sangat berguna saat menulis kerangka program:
> ```rust
> fn hitung_pajak(gaji: f64) -> f64 {
>     todo!()   // bisa di-compile, tapi panic kalau dipanggil
> }
> ```

### 1.15 `main()` yang Mengembalikan `Result`

Operator `?` hanya bisa dipakai di function yang mengembalikan `Result` atau `Option`. Secara default, `main()` mengembalikan `()`:
```rust
fn main() {
    let n: i32 = "42".parse()?;
    // ❌ error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option`
}
```

Supaya bisa memakai `?`, ubah tipe return `main`:
```rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "42".parse()?;    // ✅ kalau gagal, main berhenti dan menampilkan error
    println!("{n}");
    Ok(())                          // wajib di akhir: tandanya "sukses"
}
```

Kalau `?` menemukan error, program berhenti dengan pesan dan **exit code 1**:
```
Error: ParseIntError { kind: InvalidDigit }
```

| Bagian | Arti |
|---|---|
| `Result<(), ...>` | Sukses tanpa nilai (`()`), atau gagal dengan error |
| `Box<dyn Error>` | "Error jenis apa pun" (detailnya di Fase 3–4) |
| `Ok(())` | Penanda program selesai dengan sukses |

> ⚠️ Untuk program interaktif yang meminta input ulang, `match` tetap lebih baik. `?` langsung **menghentikan** program, tidak memberi kesempatan mencoba lagi.

### 1.16 `const fn`

**`const fn`** adalah function yang bisa dijalankan **saat compile**, sehingga hasilnya bisa dipakai untuk mengisi `const`:
```rust
const fn kuadrat(x: u32) -> u32 {
    x * x
}

const LUAS: u32 = kuadrat(12);   // dihitung saat compile → 144
```
- Function biasa **tidak bisa** dipakai untuk mengisi `const`
- `const fn` juga tetap bisa dipanggil seperti function biasa saat program berjalan
- Isinya terbatas, misalnya tidak bisa membaca input atau memakai `println!`

---

## 2. Recursion

### Definisi
**Recursion** adalah function yang **memanggil dirinya sendiri** untuk menyelesaikan versi masalah yang lebih kecil.

### 2.1 Dua bagian wajib
| Bagian | Fungsi | Kalau tidak ada |
|---|---|---|
| **Base case** | Kondisi **berhenti** | Recursion tidak pernah berhenti → **stack overflow** |
| **Recursive case** | Panggil diri sendiri dengan masalah yang **lebih kecil** | Bukan recursion |

```rust
fn hitung_mundur(n: u32) {
    if n == 0 {                  // ← base case
        println!("🚀");
        return;
    }
    print!("{n} ");
    hitung_mundur(n - 1);        // ← recursive case (n makin kecil)
}
// hitung_mundur(3) → 3 2 1 🚀
```

### 2.2 Cara kerja: call stack
```rust
fn factorial(n: u64) -> u64 {
    if n <= 1 { 1 } else { n * factorial(n - 1) }
}
```

`factorial(4)` dijalankan seperti ini:
```
factorial(4)
= 4 * factorial(3)
      = 3 * factorial(2)
            = 2 * factorial(1)
                  = 1              ← base case, mulai kembali ke atas
            = 2 * 1 = 2
      = 3 * 2 = 6
= 4 * 6 = 24
```
Setiap panggilan **ditumpuk** di memori bernama **call stack** sampai mencapai base case, lalu diselesaikan dari yang paling atas.

### 2.3 Contoh recursion klasik
```rust
// Factorial: 5! = 5 × 4 × 3 × 2 × 1 = 120
fn factorial(n: u64) -> u64 {
    if n <= 1 { 1 } else { n * factorial(n - 1) }
}

// Fibonacci: 0, 1, 1, 2, 3, 5, 8, 13, ...
fn fib(n: u32) -> u64 {
    if n < 2 { n as u64 } else { fib(n - 1) + fib(n - 2) }
}

// Jumlah digit: 1234 → 1 + 2 + 3 + 4 = 10
fn jumlah_digit(n: u32) -> u32 {
    if n < 10 { n } else { n % 10 + jumlah_digit(n / 10) }
}

// Pangkat: 2^10 = 1024
fn pangkat(basis: i64, eksponen: u32) -> i64 {
    if eksponen == 0 { 1 } else { basis * pangkat(basis, eksponen - 1) }
}
```

### 2.4 ⚠️ Bahaya: stack overflow
Kalau base case **lupa ditulis** atau **tidak pernah tercapai**:
```rust
fn tanpa_henti(n: u64) -> u64 {
    tanpa_henti(n + 1) + 1        // tidak ada base case!
}
```
- Compiler sudah memberi peringatan: `warning: function cannot return without recursing`
- Saat dijalankan, program crash:
  ```
  thread 'main' has overflowed its stack
  fatal runtime error: stack overflow, aborting
  ```

### 2.5 Recursion vs Loop
Semua recursion **bisa** ditulis ulang dengan loop:
```rust
// Factorial versi loop
fn factorial_loop(n: u64) -> u64 {
    let mut hasil = 1;
    for i in 2..=n {
        hasil *= i;
    }
    hasil
}

// Fibonacci versi loop
fn fib_loop(n: u32) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        let t = a + b;
        a = b;
        b = t;
    }
    a
}
```

**Hasil uji `fib(35)` (mode debug):**
| Versi | Waktu |
|---|---|
| Recursive | **±114 ms** |
| Loop | **±0,001 ms** |

Versi recursive jauh lebih lambat karena `fib(n)` memanggil `fib(n-1)` **dan** `fib(n-2)`, dan masing-masing memanggil dua lagi, sehingga angka yang sama dihitung **berkali-kali** (jumlah panggilannya bertambah eksponensial).

| | Recursion | Loop |
|---|---|---|
| Kode | Sering lebih singkat dan mirip rumus matematika | Bisa lebih panjang |
| Kecepatan | Bisa lambat (contohnya fibonacci) | Biasanya lebih cepat |
| Memori | Memakai call stack, bisa overflow | Hemat |
| Cocok untuk | Struktur bertingkat: folder, tree, menu bertingkat | Hitungan berulang biasa |

> 💡 Di Rust, **utamakan loop** untuk hitungan biasa. Pakai recursion kalau masalahnya memang bertingkat (tree, folder, parsing).

### 2.6 Memoization: membuat recursion jadi cepat

**Memoization** berarti **menyimpan hasil yang sudah pernah dihitung**, supaya tidak dihitung ulang. Masalah `fib` recursive tadi adalah angka yang sama dihitung berkali-kali:
```
fib(5)
├── fib(4)
│   ├── fib(3)  ← dihitung
│   │   ├── fib(2)
│   │   └── fib(1)
│   └── fib(2)
└── fib(3)      ← dihitung LAGI
    ├── fib(2)
    └── fib(1)
```

Solusinya, simpan hasil di `HashMap` (kamus kunci → nilai, materi Fase 3):
```rust
use std::collections::HashMap;

fn fib_memo(n: u64, memo: &mut HashMap<u64, u64>) -> u64 {
    if n < 2 {
        return n;                                  // base case
    }
    if let Some(&hasil) = memo.get(&n) {
        return hasil;                              // sudah pernah dihitung → langsung pakai
    }
    let hasil = fib_memo(n - 1, memo) + fib_memo(n - 2, memo);
    memo.insert(n, hasil);                         // simpan untuk nanti
    hasil
}

fn main() {
    let mut memo = HashMap::new();
    println!("{}", fib_memo(90, &mut memo));       // 2880067194370816120
}
```

**Hasil uji `fib(35)` (mode debug):**
| Versi | Waktu |
|---|---|
| Recursive biasa | **±110 ms** |
| Recursive + memoization | **±0,04 ms** |
| Loop | **±0,001 ms** |

Perhatikan bahwa `memo` dikirim sebagai **`&mut`** (bagian 1.10), karena function perlu **mengisi** HashMap milik pemanggil.

---

## 3. Overflow & Option (lanjutan kasus factorial)

### 3.1 Kenapa factorial(100) error?
```
thread 'factorial' panicked at src/main.rs:16:5:
attempt to multiply with overflow
```
Hasil 100! (158 digit) jauh melebihi batas tipe angka mana pun.

**Factorial terbesar yang muat di tiap tipe:**
| Tipe | Maksimum | Factorial terbesar |
|---|---|---|
| `u32` | ±4,29 miliar | **12!** = 479.001.600 |
| `u64` | ±1,8 × 10¹⁹ | **20!** = 2.432.902.008.176.640.000 |
| `u128` | ±3,4 × 10³⁸ | **34!** |

> Di mode debug (`cargo run`, `cargo test`), overflow menyebabkan **panic**. Di mode release (`--release`), angkanya diam-diam berputar ke awal dan hasilnya salah. Jangan mengandalkan perilaku release ini.

### 3.2 Sekilas `Option<T>`
`Option` dipakai untuk nilai yang **mungkin ada, mungkin tidak**. Ini pengganti `null` di bahasa lain.

| Nilai | Arti |
|---|---|
| `Some(nilai)` | Ada hasilnya |
| `None` | Tidak ada hasil |

### 3.3 Versi aman dengan `checked_mul`
```rust
fn factorial_aman(n: u64) -> Option<u64> {
    if n <= 1 {
        return Some(1);
    }
    n.checked_mul(factorial_aman(n - 1)?)
}
// factorial_aman(20) → Some(2432902008176640000)
// factorial_aman(21) → None
```
- `checked_mul` menghasilkan `None` kalau overflow, bukan panic
- `?` artinya: "kalau hasilnya `None`, langsung return `None`. Kalau `Some(x)`, ambil `x`-nya"

### 3.4 Membaca isi `Option`
```rust
match factorial_aman(21) {
    Some(hasil) => println!("Hasil: {hasil}"),
    None => println!("❌ Terlalu besar"),
}

if let Some(hasil) = factorial_aman(5) {
    println!("{hasil}");
}

let hasil = factorial_aman(5).unwrap_or(0);   // pakai 0 kalau None
```
`Option` dibahas lengkap di Fase 3.

---

## 3b. Studi Kasus: Factorial `i32` yang Aman dari Overflow

Batas `i32` adalah **2.147.483.647**, jadi factorial terbesar yang muat adalah **12!** (479.001.600). Mulai 13! sudah overflow. Caranya: ganti `*` dengan **`checked_mul()`**, dan ubah tipe return menjadi **`Option<i32>`**.

```rust
fn factorial(val: i32) -> Option<i32> {
    if val <= 1 {
        return Some(1);
    }
    let sebelumnya = factorial(val - 1)?;   // kalau None, langsung return None
    val.checked_mul(sebelumnya)             // None kalau overflow
}
```

| Bagian | Arti |
|---|---|
| `-> Option<i32>` | Hasilnya mungkin ada (`Some`), mungkin tidak (`None`) |
| `Some(1)` | Base case dibungkus `Some` |
| `?` | Kalau `factorial(val - 1)` hasilnya `None`, langsung return `None`. Kalau `Some(x)`, ambil `x`-nya |
| `checked_mul` | Perkalian yang mengecek overflow |

**Versi tanpa `?` (logikanya sama):**
```rust
fn factorial(val: i32) -> Option<i32> {
    if val <= 1 {
        return Some(1);
    }
    match factorial(val - 1) {
        Some(sebelumnya) => val.checked_mul(sebelumnya),
        None => None,
    }
}
```

**Versi loop:**
```rust
fn factorial_loop(val: i32) -> Option<i32> {
    let mut hasil: i32 = 1;
    for i in 2..=val {
        hasil = hasil.checked_mul(i)?;   // berhenti dan return None begitu overflow
    }
    Some(hasil)
}
```

**Memakainya di `main()`:**
```rust
let value = number_input("Insert number to search fac result: ");
match factorial(value) {
    Some(result) => println!("{value} factorial is {result}"),
    None => println!("❌ {value}! terlalu besar untuk i32 (maksimal {})", i32::MAX),
}
```
```
0! = 1
5! = 120
12! = 479001600
❌ 13! terlalu besar untuk i32 (maksimal 2147483647)
```

> 💡 Latihan tambahan: `number_input` masih menerima angka negatif. Kalau user mengetik `-5`, hasilnya `Some(1)`, padahal factorial bilangan negatif tidak terdefinisi. Tambahkan pengecekannya.

---

## 4. Unit Testing

### Definisi
**Unit test** adalah kode yang mengecek apakah sebuah function menghasilkan nilai yang **benar**. Test dijalankan otomatis dengan `cargo test`.

### Kenapa perlu test?
- Tahu kode benar **tanpa** harus input manual berkali-kali
- Kalau suatu saat kode diubah dan ada yang rusak, test langsung gagal
- Wajib di challenge Fase 3 dan seterusnya

### 4.1 Struktur standar
Tulis di **file yang sama** dengan function yang dites, di bagian paling bawah:
```rust
fn kuadrat(x: i32) -> i32 {
    x * x
}

#[cfg(test)]               // modul ini hanya di-compile saat `cargo test`
mod tests {
    use super::*;          // ambil semua function dari file di atasnya

    #[test]                // tandai sebagai test
    fn test_kuadrat() {
        assert_eq!(kuadrat(3), 9);
        assert_eq!(kuadrat(-2), 4);
        assert_eq!(kuadrat(0), 0);
    }
}
```

### 4.2 Macro assert
| Macro | Lulus jika | Contoh |
|---|---|---|
| `assert!(kondisi)` | Kondisi `true` | `assert!(is_prima(7));` |
| `assert_eq!(a, b)` | `a == b` | `assert_eq!(kuadrat(3), 9);` |
| `assert_ne!(a, b)` | `a != b` | `assert_ne!(kuadrat(3), 10);` |

Semua assert bisa diberi pesan tambahan:
```rust
assert!(kuadrat(2) > 0, "hasil kuadrat harus positif");
assert_eq!(factorial(5), 120, "5! seharusnya 120");
```

### 4.3 Atribut khusus
```rust
#[test]
#[should_panic]                         // lulus kalau function-nya PANIC
fn test_overflow() {
    factorial(25);                      // 25! overflow di u64 → panic → test lulus
}

#[test]
#[should_panic(expected = "divide by zero")]   // lulus kalau pesan panic-nya mengandung teks ini
fn test_bagi_nol() { /* ... */ }

#[test]
#[ignore]                               // dilewati, kecuali dijalankan khusus
fn test_lambat() {
    fib(45);
}
```

### 4.4 Perintah `cargo test`
| Perintah | Fungsi |
|---|---|
| `cargo test` | Jalankan semua test |
| `cargo test kuadrat` | Jalankan test yang namanya mengandung `kuadrat` |
| `cargo test -- --nocapture` | Tampilkan output `println!` di dalam test |
| `cargo test -- --ignored` | Jalankan test yang ditandai `#[ignore]` |

### 4.5 Membaca hasil test
**Semua lulus:**
```
running 4 tests
test tests::test_kuadrat ... ok
test tests::test_fact ... ok
test tests::test_overflow - should panic ... ok
test tests::lambat ... ignored

test result: ok. 3 passed; 0 failed; 1 ignored
```

**Ada yang gagal:**
```
---- tests::test_kuadrat stdout ----
assertion `left == right` failed
  left: 9       ← hasil function
 right: 10      ← nilai yang diharapkan
```

### 4.6 Tips menulis test
- Satu test = satu hal yang dicek, dengan nama jelas: `test_prima_angka_genap`
- Uji **kasus normal**, **kasus batas** (0, 1, angka maksimum), dan **kasus aneh** (negatif, kosong)
- Function yang berisi `println!` atau `read_line` **sulit dites**. Pisahkan logikanya ke function sendiri yang menerima parameter dan mengembalikan nilai

---

## 4b. Kenapa Muncul Warning `function is never used`?

Kasus: `say_goodbye` hanya dipanggil dari test, tapi warning `function say_goodbye is never used` tetap muncul.
```rust
fn main() {
    println!("Hello, world!");
}

#[test]
fn function() {
    say_goodbye("Komang", "Apriana");
}

fn say_goodbye(first_name: &str, last_name: &str) {
    println!("Hello, {first_name} {last_name}");
}
```

**Penyebab:** kode `#[test]` **tidak ikut di-compile** saat build biasa.

| Perintah | Kode `#[test]` ikut? | Siapa yang memanggil `say_goodbye`? |
|---|---|---|
| `cargo run`, `cargo build`, `cargo check` | ❌ Dibuang | Tidak ada → ⚠️ `never used` |
| `cargo test`, `cargo check --tests` | ✅ Ikut | `function()` → tidak ada warning |

Rust-analyzer di VS Code memakai mode biasa, jadi warning tetap terlihat di editor.

**Cara menghilangkan warning:**
1. **Panggil dari `main()`**, kalau function memang bagian dari program
2. **Pindahkan ke `#[cfg(test)] mod tests`** ⭐ kalau function hanya untuk test:
   ```rust
   #[cfg(test)]
   mod tests {
       fn say_goodbye(first_name: &str, last_name: &str) {
           println!("Hello, {first_name} {last_name}");
       }

       #[test]
       fn function() {
           say_goodbye("Komang", "Apriana");
       }
   }
   ```
3. **`#[allow(dead_code)]`** di atas function. Kurang disarankan, karena bisa menyembunyikan function yang benar-benar terlupa

> 💡 Test yang hanya memanggil `println!` akan **selalu lulus**, jadi tidak benar-benar mengecek apa pun. Buat function yang **mengembalikan nilai**, lalu cek dengan `assert_eq!`:
>
> ```rust
> fn greet(first_name: Option<&str>, last_name: &str) -> String {
>     format!("Hello {} {last_name}", first_name.unwrap_or("Komang"))
> }
>
> #[test]
> fn default_parameter() {
>     assert_eq!(greet(None, "Apriana"), "Hello Komang Apriana");
>     assert_eq!(greet(Some("Gede"), "Apriana"), "Hello Gede Apriana");
> }
> ```

> 📝 Hindari awalan `test_` untuk function biasa (misalnya `test_default_parameter`). Awalan itu biasanya dipakai untuk function test, jadi bisa membingungkan.

---

## 5. Crate Eksternal: `rand`

### 5.1 Definisi
| Istilah | Arti |
|---|---|
| **Crate** | Paket atau library Rust (seperti package di npm) |
| **[crates.io](https://crates.io)** | Tempat semua crate dipublikasikan |
| **[docs.rs](https://docs.rs)** | Dokumentasi otomatis setiap crate |
| **Dependency** | Crate yang dipakai oleh project kita |

Rust **tidak punya** fungsi angka acak bawaan di standard library, sehingga perlu crate `rand`.

### 5.2 Menambahkan crate
```bash
cargo add rand
```
`Cargo.toml` otomatis bertambah:
```toml
[dependencies]
rand = "0.10.4"
```

| File | Isi |
|---|---|
| `Cargo.toml` | Versi yang **diizinkan**. `"0.10.4"` berarti boleh `0.10.x` terbaru yang kompatibel |
| `Cargo.lock` | Versi **pasti** yang dipakai, supaya hasil build sama di komputer mana pun |

Crate di-download dan di-compile otomatis saat pertama kali `cargo build` atau `cargo run`.

### 5.3 Memakai `rand` (versi 0.10)
```rust
use rand::RngExt;   // wajib di-import untuk memakai rng.random_range()

fn main() {
    // Cara paling singkat
    let angka: i32 = rand::random_range(1..=100);   // 1 sampai 100
    let koin: bool = rand::random();                // true atau false

    // Dengan generator (lebih efisien kalau dipanggil berkali-kali)
    let mut rng = rand::rng();
    let dadu: u32 = rng.random_range(1..=6);        // 1 sampai 6
}
```

> ⚠️ **API crate bisa berubah antar versi.** Di `rand` 0.8, cara penulisannya `rand::thread_rng().gen_range(1..=100)`, sedangkan di 0.9 memakai trait `Rng`. Di 0.10, method `random_range` pada generator membutuhkan `use rand::RngExt;`. Kalau contoh di internet error, **cek versi** di `Cargo.toml` dan baca dokumentasi versi tersebut. Compiler biasanya juga memberi saran:
> ```
> help: trait `RngExt` which provides `random_range` is implemented but not in scope
>   1 + use rand::RngExt;
> ```

### 5.4 Membaca dokumentasi
```bash
cargo doc --open      # dokumentasi semua dependency, dibuka di browser
```
Atau buka `https://docs.rs/rand`.

---

## 6. Error yang Sering Muncul

| Error / Warning | Penyebab | Solusi |
|---|---|---|
| `expected type, found ...` di parameter | Tipe parameter tidak ditulis | `fn f(x: i32)` |
| `mismatched types: expected i32, found ()` | Ada `;` di baris terakhir function | Hapus `;` |
| `E0061: this function takes 2 arguments but 1 argument was supplied` | Jumlah argumen salah | Samakan dengan definisi function |
| `parameter defaults are not supported` | Menulis `fn f(x: i32 = 5)` | Pakai `Option<T>` + `unwrap_or` |
| `E0425: cannot find function` | Salah ketik nama, atau function ada di file lain tanpa `mod`/`use` | Cek nama, `mod`, `pub`, dan `use` |
| `E0603: function is private` | Lupa `pub` di file lain | Tambahkan `pub fn` |
| `function cannot return without recursing` | Recursion tanpa base case | Tambahkan base case |
| `stack overflow` (saat program jalan) | Recursion terlalu dalam | Cek base case, atau ganti dengan loop |
| `attempt to multiply with overflow` | Hasil melebihi batas tipe | Pakai tipe lebih besar atau `checked_mul` |
| `E0599: no method named random_range` | Trait `rand` belum di-import | `use rand::RngExt;` |
| `unneeded return statement` (clippy) | `return x;` di baris terakhir | Cukup `x` |
| `unneeded unit return type` (clippy) | `-> ()` | Hapus |
| `E0594: cannot assign to *x, which is behind a & reference` | Mengubah data lewat `&` | Ganti parameter menjadi `&mut` |
| `E0596: cannot borrow a as mutable` | Variabel asli tidak `mut` | `let mut a = ...` |
| `E0384: cannot assign to immutable argument` | Mengubah parameter by value tanpa `mut` | `fn f(mut x: i32)` |
| `E0368: += cannot be applied to type &mut i32` | Lupa `*` | `*x += 1` |
| `E0434: can't capture dynamic environment in a fn item` | Function di dalam function memakai variabel luar | Pakai closure |
| `E0277: the ? operator can only be used in a function that returns Result` | `?` di `main()` biasa | `fn main() -> Result<(), Box<dyn Error>>` |
| `function is never used` | Function tidak pernah dipanggil | Panggil di `main()`, atau hapus |

---

## 7. Rangkuman

- [ ] Function dibuat dengan `fn nama(param: Tipe) -> TipeReturn { }`
- [ ] Tipe parameter **wajib** ditulis, dan tidak ada nilai default maupun overloading
- [ ] Baris terakhir tanpa `;` menjadi nilai return
- [ ] `return` hanya untuk keluar lebih awal
- [ ] Tidak perlu menulis `-> ()`
- [ ] Return banyak nilai memakai tuple, return yang mungkin gagal memakai `Option`
- [ ] Tidak ada default parameter dan `null`. Penggantinya `Option<T>` + `unwrap_or`, dua function, atau struct + `Default`
- [ ] Kirim data by value (`x`), pinjam untuk dibaca (`&x`), atau pinjam untuk diubah (`&mut x`, dengan `*x` untuk angka)
- [ ] Function biasa tidak bisa memakai variabel di luarnya, closure bisa
- [ ] Function bisa disimpan di variabel dan dikirim sebagai parameter: `fn(i32) -> i32`
- [ ] Closure ditulis `|x| x * 2`
- [ ] `-> !` untuk function yang tidak pernah return (`panic!`, `exit`, `todo!()`)
- [ ] `fn main() -> Result<(), Box<dyn Error>>` supaya bisa memakai `?` di `main`
- [ ] `const fn` bisa dipakai untuk mengisi `const`
- [ ] Memoization menyimpan hasil yang sudah dihitung agar recursion cepat
- [ ] Parameter teks pakai `&str`
- [ ] Recursion wajib punya **base case**
- [ ] Recursion bisa lambat dan stack overflow, jadi utamakan loop untuk hitungan biasa
- [ ] `checked_*` menghasilkan `Option`, dan `?` meneruskan `None`
- [ ] Test ditulis di `#[cfg(test)] mod tests` + `use super::*;` + `#[test]`
- [ ] `assert!`, `assert_eq!`, `assert_ne!`, `#[should_panic]`, `#[ignore]`
- [ ] `cargo test -- --nocapture` untuk melihat `println!` di dalam test
- [ ] `cargo add nama_crate` untuk menambah dependency
- [ ] Kalau contoh kode crate error, cek versinya di `Cargo.toml`

---

## 8. Challenge

> Aturan Day 3: **setiap function logika wajib punya test**. Jalankan `cargo test`, `cargo clippy`, dan `cargo fmt` sebelum push.

### 🟢 1. Kumpulan Function Matematika
Buat di `src/math.rs`:
```rust
pub fn is_prima(n: u32) -> bool                  // 7 → true, 8 → false, 1 → false
pub fn fpb(a: u32, b: u32) -> u32                // fpb(12, 18) → 6
pub fn kpk(a: u32, b: u32) -> u32                // kpk(4, 6) → 12
pub fn jumlah_digit(n: u32) -> u32               // 1234 → 10
pub fn min_max(a: i32, b: i32, c: i32) -> (i32, i32)  // (5, -2, 9) → (-2, 9)
```
💡 Hint FPB: algoritma Euclid, `fpb(a, b) = fpb(b, a % b)` sampai `b == 0`. KPK: `a * b / fpb(a, b)`.

### 🟢 2. Recursion vs Loop
Buat versi **recursive** dan **loop** untuk:
- `factorial(n: u64) -> Option<u64>` (`None` kalau overflow)
- `fibonacci(n: u32) -> u64`
- `pangkat(basis: i64, eksponen: u32) -> i64`

Pastikan kedua versi menghasilkan nilai yang sama, dan cek dengan test.

**Eksperimen:** ukur waktu `fibonacci(40)` versi recursive dan versi loop:
```rust
let mulai = std::time::Instant::now();
let hasil = fibonacci(40);
println!("{hasil} dalam {:?}", mulai.elapsed());
```
Coba juga dengan `cargo run --release`. Apa bedanya?

### 🟡 3. Konverter Suhu
```
Masukkan suhu: 100
Satuan (C/F/K): C
100°C = 212°F = 373.15K
```
- Function konversi dipisah: `c_ke_f`, `f_ke_c`, `c_ke_k`, `k_ke_c`
- Input yang bukan angka atau satuan yang salah **tidak boleh** membuat crash
- Minimal **4 test** untuk function konversi

💡 Rumus: `F = C × 9/5 + 32`, `C = (F − 32) × 5/9`, `K = C + 273.15`

💡 Membandingkan `f64` di test sebaiknya pakai selisih kecil:
```rust
assert!((c_ke_f(37.0) - 98.6).abs() < 0.001);
```

### 🔴 Boss Fase 1: Tebak Angka
```
🎯 Tebak angka 1–100! Kamu punya 7 kesempatan.
Tebakan (sisa 7): 50
📉 Terlalu kecil!
Tebakan (sisa 6): abc
❌ Masukkan angka!
Tebakan (sisa 6): 75
📈 Terlalu besar!
Tebakan (sisa 5): 63
🎉 Benar! Angkanya 63, ditebak dalam 3 percobaan.
Main lagi? (y/n): n
👋 Terima kasih sudah bermain!
```

**Syarat wajib:**
- Angka acak 1–100 dengan crate `rand`
- Petunjuk terlalu besar atau terlalu kecil
- Maksimal **7 percobaan**, tampilkan sisanya. Kalau habis, tampilkan angka yang benar
- Input bukan angka **tidak** mengurangi kesempatan dan **tidak** membuat crash
- `Main lagi? (y/n)` memakai pola do while (`loop` + `break`)
- Kode dipecah menjadi beberapa function, misalnya `main`, `main_sekali`, `input`, `bandingkan`
- `bandingkan(tebakan, rahasia)` dites minimal 3 kasus

**Bonus:**
- ⭐ Tampilkan **skor terbaik** (percobaan paling sedikit) selama program berjalan
- ⭐⭐ Pilihan tingkat kesulitan:

| Level | Rentang | Kesempatan |
|---|---|---|
| Mudah | 1–50 | 10 |
| Normal | 1–100 | 7 |
| Sulit | 1–500 | 9 |

💡 Hint `bandingkan`: kembalikan `&'static str` seperti `"kecil"`, `"besar"`, `"benar"`, atau pakai `std::cmp::Ordering` dengan `tebakan.cmp(&rahasia)`:
```rust
use std::cmp::Ordering;

match tebakan.cmp(&rahasia) {
    Ordering::Less => println!("📉 Terlalu kecil!"),
    Ordering::Greater => println!("📈 Terlalu besar!"),
    Ordering::Equal => println!("🎉 Benar!"),
}
```

### ✍️ Mini Quiz
1. Apa beda parameter dan argumen?
2. Kenapa function ini error?
   ```rust
   fn dua() -> i32 {
       2;
   }
   ```
3. Apa yang terjadi kalau recursion tidak punya base case?
4. Kenapa `fib(40)` recursive jauh lebih lambat daripada versi loop?
5. Apa hasil `factorial_aman(21)` dengan tipe `u64`, dan kenapa?
6. Apa fungsi `use super::*;` di dalam `mod tests`?

**Jawaban:**
> 1. _..._
> 2. _..._
> 3. _..._
> 4. _..._
> 5. _..._
> 6. _..._
