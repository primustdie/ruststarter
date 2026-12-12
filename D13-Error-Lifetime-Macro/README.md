# 🦀 Day 13: Error Handling, Lifetime & Macro

> **Target hari ini:** kamu bisa menangani error dengan `Result` dan operator `?` tanpa membuat program crash, membuat tipe error sendiri, paham arti lifetime `'a` saat compiler memintanya, mengenal attribute `#[...]` dan `static`, lalu menulis macro pertamamu dengan `macro_rules!`.
>
> ⏱️ Perkiraan waktu: 6–7 jam. Ini hari yang **berat** 🔴, jadi sangat disarankan dipecah menjadi 2 hari: hari pertama bagian 1 (Error Handling), hari kedua bagian 2 sampai 5.

> 💡 Bagian 1 (Error Handling) adalah yang **paling penting** hari ini. Kamu akan memakainya setiap hari saat membuat REST API nanti. Lifetime dan macro cukup dipahami konsepnya dulu. Tidak apa-apa kalau belum lancar menulisnya sendiri.

## Daftar Isi
1. [Error Handling](#1-error-handling)
   - [1.1 Dua jenis error](#11-dua-jenis-error)
   - [1.2 panic: berhenti total](#12-panic-berhenti-total)
   - [1.3 Kapan panic itu tepat?](#13-kapan-panic-itu-tepat)
   - [1.4 Result: Ok atau Err](#14-result-ok-atau-err)
   - [1.5 Function yang mengembalikan Result](#15-function-yang-mengembalikan-result)
   - [1.6 Menangani Result dengan match](#16-menangani-result-dengan-match)
   - [1.7 Menangani Result dengan if let](#17-menangani-result-dengan-if-let)
   - [1.8 unwrap dan expect (beserta bahayanya)](#18-unwrap-dan-expect-beserta-bahayanya)
   - [1.9 unwrap_or dan unwrap_or_else](#19-unwrap_or-dan-unwrap_or_else)
   - [1.10 map_err dan map](#110-map_err-dan-map)
   - [1.11 Mengubah Result dan Option: ok dan ok_or](#111-mengubah-result-dan-option-ok-dan-ok_or)
   - [1.12 Operator tanda tanya](#112-operator-tanda-tanya)
   - [1.13 main yang mengembalikan Result](#113-main-yang-mengembalikan-result)
   - [1.14 Membuat tipe error sendiri](#114-membuat-tipe-error-sendiri)
   - [1.15 From: supaya tanda tanya mengubah error otomatis](#115-from-supaya-tanda-tanya-mengubah-error-otomatis)
   - [1.16 Box dyn Error: penampung semua jenis error](#116-box-dyn-error-penampung-semua-jenis-error)
   - [1.17 Error handling di dalam test](#117-error-handling-di-dalam-test)
   - [1.18 Panic atau Result? Tabel keputusan](#118-panic-atau-result-tabel-keputusan)
2. [Lifetime](#2-lifetime)
   - [2.1 Masalahnya: dangling reference](#21-masalahnya-dangling-reference)
   - [2.2 Borrow checker membandingkan umur](#22-borrow-checker-membandingkan-umur)
   - [2.3 Function yang mengembalikan reference](#23-function-yang-mengembalikan-reference)
   - [2.4 Arti sebenarnya dari 'a](#24-arti-sebenarnya-dari-a)
   - [2.5 Saat janjinya dilanggar](#25-saat-janjinya-dilanggar)
   - [2.6 Tidak bisa mengembalikan reference ke data lokal](#26-tidak-bisa-mengembalikan-reference-ke-data-lokal)
   - [2.7 Lifetime elision: kapan tidak perlu ditulis](#27-lifetime-elision-kapan-tidak-perlu-ditulis)
   - [2.8 Struct yang menyimpan reference](#28-struct-yang-menyimpan-reference)
   - [2.9 Lifetime 'static](#29-lifetime-static)
   - [2.10 Saran untuk pemula: pakai String saja](#210-saran-untuk-pemula-pakai-string-saja)
3. [Attributes](#3-attributes)
   - [3.1 Bentuk attribute](#31-bentuk-attribute)
   - [3.2 Outer dan inner attribute](#32-outer-dan-inner-attribute)
   - [3.3 Attribute yang sudah kamu kenal](#33-attribute-yang-sudah-kamu-kenal)
   - [3.4 Mengatur warning: allow, warn, deny](#34-mengatur-warning-allow-warn-deny)
   - [3.5 deprecated](#35-deprecated)
   - [3.6 must_use](#36-must_use)
   - [3.7 ignore untuk test](#37-ignore-untuk-test)
   - [3.8 cfg: kode khusus kondisi tertentu](#38-cfg-kode-khusus-kondisi-tertentu)
   - [3.9 inline](#39-inline)
   - [3.10 Doc comment juga attribute](#310-doc-comment-juga-attribute)
4. [Static](#4-static)
   - [4.1 Membuat static](#41-membuat-static)
   - [4.2 static vs const](#42-static-vs-const)
   - [4.3 Aturan static](#43-aturan-static)
   - [4.4 static mut dan kenapa dihindari](#44-static-mut-dan-kenapa-dihindari)
   - [4.5 Alternatif yang aman](#45-alternatif-yang-aman)
   - [4.6 Kapan memakai static?](#46-kapan-memakai-static)
5. [Macro](#5-macro)
   - [5.1 Macro vs function](#51-macro-vs-function)
   - [5.2 Macro bawaan yang sudah kamu pakai](#52-macro-bawaan-yang-sudah-kamu-pakai)
   - [5.3 Macro bawaan yang baru](#53-macro-bawaan-yang-baru)
   - [5.4 Macro pertamamu dengan macro_rules](#54-macro-pertamamu-dengan-macro_rules)
   - [5.5 Macro dengan argumen](#55-macro-dengan-argumen)
   - [5.6 Jenis-jenis fragment](#56-jenis-jenis-fragment)
   - [5.7 Beberapa aturan dalam satu macro](#57-beberapa-aturan-dalam-satu-macro)
   - [5.8 Pengulangan](#58-pengulangan)
   - [5.9 Macro yang membuat struct](#59-macro-yang-membuat-struct)
   - [5.10 Tempat menaruh macro dan macro_export](#510-tempat-menaruh-macro-dan-macro_export)
   - [5.11 Hygiene: macro tidak mengotori variabelmu](#511-hygiene-macro-tidak-mengotori-variabelmu)
   - [5.12 Melihat hasil macro dengan cargo expand](#512-melihat-hasil-macro-dengan-cargo-expand)
   - [5.13 Procedural macro (konsep saja)](#513-procedural-macro-konsep-saja)
6. [Rangkuman](#6-rangkuman)
7. [Challenge](#7-challenge)

---

## 1. Error Handling

### 🤔 Apa itu?
**Error handling** adalah cara program **menghadapi hal yang tidak berjalan sesuai rencana**: user mengetik huruf padahal diminta angka, file yang mau dibaca tidak ada, koneksi internet putus, dan sebagainya.

Analogi: kamu memesan ojek online.
- Kadang **driver tidak ketemu**. Itu hal biasa. Aplikasi tidak crash, tapi menampilkan pesan "Driver tidak ditemukan, coba lagi?". Ini error yang **bisa ditangani**.
- Kadang **server aplikasinya terbakar**. Tidak ada yang bisa dilakukan aplikasi selain berhenti. Ini error yang **tidak bisa ditangani**.

Program yang bagus membedakan dua hal ini. Rust bahkan **memaksamu** memikirkannya, sehingga program Rust jarang crash secara tiba-tiba.

### 1.1 Dua jenis error

| | Unrecoverable (tidak bisa dipulihkan) | Recoverable (bisa dipulihkan) |
|---|---|---|
| Alat di Rust | `panic!` | `Result<T, E>` |
| Yang terjadi | Program **langsung berhenti** | Function mengembalikan nilai "gagal", pemanggil yang memutuskan |
| Analogi | Server aplikasi ojek terbakar | Driver tidak ditemukan |
| Contoh | Index array di luar batas, bug di logika program | Input user salah, file tidak ada, angka tidak valid |
| Siapa yang salah? | Biasanya **programmer** (bug) | Biasanya **dunia luar** (user, file, jaringan) |

> 💡 Banyak bahasa lain memakai *exception* (`try`/`catch`). Rust **tidak punya exception**. Error di Rust adalah **nilai biasa** yang dikembalikan function, jadi tidak ada error yang "terbang" diam-diam tanpa kamu sadari.

### 1.2 panic: berhenti total
**Panic** adalah cara Rust berkata: "ada yang sangat salah, aku berhenti sekarang juga." Kamu sudah pernah melihatnya, misalnya saat overflow angka di Day 6.

Kamu bisa memicu panic sendiri dengan macro `panic!`:
```rust
fn main() {
    println!("Menyiapkan data...");
    panic!("Data konfigurasi rusak, program dihentikan");
}
```
Output:
```
Menyiapkan data...

thread 'main' (12345) panicked at src/main.rs:3:5:
Data konfigurasi rusak, program dihentikan
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
Angka dalam kurung `(12345)` adalah nomor thread. Angkanya akan berbeda di komputermu, abaikan saja.

Membaca pesannya:
| Bagian | Arti |
|---|---|
| `thread 'main'` | Panic terjadi di thread utama (program biasa hanya punya satu thread, yaitu `main`) |
| `src/main.rs:3:5` | File, baris 3, kolom 5. Di sinilah panic terjadi |
| `Data konfigurasi rusak, ...` | Pesan yang kamu tulis di `panic!` |
| `RUST_BACKTRACE=1` | Kalau dijalankan dengan `RUST_BACKTRACE=1 cargo run`, Rust menampilkan urutan function yang dipanggil sampai terjadi panic |

### Panic juga terjadi tanpa `panic!`
Beberapa operasi otomatis panic kalau ada yang salah. Contohnya mengambil isi `Vec` di posisi yang tidak ada:
```rust
fn main() {
    let nilai = vec![80, 90, 75];
    let indeks = 5;
    println!("Mulai");
    println!("{}", nilai[indeks]);
    println!("Baris ini tidak pernah dicetak");
}
```
Output:
```
Mulai

thread 'main' (12345) panicked at src/main.rs:5:25:
index out of bounds: the len is 3 but the index is 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
Baris terakhir **tidak pernah dicetak**, karena program sudah berhenti.

> 💡 Ingat Day 12: kalau tidak yakin indeksnya ada, pakai `nilai.get(indeks)` yang mengembalikan `Option` (`Some` atau `None`), bukan `nilai[indeks]` yang bisa panic.

### 1.3 Kapan panic itu tepat?
Panic itu seperti **menarik rem darurat kereta**. Sangat berguna, tapi hanya untuk keadaan darurat.

| ✅ Panic tepat dipakai | ❌ Jangan panic |
|---|---|
| Ada **bug** di kodemu sendiri (kondisi yang "mustahil" ternyata terjadi) | User salah mengetik input |
| Di **test** (memang begitulah cara test gagal) | File tidak ditemukan |
| Contoh kode dan prototipe cepat | Data dari internet formatnya salah |
| Program benar-benar tidak bisa lanjut sama sekali saat baru mulai, misalnya file konfigurasi wajib rusak | Server menerima request yang aneh (server tidak boleh mati karena satu request) |

Aturan sederhananya: **kalau kesalahannya bisa diperkirakan, jangan panic. Pakai `Result`.**

### 1.4 Result: Ok atau Err

### 🤔 Apa itu?
`Result` adalah **enum** bawaan Rust (ingat enum di Day 8) yang isinya hanya dua kemungkinan:
```rust
enum Result<T, E> {
    Ok(T),  // berhasil, membawa nilai bertipe T
    Err(E), // gagal, membawa error bertipe E
}
```
- `T` dan `E` adalah **generic** (Day 10): tipe yang diisi belakangan.
- `T` = tipe nilai kalau **berhasil**.
- `E` = tipe error kalau **gagal**.

Analogi: `Result` adalah **amplop hasil ujian**. Isinya pasti salah satu: kertas "LULUS" berisi nilaimu (`Ok`), atau kertas "TIDAK LULUS" berisi alasannya (`Err`). Kamu **harus membuka amplopnya** dulu sebelum tahu nilainya.

Kalau sudah mengerti `Option` (Day 10), `Result` itu mirip:
| | `Option<T>` | `Result<T, E>` |
|---|---|---|
| Ada nilai | `Some(T)` | `Ok(T)` |
| Tidak ada nilai | `None` (tanpa alasan) | `Err(E)` (**dengan alasan**) |
| Dipakai saat | Nilai boleh tidak ada | Proses bisa gagal dan kita ingin tahu kenapa |

### Result pertamamu: `parse`
Kamu sebenarnya sudah memakai `Result` sejak lama: `.parse()` mengembalikan `Result`.
```rust
fn main() {
    let a = "42".parse::<i32>();
    let b = "empat".parse::<i32>();
    println!("{:?}", a);
    println!("{:?}", b);
}
```
Output:
```
Ok(42)
Err(ParseIntError { kind: InvalidDigit })
```
- `"42"` berhasil diubah jadi angka, jadi hasilnya `Ok(42)`.
- `"empat"` gagal, jadi hasilnya `Err(...)` berisi error bertipe `ParseIntError` dengan alasan `InvalidDigit` (ada karakter yang bukan angka).

Tipe lengkap `a` adalah `Result<i32, ParseIntError>`. Artinya: "kalau berhasil isinya `i32`, kalau gagal isinya `ParseIntError`".

### Jenis-jenis kegagalan `parse`
Pesan error `ParseIntError` bisa dicetak dengan `{}` (Display) atau `{:?}` (Debug):

| Input | Tipe tujuan | `{:?}` | `{}` |
|---|---|---|---|
| `"empat"` | `i32` | `ParseIntError { kind: InvalidDigit }` | `invalid digit found in string` |
| `""` | `i32` | `ParseIntError { kind: Empty }` | `cannot parse integer from empty string` |
| `"99999999999"` | `i32` | `ParseIntError { kind: PosOverflow }` | `number too large to fit in target type` |
| `"-5"` | `u8` | `ParseIntError { kind: InvalidDigit }` | `invalid digit found in string` |

> 💡 `{}` cocok untuk ditampilkan ke **user**. `{:?}` cocok untuk **programmer** yang sedang mencari bug.

### 1.5 Function yang mengembalikan Result
Kamu juga bisa membuat function yang mengembalikan `Result`. Contoh klasik: pembagian, karena membagi dengan nol itu tidak boleh.
```rust
fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("tidak bisa membagi dengan nol"));
    }
    Ok(a / b)
}

fn main() {
    let hasil1 = bagi(10, 2);
    let hasil2 = bagi(10, 0);
    println!("{:?}", hasil1);
    println!("{:?}", hasil2);
}
```
Output:
```
Ok(5)
Err("tidak bisa membagi dengan nol")
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `-> Result<i32, String>` | "Function ini kalau berhasil memberi `i32`, kalau gagal memberi pesan `String`" |
| `return Err(...)` | Keluar lebih awal dengan membawa error |
| `Ok(a / b)` | Baris terakhir tanpa `;`: hasil berhasil, dibungkus `Ok` |

> 💡 Tanpa `Result`, `10 / 0` pada `i32` akan **panic** (`attempt to divide by zero`). Dengan `Result`, kita mengubah panic menjadi nilai error yang sopan, dan pemanggil bisa memutuskan apa yang dilakukan.

### Contoh dunia nyata: membaca file
Membaca file adalah contoh sempurna, karena banyak hal bisa salah: file tidak ada, tidak punya izin, dan lain-lain. Function `std::fs::read_to_string` membaca seluruh isi file menjadi `String`, dan tipenya `Result<String, std::io::Error>`.
```rust
use std::fs;

fn main() {
    match fs::read_to_string("catatan.txt") {
        Ok(isi) => println!("Isi file:\n{isi}"),
        Err(e) => println!("Gagal membaca file: {e}"),
    }
}
```
Output kalau file `catatan.txt` **belum ada**:
```
Gagal membaca file: No such file or directory (os error 2)
```
Sekarang buat file `catatan.txt` di folder project (sejajar dengan `Cargo.toml`, **bukan** di dalam `src/`) berisi dua baris:
```
Belajar Rust hari ke-13
Jangan lupa minum air
```
Jalankan lagi. Output:
```
Isi file:
Belajar Rust hari ke-13
Jangan lupa minum air
```
Programnya **tidak crash** di kedua keadaan. Itulah gunanya `Result`.

> 💡 Di Windows, pesan error-nya berbeda, misalnya `The system cannot find the file specified. (os error 2)`. Pesan ini datang dari sistem operasi.

### 1.6 Menangani Result dengan match
`match` (Day 8) adalah cara paling lengkap untuk "membuka amplop" `Result`. Compiler memaksamu menangani **kedua** kemungkinan.
```rust
fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("tidak bisa membagi dengan nol"));
    }
    Ok(a / b)
}

fn main() {
    match bagi(20, 4) {
        Ok(nilai) => println!("Hasil: {nilai}"),
        Err(pesan) => println!("Gagal: {pesan}"),
    }
    match bagi(20, 0) {
        Ok(nilai) => println!("Hasil: {nilai}"),
        Err(pesan) => println!("Gagal: {pesan}"),
    }
}
```
Output:
```
Hasil: 5
Gagal: tidak bisa membagi dengan nol
```
- `Ok(nilai)` mengambil isi amplop yang berhasil dan menamainya `nilai`.
- `Err(pesan)` mengambil isi error dan menamainya `pesan`.

### Rust tidak membiarkanmu lupa
Kalau kamu memanggil function yang mengembalikan `Result` lalu **mengabaikan** hasilnya, Rust memberi warning:
```rust
fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("tidak bisa membagi dengan nol"));
    }
    Ok(a / b)
}

fn main() {
    bagi(10, 0);
    println!("Selesai");
}
```
```
warning: unused `Result` that must be used
 --> src/main.rs:9:5
  |
9 |     bagi(10, 0);
  |     ^^^^^^^^^^^
  |
  = note: this `Result` may be an `Err` variant, which should be handled
```
Artinya: "hasil ini mungkin `Err`, kamu seharusnya menanganinya." Di bagian 3 kamu akan tahu dari mana warning ini berasal (`#[must_use]`).

### 1.7 Menangani Result dengan if let
Kalau kamu hanya peduli **satu** kemungkinan, `if let` lebih ringkas daripada `match`:
```rust
fn main() {
    let input = "25";
    if let Ok(umur) = input.parse::<u32>() {
        println!("Umur kamu {umur} tahun");
    }

    let input_salah = "dua puluh";
    if let Ok(umur) = input_salah.parse::<u32>() {
        println!("Umur kamu {umur} tahun");
    } else {
        println!("Input '{input_salah}' bukan angka");
    }

    if let Err(e) = "abc".parse::<u32>() {
        println!("Error-nya: {e}");
    }
}
```
Output:
```
Umur kamu 25 tahun
Input 'dua puluh' bukan angka
Error-nya: invalid digit found in string
```

### 1.8 unwrap dan expect (beserta bahayanya)
`.unwrap()` artinya: "**buka paksa** amplopnya. Kalau `Ok`, ambil isinya. Kalau `Err`, panic!"
```rust
fn main() {
    let a: i32 = "42".parse().unwrap();
    println!("a = {a}");

    let b: i32 = "empat dua".parse().unwrap();
    println!("b = {b}");
}
```
Output:
```
a = 42

thread 'main' (12345) panicked at src/main.rs:5:38:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

`.expect("pesan")` sama persis dengan `unwrap`, tapi kamu bisa menulis **pesan sendiri** supaya lebih jelas apa yang salah:
```rust
fn main() {
    let port: u16 = "80800".parse().expect("PORT harus angka 0 sampai 65535");
    println!("Server jalan di port {port}");
}
```
Output:
```
thread 'main' (12345) panicked at src/main.rs:2:37:
PORT harus angka 0 sampai 65535: ParseIntError { kind: PosOverflow }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
(`u16` maksimal 65535, jadi `80800` terlalu besar.)

### ⚠️ Bahaya `unwrap` dan `expect`
`unwrap` itu seperti **menyeberang jalan sambil memejamkan mata**. Seringnya selamat, tapi sekali saja ada mobil, akibatnya fatal. Di server, satu `unwrap` yang gagal bisa mematikan seluruh layanan.

| Boleh dipakai | Hindari |
|---|---|
| Di **test** | Di kode yang memproses input user |
| Di contoh kode dan eksperimen cepat | Di server / program yang harus jalan terus |
| Saat kamu **100% yakin** tidak mungkin gagal, misalnya `"42".parse::<i32>()` dengan teks yang kamu tulis sendiri | Saat membaca file, jaringan, atau data dari luar |

> 💡 Kalau terpaksa, pilih `expect` daripada `unwrap`, dan tulis pesan yang menjelaskan **kenapa kamu yakin** ini tidak akan gagal. Nanti di Boss Day 14, challenge-nya justru melarang `unwrap()` sama sekali.

### 1.9 unwrap_or dan unwrap_or_else
Cara membuka amplop yang **aman**: sediakan nilai cadangan kalau isinya `Err`.
```rust
fn main() {
    let a: i32 = "42".parse().unwrap_or(0);
    let b: i32 = "abc".parse().unwrap_or(0);
    println!("a = {a}, b = {b}");

    let c: i32 = "xyz".parse().unwrap_or_else(|e| {
        println!("Peringatan: {e}, pakai nilai 1");
        1
    });
    println!("c = {c}");

    let d: i32 = "oops".parse().unwrap_or_default();
    println!("d = {d}");
}
```
Output:
```
a = 42, b = 0
Peringatan: invalid digit found in string, pakai nilai 1
c = 1
d = 0
```

| Method | Kalau `Ok(x)` | Kalau `Err(e)` |
|---|---|---|
| `unwrap()` | `x` | **panic** |
| `expect("pesan")` | `x` | **panic** dengan pesanmu |
| `unwrap_or(nilai)` | `x` | `nilai` |
| `unwrap_or_else(\|e\| ...)` | `x` | hasil closure (Day 11), yang **menerima error-nya** |
| `unwrap_or_default()` | `x` | nilai default tipenya (`0` untuk angka, `""` untuk String) |

> 💡 Bedanya `unwrap_or` dan `unwrap_or_else`: nilai di `unwrap_or` **selalu dihitung**, bahkan saat hasilnya `Ok`. Closure di `unwrap_or_else` **hanya dijalankan kalau `Err`**. Pakai `unwrap_or_else` kalau nilai cadangannya mahal dihitung atau kamu butuh isi error-nya.

### 1.10 map_err dan map
Kadang tipe error-nya tidak cocok dengan yang kamu mau. Misalnya function kamu ingin mengembalikan `String` sebagai error, padahal `parse` memberi `ParseIntError`. `map_err` **mengubah isi `Err`**, dan membiarkan `Ok` apa adanya.
```rust
fn parse_umur(teks: &str) -> Result<u32, String> {
    teks.trim()
        .parse::<u32>()
        .map_err(|e| format!("umur '{teks}' tidak valid: {e}"))
}

fn main() {
    println!("{:?}", parse_umur("17"));
    println!("{:?}", parse_umur("tujuh belas"));
    println!("{:?}", parse_umur(""));

    let dobel = parse_umur("20").map(|u| u * 2);
    println!("{:?}", dobel);
}
```
Output:
```
Ok(17)
Err("umur 'tujuh belas' tidak valid: invalid digit found in string")
Err("umur '' tidak valid: cannot parse integer from empty string")
Ok(40)
```
| Method | Yang diubah | Analogi |
|---|---|---|
| `map(\|x\| ...)` | Isi `Ok` | Kalau lulus, nilainya dikali 2. Kalau gagal, biarkan |
| `map_err(\|e\| ...)` | Isi `Err` | Kalau gagal, terjemahkan alasannya ke bahasa Indonesia. Kalau lulus, biarkan |

### 1.11 Mengubah Result dan Option: ok dan ok_or
`Result` dan `Option` bisa saling diubah:
```rust
fn main() {
    // Result -> Option dengan .ok()
    let a: Option<i32> = "10".parse::<i32>().ok();
    let b: Option<i32> = "sepuluh".parse::<i32>().ok();
    println!("{:?} {:?}", a, b);

    // Option -> Result dengan .ok_or()
    let nama = ["Komang", "Budi"];
    let pertama = nama.first().ok_or("daftar kosong");
    let kesepuluh = nama.get(10).ok_or("indeks 10 tidak ada");
    println!("{:?}", pertama);
    println!("{:?}", kesepuluh);

    // menjumlahkan hanya yang valid
    let data = ["5", "x", "7", "", "3"];
    let total: i32 = data.iter().filter_map(|s| s.parse::<i32>().ok()).sum();
    println!("Total yang valid: {total}");
}
```
Output:
```
Some(10) None
Ok("Komang")
Err("indeks 10 tidak ada")
Total yang valid: 15
```
| Method | Dari | Ke | Catatan |
|---|---|---|---|
| `.ok()` | `Result<T, E>` | `Option<T>` | `Ok(x)` jadi `Some(x)`, `Err` jadi `None` (alasan error **dibuang**) |
| `.ok_or(err)` | `Option<T>` | `Result<T, E>` | `Some(x)` jadi `Ok(x)`, `None` jadi `Err(err)` (**diberi alasan**) |
| `.ok_or_else(\|\| ...)` | `Option<T>` | `Result<T, E>` | Sama, tapi error dibuat oleh closure hanya saat dibutuhkan |

> 💡 Pola `filter_map(|s| s.parse().ok())` sangat sering dipakai: "ubah semua yang bisa diubah, buang yang gagal". Ingat `filter_map` dari Day 12.

### 1.12 Operator tanda tanya
Ini fitur yang membuat error handling di Rust terasa ringan. Bayangkan function yang mem-parse dua angka lalu menjumlahkannya. Dengan `match`, kodenya panjang:
```rust
use std::num::ParseIntError;

fn jumlahkan_panjang(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x = match a.parse::<i32>() {
        Ok(angka) => angka,
        Err(e) => return Err(e),
    };
    let y = match b.parse::<i32>() {
        Ok(angka) => angka,
        Err(e) => return Err(e),
    };
    Ok(x + y)
}
```
Polanya selalu sama: "kalau `Ok`, ambil isinya. Kalau `Err`, **langsung kembalikan** error-nya ke pemanggil." Pola ini begitu sering sampai Rust memberinya singkatan: tanda tanya `?`.
```rust
use std::num::ParseIntError;

fn jumlahkan(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x = a.parse::<i32>()?;
    let y = b.parse::<i32>()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", jumlahkan("3", "4"));
    println!("{:?}", jumlahkan("3", "empat"));
}
```
Output:
```
Ok(7)
Err(ParseIntError { kind: InvalidDigit })
```
Kedua versi **melakukan hal yang sama persis**. `?` hanyalah singkatan.

### Apa yang dilakukan `?`
```
let x = a.parse::<i32>()?;

sama dengan:

let x = match a.parse::<i32>() {
    Ok(angka) => angka,           // berhasil: ambil isinya, lanjut ke baris berikutnya
    Err(e) => return Err(e.into()), // gagal: keluar dari function SEKARANG, bawa error-nya
};
```
Analogi: `?` adalah **petugas pemeriksa di pintu**. Kalau barangmu aman (`Ok`), kamu boleh lewat sambil membawa barangnya. Kalau ada masalah (`Err`), kamu langsung **dipulangkan** ke pemanggil beserta surat keterangannya.

Bagian `.into()` akan dijelaskan di 1.15. Untuk sekarang, anggap saja `return Err(e)`.

> 💡 Kamu sudah mengenal `?` untuk `Option` di Day 10: `None` langsung dikembalikan. Untuk `Result`, yang langsung dikembalikan adalah `Err`.

### Syarat memakai `?`
`?` hanya boleh dipakai di function yang **juga** mengembalikan `Result` (atau `Option`). Kalau dipakai di `main` biasa:
```rust
fn main() {
    let angka: i32 = "10".parse()?;
    println!("{angka}");
}
```
```
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:34
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let angka: i32 = "10".parse()?;
  |                                  ^ cannot use the `?` operator in a function that returns `()`
```
Masuk akal: kalau gagal, `?` mau "mengembalikan error ke pemanggil", tapi `main` biasa tidak bisa mengembalikan error. Solusinya ada di bagian berikutnya.

Syarat kedua: tipe error-nya harus **cocok** (atau bisa diubah). Ini salah:
```rust
fn parse_dan_bagi(a: &str, b: &str) -> Result<i32, String> {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok(x / y)
}

fn main() {
    println!("{:?}", parse_dan_bagi("10", "2"));
}
```
```
error[E0277]: `?` couldn't convert the error to `String`
 --> src/main.rs:2:27
  |
1 | fn parse_dan_bagi(a: &str, b: &str) -> Result<i32, String> {
  |                                        ------------------- expected `String` because of this
2 |     let x: i32 = a.parse()?;
  |                    -------^ the trait `From<ParseIntError>` is not implemented for `String`
  |                    |
  |                    this can't be annotated with `?` because it has type `Result<_, ParseIntError>`
  |
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```
Function menjanjikan error `String`, tapi `parse` memberi `ParseIntError`, dan Rust tidak tahu cara mengubahnya. Dua cara memperbaikinya:
1. Pakai `map_err` dulu: `a.parse().map_err(|e| format!("{e}"))?`
2. Ajari Rust cara mengubahnya dengan `From` (bagian 1.15).

### 1.13 main yang mengembalikan Result
`main` boleh mengembalikan `Result<(), E>`. Kalau `main` mengembalikan `Err`, program berhenti dan error-nya dicetak.
```rust
use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let a: i32 = "10".parse()?;
    println!("a = {a}");
    let b: i32 = "sepuluh".parse()?;
    println!("b = {b}");
    Ok(())
}
```
Output:
```
a = 10
Error: ParseIntError { kind: InvalidDigit }
```
| Kode | Arti |
|---|---|
| `-> Result<(), ParseIntError>` | Kalau berhasil, `main` tidak mengembalikan apa-apa (`()`, unit). Kalau gagal, error `ParseIntError` |
| `Ok(())` di akhir | "Semua lancar". Wajib ada, karena `main` sekarang harus mengembalikan `Result` |
| `Error: ...` | Rust mencetak error dengan format **Debug** (`{:?}`), lalu program keluar dengan kode gagal (1) |

> 💡 `main` yang mengembalikan `Result` praktis untuk program kecil. Tapi untuk program yang dipakai orang lain, biasanya lebih ramah kalau kamu menangkap error-nya sendiri dengan `match` lalu mencetak pesan yang enak dibaca dengan `{}`.

### 1.14 Membuat tipe error sendiri
Memakai `String` sebagai error itu mudah, tapi ada kekurangannya: pemanggil tidak bisa membedakan **jenis** error dengan rapi (harus membandingkan teks). Solusinya: buat **enum error sendiri**. Setiap varian adalah satu jenis kegagalan.

Contoh: memeriksa umur pendaftar.
```rust
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum UmurError {
    BukanAngka(ParseIntError),
    TerlaluMuda(u32),
    TidakMasukAkal(u32),
}

impl fmt::Display for UmurError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            UmurError::BukanAngka(e) => write!(f, "umur harus angka ({e})"),
            UmurError::TerlaluMuda(u) => write!(f, "umur {u} terlalu muda, minimal 17"),
            UmurError::TidakMasukAkal(u) => write!(f, "umur {u} tidak masuk akal"),
        }
    }
}

impl std::error::Error for UmurError {}

fn cek_umur(teks: &str) -> Result<u32, UmurError> {
    let umur: u32 = match teks.trim().parse() {
        Ok(u) => u,
        Err(e) => return Err(UmurError::BukanAngka(e)),
    };
    if umur < 17 {
        return Err(UmurError::TerlaluMuda(umur));
    }
    if umur > 150 {
        return Err(UmurError::TidakMasukAkal(umur));
    }
    Ok(umur)
}

fn main() {
    for input in ["25", "abc", "12", "200"] {
        match cek_umur(input) {
            Ok(u) => println!("{input:>4} -> boleh daftar, umur {u}"),
            Err(e) => println!("{input:>4} -> ditolak: {e}"),
        }
    }
    println!("{:?}", cek_umur("abc"));
}
```
Output:
```
  25 -> boleh daftar, umur 25
 abc -> ditolak: umur harus angka (invalid digit found in string)
  12 -> ditolak: umur 12 terlalu muda, minimal 17
 200 -> ditolak: umur 200 tidak masuk akal
Err(BukanAngka(ParseIntError { kind: InvalidDigit }))
```

### Membedah kodenya
| Bagian | Fungsi |
|---|---|
| `enum UmurError { ... }` | Daftar semua kemungkinan gagal. Varian bisa membawa data (umurnya, atau error aslinya) |
| `#[derive(Debug)]` | Supaya bisa dicetak dengan `{:?}` (untuk programmer) |
| `impl fmt::Display` | Supaya bisa dicetak dengan `{}` (untuk user). Sama seperti yang kamu pelajari di Day 9 |
| `impl std::error::Error for UmurError {}` | Menyatakan "ini adalah tipe error resmi". Isinya boleh kosong karena semua method-nya sudah punya isi default. Syaratnya: tipenya sudah punya `Debug` dan `Display` |

Kenapa repot-repot `impl std::error::Error`? Karena banyak alat di Rust (misalnya `Box<dyn Error>` di bagian 1.16, dan library `anyhow` nanti) hanya mau menerima tipe yang "resmi" error.

Keuntungan enum error: pemanggil bisa bereaksi berbeda untuk setiap jenis.
```rust
match cek_umur(input) {
    Ok(u) => println!("Selamat datang, umur {u}"),
    Err(UmurError::TerlaluMuda(u)) => println!("Tunggu {} tahun lagi ya", 17 - u),
    Err(e) => println!("Error: {e}"),
}
```

> 💡 Di beberapa kode kamu akan melihat `fmt::Formatter<'_>`. Tanda `'_` itu adalah **lifetime**, yang akan dibahas di bagian 2. Menulis `fmt::Formatter` saja juga boleh.

### 1.15 From: supaya tanda tanya mengubah error otomatis
Di contoh `cek_umur` di atas, kita masih menulis `match` panjang hanya untuk mengubah `ParseIntError` menjadi `UmurError::BukanAngka`. Ingat `e.into()` di penjelasan `?`? Saat `?` menemukan `Err(e)`, ia memanggil `.into()` untuk **mengubah** error itu ke tipe error milik function. `.into()` bekerja kalau ada `impl From`.

Jadi, kita cukup mengajari Rust: "begini cara mengubah `ParseIntError` menjadi `UmurError`":
```rust
impl From<ParseIntError> for UmurError {
    fn from(e: ParseIntError) -> Self {
        UmurError::BukanAngka(e)
    }
}
```
Setelah itu, `cek_umur` bisa memakai `?` langsung:
```rust
fn cek_umur(teks: &str) -> Result<u32, UmurError> {
    let umur: u32 = teks.trim().parse()?; // ParseIntError otomatis jadi UmurError
    if umur < 17 {
        return Err(UmurError::TerlaluMuda(umur));
    }
    if umur > 150 {
        return Err(UmurError::TidakMasukAkal(umur));
    }
    Ok(umur)
}
```
Hasilnya **sama persis**, tapi kodenya lebih bersih.

Alurnya:
```
teks.trim().parse()          → Err(ParseIntError)
            ?                → panggil UmurError::from(ParseIntError)
                             → return Err(UmurError::BukanAngka(...))
```

> 💡 Ini juga menjelaskan error `?` couldn't convert the error to `String` di bagian 1.12: tidak ada `impl From<ParseIntError> for String`, jadi `?` tidak tahu cara mengubahnya.

### 1.16 Box dyn Error: penampung semua jenis error
Bagaimana kalau satu function bisa gagal dengan **beberapa jenis error berbeda**? Misalnya membaca file (bisa `io::Error`) lalu mem-parse isinya (bisa `ParseIntError`). Cara cepat: pakai `Box<dyn std::error::Error>`.
```rust
use std::error::Error;
use std::fs;

fn total_dari_file(path: &str) -> Result<i32, Box<dyn Error>> {
    let isi = fs::read_to_string(path)?; // bisa gagal dengan io::Error
    let mut total = 0;
    for baris in isi.lines() {
        let angka: i32 = baris.trim().parse()?; // bisa gagal dengan ParseIntError
        total += angka;
    }
    Ok(total)
}

fn main() {
    match total_dari_file("angka.txt") {
        Ok(t) => println!("Total: {t}"),
        Err(e) => println!("Gagal: {e}"),
    }
}
```
| Isi `angka.txt` | Output |
|---|---|
| (file tidak ada) | `Gagal: No such file or directory (os error 2)` |
| `10`, `20`, `12` (tiga baris) | `Total: 42` |
| `10`, `dua puluh` (dua baris) | `Gagal: invalid digit found in string` |

Arti `Box<dyn Error>` dalam bahasa sederhana: "**kotak yang bisa berisi error jenis apa pun**, asalkan dia error resmi (punya `impl Error`)."
- `dyn Error` = "tipe apa saja yang mengimplementasikan trait `Error`".
- `Box` = kotak penyimpan di heap. **Box dibahas besok** di Day 14. Untuk sekarang, cukup hafalkan bentuknya.

Ini juga sering dipakai di `main`:
```rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let isi = std::fs::read_to_string("config.txt")?;
    println!("{isi}");
    Ok(())
}
```
Output kalau `config.txt` tidak ada:
```
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

| | Enum error sendiri | `Box<dyn Error>` |
|---|---|---|
| Usaha menulis | Lebih banyak (enum, Display, Error, From) | Sangat sedikit |
| Pemanggil bisa membedakan jenis error? | ✅ Ya, dengan `match` | ❌ Sulit |
| Cocok untuk | Library, kode yang errornya perlu ditangani berbeda-beda | Program kecil, `main`, prototipe |

> 💡 Di Week 3 kamu akan bertemu dua library populer: **`thiserror`** (membuat enum error sendiri jadi jauh lebih singkat, tanpa menulis `impl Display` manual) dan **`anyhow`** (versi yang lebih nyaman dari `Box<dyn Error>`). Keduanya dibangun di atas konsep yang kamu pelajari hari ini.

### 1.17 Error handling di dalam test
Ada tiga cara mengetes function yang mengembalikan `Result`:
```rust
fn bagi(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err(String::from("tidak bisa membagi dengan nol"));
    }
    Ok(a / b)
}

fn main() {
    println!("{:?}", bagi(9, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Cara 1: bandingkan langsung dengan Ok(...) atau Err(...)
    #[test]
    fn bagi_normal() {
        assert_eq!(bagi(10, 2), Ok(5));
    }

    // Cara 2: cek jenisnya saja
    #[test]
    fn bagi_nol_menghasilkan_err() {
        assert!(bagi(1, 0).is_err());
        assert_eq!(
            bagi(1, 0),
            Err(String::from("tidak bisa membagi dengan nol"))
        );
    }

    // Cara 3: test yang mengembalikan Result, supaya bisa memakai ?
    #[test]
    fn bagi_dengan_tanda_tanya() -> Result<(), String> {
        let hasil = bagi(10, 2)?;
        assert_eq!(hasil, 5);
        Ok(())
    }
}
```
Output `cargo test`:
```
running 3 tests
test tests::bagi_dengan_tanda_tanya ... ok
test tests::bagi_nol_menghasilkan_err ... ok
test tests::bagi_normal ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```
Pada cara 3, kalau `bagi` mengembalikan `Err`, `?` langsung mengembalikan error itu dari test, dan test dianggap **gagal**:
```
---- tests::bagi_dengan_tanda_tanya stdout ----
Error: "tidak bisa membagi dengan nol"
```
| Method | Arti |
|---|---|
| `.is_ok()` | `true` kalau `Ok` |
| `.is_err()` | `true` kalau `Err` |

> 💡 `assert_eq!` dengan `Result` hanya bisa dipakai kalau tipe di dalamnya bisa dibandingkan (`PartialEq`). Untuk enum error sendiri, tambahkan `#[derive(Debug, PartialEq)]`.

> 💡 Bedanya dengan `#[should_panic]` (Day 6): `#[should_panic]` untuk mengetes function yang **seharusnya panic**. Untuk function yang mengembalikan `Err`, cukup bandingkan hasilnya seperti di atas.

### 1.18 Panic atau Result? Tabel keputusan
| Situasi | Pilihan | Alasan |
|---|---|---|
| User mengetik input yang salah | `Result` | Hal biasa, user bisa diminta mengulang |
| File tidak ditemukan | `Result` | Mungkin user salah ketik nama file |
| Request ke server lain gagal | `Result` | Jaringan memang kadang putus |
| Index di luar batas karena bug di logikamu | panic | Itu bug, harus diperbaiki, bukan ditangani |
| Kondisi yang "mustahil" terjadi | panic (`unreachable!`, bagian 5) | Kalau sampai terjadi, berarti ada bug |
| Di dalam test | panic / `unwrap` boleh | Test yang panic = test gagal, itu memang tujuannya |
| Prototipe cepat | `unwrap` / `expect` boleh | Nanti diganti saat kodenya dirapikan |
| Function library yang dipakai orang lain | `Result` | Biarkan pemakai yang memutuskan |

Pertanyaan kunci: **"Apakah pemanggil mungkin ingin melakukan sesuatu saat ini gagal?"** Kalau ya, pakai `Result`.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `let x: i32 = "5".parse();` | `E0308 mismatched types: expected i32, found Result<_, _>` | Buka dulu amplopnya: `match`, `?`, atau `unwrap_or` |
| `?` di dalam `fn main()` biasa | `E0277 the ? operator can only be used in a function that returns Result or Option` | Ubah jadi `fn main() -> Result<(), ...>` dan tambahkan `Ok(())` |
| `?` dengan tipe error berbeda | `E0277 ? couldn't convert the error to String` | Pakai `map_err`, atau buat `impl From<ErrorAsli> for ErrorKamu` |
| Lupa `Ok(())` di akhir `main` yang mengembalikan `Result` | `E0308 mismatched types: expected Result<(), String>, found ()` | Tambahkan `Ok(())` di baris terakhir |
| Function `-> Result<i32, String>` tapi menulis `a / b` di akhir | `E0308 expected Result<i32, String>, found i32` | Bungkus: `Ok(a / b)` |
| `impl std::error::Error` tanpa `Display` | `E0277 ... doesn't implement std::fmt::Display` | Buat `impl fmt::Display` dulu |
| Mengabaikan hasil `Result` | `warning: unused Result that must be used` | Tangani dengan `match`/`if let`/`?` |
| `unwrap()` pada input user | Program panic saat user salah ketik | Pakai `match` atau `unwrap_or` |

### ✍️ Latihan mini
1. Buat `fn akar(x: f64) -> Result<f64, String>` yang mengembalikan `Err` kalau `x` negatif, dan `Ok(x.sqrt())` kalau tidak. Tangani hasilnya di `main` dengan `match`.
2. Buat `fn jumlah_tiga(a: &str, b: &str, c: &str) -> Result<i32, ParseIntError>` memakai `?`. Lalu tulis ulang versi panjangnya dengan `match` supaya kamu benar-benar paham apa yang dilakukan `?`.
3. Dari `let data = ["3", "abc", "10", "-2"];`, hitung jumlah angka yang valid memakai `filter_map` dan `.ok()`. (Hasilnya `11`.)
4. Buat enum `LoginError { UsernameKosong, PasswordPendek(usize) }` lengkap dengan `Display` dan `std::error::Error`. Buat `fn login(user: &str, pass: &str) -> Result<String, LoginError>` yang mengembalikan pesan selamat datang kalau berhasil. Password minimal 8 karakter.
5. Tulis 3 test untuk `login`: satu berhasil, satu username kosong, satu password pendek. Salah satunya harus berbentuk test yang mengembalikan `Result`.
6. Buat program yang membaca file `nama.txt` dengan `fs::read_to_string` dan mencetak jumlah barisnya. Jalankan sekali tanpa file, sekali dengan file. Program **tidak boleh** panic.

---

## 2. Lifetime

### 🤔 Apa itu?
**Lifetime** (umur) adalah **rentang waktu sebuah reference masih boleh dipakai**. Ingat Day 7: reference (`&`) itu seperti **meminjam buku**. Kamu boleh membacanya, tapi bukunya tetap milik orang lain.

Analogi: kamu meminjam buku dari perpustakaan. Kalau perpustakaannya **tutup permanen** (bukunya dibuang), pinjamanmu jadi tidak berarti. Kamu tidak bisa membaca buku yang sudah tidak ada. Rust memastikan hal itu **tidak pernah terjadi**: tidak ada pinjaman yang hidup lebih lama daripada barang yang dipinjam.

Kabar baiknya: hampir selalu Rust menghitung lifetime **sendiri**. Kamu baru perlu menulisnya di beberapa situasi khusus, dan hari ini kita belajar situasi-situasi itu.

### 2.1 Masalahnya: dangling reference
**Dangling reference** (reference menggantung) adalah reference yang menunjuk ke data yang **sudah dihapus**. Di bahasa seperti C, ini penyebab banyak bug berbahaya. Rust menolaknya saat compile:
```rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("r = {r}");
}
```
```
error[E0597]: `x` does not live long enough
 --> src/main.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("r = {r}");
  |                    - borrow later used here
```
Pesannya bercerita dengan jelas:
1. `x` dibuat di baris 4.
2. `r` meminjam `x` di baris 5.
3. `x` dibuang di baris 6 (akhir scope `{ }`, ingat Day 6).
4. Tapi `r` masih dipakai di baris 7. Ia meminjam sesuatu yang sudah tidak ada!

### 2.2 Borrow checker membandingkan umur
Bagian compiler yang mengecek pinjaman disebut **borrow checker**. Cara kerjanya: ia menggambar "umur" setiap variabel, lalu membandingkannya.
```
fn main() {
    let r;                // ──────────────┐ umur r ('a)
    {                     //               │
        let x = 5;        // ──┐ umur x ('b)│
        r = &x;           //   │           │
    }                     // ──┘           │
    println!("r = {r}");  //               │
}                         // ──────────────┘
```
`r` (umur `'a`) hidup lebih lama daripada `x` (umur `'b`). Karena `r` menunjuk ke `x`, ini berbahaya. Aturannya: **yang dipinjam harus hidup minimal selama peminjamnya.**

### 2.3 Function yang mengembalikan reference
Di dalam satu function, Rust bisa melihat semuanya dan menghitung umur sendiri. Masalah muncul saat function **menerima reference dan mengembalikan reference**. Contoh: function yang mengembalikan teks yang lebih panjang.
```rust
fn terpanjang(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", terpanjang("apel", "semangka"));
}
```
```
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:36
  |
1 | fn terpanjang(a: &str, b: &str) -> &str {
  |                  ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn terpanjang<'a>(a: &'a str, b: &'a str) -> &'a str {
  |              ++++     ++          ++          ++
```
Kamu mungkin pernah melihat error E0106 ini sekilas di Day 7. Baca bagian `help`: "hasil function ini adalah pinjaman, tapi tidak jelas **dipinjam dari `a` atau dari `b`**."

Kenapa Rust perlu tahu? Karena pemanggil harus tahu **sampai kapan** hasilnya boleh dipakai. Kalau hasilnya dari `a`, hasil boleh dipakai selama `a` hidup. Kalau dari `b`, selama `b` hidup. Di sini jawabannya bisa `a` **atau** `b`, tergantung isinya saat program jalan, dan compiler tidak bisa menebak.

Perbaikannya persis seperti saran compiler:
```rust
fn terpanjang<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let kota1 = String::from("Denpasar");
    let kota2 = String::from("Bogor");
    let hasil = terpanjang(&kota1, &kota2);
    println!("Nama kota terpanjang: {hasil}");

    println!("{}", terpanjang("apel", "semangka"));
}
```
Output:
```
Nama kota terpanjang: Denpasar
semangka
```

### Membedah tulisannya
| Bagian | Arti |
|---|---|
| `<'a>` | "Aku memakai sebuah label lifetime bernama `'a`". Ditulis seperti generic (Day 10) |
| `'a` | Nama label. Selalu diawali tanda kutip satu `'`. Biasanya `'a`, `'b`, dan seterusnya |
| `&'a str` | "Reference ke `str` yang berlabel `'a`" |
| `-> &'a str` | "Hasilnya juga berlabel `'a`" |

### 2.4 Arti sebenarnya dari 'a
Ini bagian yang paling sering disalahpahami, jadi baca pelan-pelan:

> **Lifetime `'a` tidak memperpanjang umur apa pun.** Ia hanya **memberi label** yang menjelaskan **hubungan** antar reference.

Membaca `fn terpanjang<'a>(a: &'a str, b: &'a str) -> &'a str` dalam bahasa manusia:

> "Hasil function ini boleh dipakai **selama `a` dan `b` dua-duanya masih hidup**."

Analogi: kamu menitipkan dua tas di loker, lalu petugas memberimu **satu tiket**. Tiket itu berlaku untuk mengambil **salah satu** tas. Petugas menulis di tiket: "berlaku selama kedua tas masih ada di loker". Tiket tidak membuat tasnya awet. Tiket hanya **mencatat aturan** supaya tidak ada yang mengambil tas yang sudah tidak ada.

Secara teknis, `'a` akan diisi dengan **umur yang paling pendek** di antara `a` dan `b`. Itu pilihan yang aman: hasilnya pasti valid selama keduanya hidup.

### 2.5 Saat janjinya dilanggar
Sekarang coba pakai hasilnya **setelah** salah satu input mati:
```rust
fn terpanjang<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let kota1 = String::from("Denpasar");
    let hasil;
    {
        let kota2 = String::from("Yogyakarta");
        hasil = terpanjang(&kota1, &kota2);
    }
    println!("Terpanjang: {hasil}");
}
```
```
error[E0597]: `kota2` does not live long enough
  --> src/main.rs:10:36
   |
 9 |         let kota2 = String::from("Yogyakarta");
   |             ----- binding `kota2` declared here
10 |         hasil = terpanjang(&kota1, &kota2);
   |                                    ^^^^^^ borrowed value does not live long enough
11 |     }
   |     - `kota2` dropped here while still borrowed
12 |     println!("Terpanjang: {hasil}");
   |                            ----- borrow later used here
```
Rust benar: `hasil` mungkin menunjuk ke `kota2` (dan memang iya, karena "Yogyakarta" lebih panjang), sedangkan `kota2` sudah dibuang di baris 11. Berkat label `'a`, Rust tahu `hasil` tidak boleh hidup lebih lama daripada `kota2`.

Perbaikannya: pakai `hasil` selagi `kota2` masih hidup.
```rust
fn terpanjang<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let kota1 = String::from("Denpasar");
    {
        let kota2 = String::from("Yogyakarta");
        let hasil = terpanjang(&kota1, &kota2);
        println!("Terpanjang: {hasil}");
    }
}
```
Output:
```
Terpanjang: Yogyakarta
```

### 2.6 Tidak bisa mengembalikan reference ke data lokal
Lifetime **tidak bisa** menyelamatkan kode ini:
```rust
fn buat_salam(nama: &str) -> &str {
    let salam = format!("Halo, {nama}!");
    &salam
}

fn main() {
    println!("{}", buat_salam("Komang"));
}
```
```
error[E0515]: cannot return reference to local variable `salam`
 --> src/main.rs:3:5
  |
3 |     &salam
  |     ^^^^^^ returns a reference to data owned by the current function
```
`salam` dibuat **di dalam** function dan dibuang saat function selesai. Mengembalikan pinjaman ke `salam` sama dengan memberi tiket loker untuk tas yang akan dibakar. Menambah `'a` di mana pun tidak membantu, karena lifetime tidak memperpanjang umur.

Solusinya: kembalikan **pemiliknya** (`String`), bukan pinjamannya.
```rust
fn buat_salam(nama: &str) -> String {
    format!("Halo, {nama}!")
}

fn main() {
    println!("{}", buat_salam("Komang"));
}
```
Output:
```
Halo, Komang!
```

### 2.7 Lifetime elision: kapan tidak perlu ditulis
Kamu sudah menulis banyak function dengan reference sejak Day 7 tanpa pernah menulis `'a`. Kenapa? Karena Rust punya **aturan elision** (*elision* = penghilangan): aturan untuk menebak lifetime secara otomatis pada kasus yang jelas.

Dalam bahasa sederhana:
| Aturan | Arti | Contoh |
|---|---|---|
| 1 | Setiap parameter reference otomatis dapat labelnya sendiri | `fn f(a: &str, b: &str)` jadi `fn f<'a, 'b>(a: &'a str, b: &'b str)` |
| 2 | Kalau hanya ada **satu** parameter reference, hasil ikut label parameter itu | `fn kata_pertama(s: &str) -> &str` |
| 3 | Kalau ada `&self` (method), hasil ikut label `self` | `fn judul(&self) -> &str` |

Kalau setelah tiga aturan ini lifetime hasil **masih belum jelas**, barulah compiler minta kamu menulisnya (error E0106). Itulah yang terjadi pada `terpanjang`: ada dua parameter reference dan tidak ada `&self`.
```rust
// Aturan 2: satu input reference, hasil ikut input itu
fn kata_pertama(kalimat: &str) -> &str {
    kalimat.split_whitespace().next().unwrap_or("")
}

struct Buku {
    judul: String,
}

impl Buku {
    // Aturan 3: ada &self, hasil ikut self
    fn judul(&self) -> &str {
        &self.judul
    }
}

fn main() {
    println!("{}", kata_pertama("belajar rust itu seru"));
    let b = Buku {
        judul: String::from("Rust untuk Pemula"),
    };
    println!("{}", b.judul());
}
```
Output:
```
belajar
Rust untuk Pemula
```
Tidak ada `'a` sama sekali, karena Rust bisa menebaknya.

> 💡 Kamu tidak perlu menghafal aturan ini. Cukup ingat: **tulis kode tanpa lifetime dulu**. Kalau compiler meminta (E0106), ikuti saran `help`-nya.

### 2.8 Struct yang menyimpan reference
Sejauh ini field struct selalu bertipe pemilik (`String`, `u32`). Struct juga boleh menyimpan **reference**, tapi wajib diberi label lifetime. Kalau kamu menulis `struct Kutipan { teks: &str }`, compiler menolak dengan error yang sama, `E0106 missing lifetime specifier`, dan menyarankan `struct Kutipan<'a> { teks: &'a str }`.

Versi yang benar, lengkap dengan `impl`:
```rust
#[derive(Debug)]
struct Kutipan<'a> {
    teks: &'a str,
    penulis: &'a str,
}

impl<'a> Kutipan<'a> {
    fn new(teks: &'a str, penulis: &'a str) -> Self {
        Kutipan { teks, penulis }
    }

    fn kata_pertama(&self) -> &str {
        self.teks.split_whitespace().next().unwrap_or("")
    }

    fn tampilkan(&self) -> String {
        format!("\"{}\" ({})", self.teks, self.penulis)
    }
}

fn main() {
    let buku = String::from("Belajar itu maraton. Bukan lari cepat. Nikmati prosesnya.");
    let kalimat_pertama = buku.split('.').next().unwrap_or("");
    let k = Kutipan::new(kalimat_pertama, "Komang");
    println!("{}", k.tampilkan());
    println!("Kata pertama: {}", k.kata_pertama());
    println!("{:?}", k);
}
```
Output:
```
"Belajar itu maraton" (Komang)
Kata pertama: Belajar
Kutipan { teks: "Belajar itu maraton", penulis: "Komang" }
```
| Bagian | Arti |
|---|---|
| `struct Kutipan<'a>` | "Struct ini menyimpan pinjaman berlabel `'a`" |
| `teks: &'a str` | Field ini meminjam teks dari tempat lain |
| `impl<'a> Kutipan<'a>` | Label harus disebut lagi di `impl`, sama seperti generic |

Arti `Kutipan<'a>` dalam bahasa manusia: "**sebuah `Kutipan` tidak boleh hidup lebih lama daripada teks yang dipinjamnya.**" Kalau dilanggar:
```rust
struct Kutipan<'a> {
    teks: &'a str,
}

fn main() {
    let k;
    {
        let buku = String::from("Satu kalimat saja.");
        k = Kutipan { teks: &buku };
    }
    println!("{}", k.teks);
}
```
```
error[E0597]: `buku` does not live long enough
  --> src/main.rs:9:29
   |
 8 |         let buku = String::from("Satu kalimat saja.");
   |             ---- binding `buku` declared here
 9 |         k = Kutipan { teks: &buku };
   |                             ^^^^^ borrowed value does not live long enough
10 |     }
   |     - `buku` dropped here while still borrowed
11 |     println!("{}", k.teks);
   |                    ------ borrow later used here
```

### 2.9 Lifetime 'static
Ada satu label lifetime khusus: `'static`. Artinya: "**hidup sepanjang program berjalan**".

Contoh paling umum: **string literal** (teks yang ditulis langsung di kode, seperti `"Halo"`). Teks ini disimpan langsung di dalam file program, jadi tidak pernah dibuang. Tipenya sebenarnya `&'static str`.
```rust
fn sapaan(jam: u32) -> &'static str {
    if jam < 11 {
        "Selamat pagi"
    } else if jam < 15 {
        "Selamat siang"
    } else {
        "Selamat malam"
    }
}

fn main() {
    let teks: &'static str = "aku hidup sepanjang program";
    println!("{teks}");
    println!("{}", sapaan(8));
}
```
Output:
```
aku hidup sepanjang program
Selamat pagi
```
`sapaan` tidak punya parameter reference, jadi aturan elision tidak bisa menebak. Kita tulis `'static` untuk menjelaskan bahwa hasilnya adalah teks literal yang selalu ada.

> ⚠️ Saat menemui error lifetime, compiler kadang menyarankan `'static`. **Jangan langsung ikuti.** `'static` hanya benar kalau datanya memang hidup sepanjang program (seperti string literal). Untuk data yang dibuat saat program jalan, solusinya biasanya mengembalikan `String`.

### 2.10 Saran untuk pemula: pakai String saja
Lifetime adalah salah satu bagian Rust yang paling sulit. Kabar baiknya, ada jalan pintas yang sah:

| Situasi | Saran untuk sekarang |
|---|---|
| Struct menyimpan teks | Pakai `String`, bukan `&str`. Struct jadi pemilik, tidak perlu lifetime |
| Function membuat teks baru | Kembalikan `String` |
| Function hanya membaca teks | Terima `&str` (tidak perlu lifetime) |
| Function mengembalikan potongan dari input | Kembalikan `&str`, tambahkan `'a` kalau compiler minta |

```rust
// Tidak perlu lifetime sama sekali
struct KutipanMilik {
    teks: String,
    penulis: String,
}
```
Struct dengan reference memang lebih hemat memori, tapi `String` jauh lebih mudah. Pakai yang mudah dulu, optimasi belakangan.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `fn terpanjang(a: &str, b: &str) -> &str` | `E0106 missing lifetime specifier` | Tambahkan `<'a>` dan beri label `'a` di input dan hasil |
| Memakai hasil setelah salah satu input dibuang | `E0597 ... does not live long enough` | Pakai hasilnya selagi semua input masih hidup, atau ubah jadi `String` dengan `.to_string()` |
| Mengembalikan `&` ke variabel lokal | `E0515 cannot return reference to local variable` | Kembalikan pemiliknya (`String`) |
| `struct A { x: &str }` | `E0106 missing lifetime specifier` | `struct A<'a> { x: &'a str }`, atau pakai `String` |
| `impl Kutipan { ... }` untuk struct ber-lifetime | `E0726 implicit elided lifetime not allowed here` | Tulis `impl<'a> Kutipan<'a>` |
| Asal menambah `'static` | Error baru yang lebih membingungkan | Pikirkan: apakah datanya memang hidup sepanjang program? |

### ✍️ Latihan mini
1. Tulis function `terpendek` (kebalikan `terpanjang`), lengkap dengan lifetime. Uji dengan dua `String`.
2. Gambar diagram umur (seperti di 2.2) untuk contoh error di 2.5. Tandai di mana `kota2` mati dan di mana `hasil` dipakai.
3. Tanpa menjalankan: apakah `fn huruf_awal(s: &str) -> &str` butuh lifetime? Bagaimana dengan `fn gabung(a: &str, b: &str) -> String`? Jelaskan dengan aturan elision.
4. Buat `struct Pesan<'a> { pengirim: &'a str, isi: &'a str }` dengan method `ringkas(&self) -> String` yang menghasilkan `"Komang: Halo..."` (isi dipotong 5 karakter pertama, lalu `...`).
5. Buat ulang struct di nomor 4 dengan `String`. Mana yang menurutmu lebih mudah dipakai?

---

## 3. Attributes

### 🤔 Apa itu?
**Attribute** adalah **label berisi instruksi untuk compiler** yang ditempel pada kode. Bentuknya `#[...]`.

Analogi: **stiker di kardus paket**. Isi kardusnya tetap sama, tapi stiker "JANGAN DIBANTING", "SIMPAN DI TEMPAT DINGIN", atau "KHUSUS EKSPOR" memberi tahu petugas cara memperlakukannya. Attribute memberi tahu compiler cara memperlakukan kode di bawahnya.

Kamu sebenarnya sudah memakai attribute sejak Day 1: `#[test]`.

### 3.1 Bentuk attribute
| Bentuk | Contoh |
|---|---|
| Nama saja | `#[test]` |
| Nama dengan isi dalam kurung | `#[derive(Debug, Clone)]`, `#[allow(dead_code)]` |
| Nama dengan nilai | `#[deprecated = "pakai versi baru"]` |
| Gabungan | `#[deprecated(note = "pakai versi baru")]` |

### 3.2 Outer dan inner attribute
| | Outer `#[...]` | Inner `#![...]` |
|---|---|---|
| Berlaku untuk | Item **tepat di bawahnya** (function, struct, module, satu baris `let`) | Item yang **membungkusnya** (biasanya seluruh file) |
| Letak | Di atas item | Di **paling atas** file (atau paling atas isi module) |
| Contoh | `#[allow(dead_code)]` di atas satu function | `#![allow(dead_code)]` di baris pertama `main.rs` |

Perbedaannya hanya tanda `!`. Ingat: `#!` = "untuk tempat aku berada", `#` = "untuk yang di bawahku".

### 3.3 Attribute yang sudah kamu kenal
| Attribute | Fungsi | Dipelajari di |
|---|---|---|
| `#[test]` | Menandai function sebagai test | Day 1 |
| `#[cfg(test)]` | Kode di bawahnya hanya di-compile saat `cargo test` | Day 6 |
| `#[should_panic]` | Test dianggap lulus kalau function-nya panic | Day 6 |
| `#[derive(Debug, Clone, PartialEq, ...)]` | Membuat kode trait otomatis | Day 8 dan Day 9 |

### 3.4 Mengatur warning: allow, warn, deny
Warning di Rust disebut **lint**. Setiap lint punya nama, dan namanya **tertulis di pesan warning**. Contoh:
```rust
fn fitur_nanti() {
    println!("belum dipakai");
}

fn main() {
    let x = 10;
    println!("Halo");
}
```
```
warning: unused variable: `x`
 --> src/main.rs:6:9
  |
6 |     let x = 10;
  |         ^ help: if this is intentional, prefix it with an underscore: `_x`
  |
  = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default

warning: function `fitur_nanti` is never used
 --> src/main.rs:1:4
  |
1 | fn fitur_nanti() {
  |    ^^^^^^^^^^^
  |
  = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default
```
Lihat baris `note`: nama lint-nya `unused_variables` dan `dead_code`. Kamu bisa mengatur level setiap lint:

| Attribute | Arti |
|---|---|
| `#[allow(nama_lint)]` | Diamkan, jangan tampilkan warning |
| `#[warn(nama_lint)]` | Tampilkan sebagai warning (biasanya ini default) |
| `#[deny(nama_lint)]` | Jadikan **error**, program tidak bisa di-compile |

```rust
#[allow(dead_code)]
fn fitur_nanti() {
    println!("belum dipakai");
}

fn main() {
    #[allow(unused_variables)]
    let x = 10;
    println!("Halo");
}
```
Output: tidak ada warning lagi, hanya `Halo`.

Contoh `deny`, membuat aturan lebih ketat:
```rust
#[deny(unused_variables)]
fn hitung() -> i32 {
    let sementara = 5;
    42
}

fn main() {
    println!("{}", hitung());
}
```
```
error: unused variable: `sementara`
 --> src/main.rs:3:9
  |
3 |     let sementara = 5;
  |         ^^^^^^^^^ help: if this is intentional, prefix it with an underscore: `_sementara`
  |
note: the lint level is defined here
 --> src/main.rs:1:8
  |
1 | #[deny(unused_variables)]
  |        ^^^^^^^^^^^^^^^^
```
Yang tadinya hanya warning sekarang menjadi **error**.

Untuk seluruh file, pakai versi inner di **baris paling atas** `main.rs`: `#![allow(dead_code)]`.

> 💡 `#![allow(dead_code)]` di seluruh file memang praktis saat belajar, tapi jangan jadikan kebiasaan. Warning itu teman: `dead_code` sering memberi tahu bahwa kamu **lupa memanggil** sesuatu. Lebih baik `allow` di tempat yang spesifik, atau hapus kodenya.

> 💡 Cara lain mendiamkan `unused_variables`: beri awalan `_` pada nama variabel (`let _x = 10;`), persis seperti saran `help` di pesan warning.

### 3.5 deprecated
`#[deprecated]` menandai kode yang **sudah usang**: masih bisa dipakai, tapi sebaiknya diganti. Siapa pun yang memakainya akan mendapat warning.
```rust
#[deprecated(note = "pakai hitung_luas_v2, versi lama ini salah untuk angka negatif")]
fn hitung_luas(p: i32, l: i32) -> i32 {
    p * l
}

fn hitung_luas_v2(p: u32, l: u32) -> u32 {
    p * l
}

fn main() {
    println!("{}", hitung_luas(3, 4));
    println!("{}", hitung_luas_v2(3, 4));
}
```
```
warning: use of deprecated function `hitung_luas`: pakai hitung_luas_v2, versi lama ini salah untuk angka negatif
  --> src/main.rs:11:20
   |
11 |     println!("{}", hitung_luas(3, 4));
   |                    ^^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default
```
Program tetap jalan dan mencetak `12` dua kali. Ini cara sopan untuk "pensiun" sebuah function tanpa langsung merusak kode orang lain.

### 3.6 must_use
`#[must_use]` artinya: "**hasil function ini jangan dibuang**". Berguna untuk function yang tidak mengubah apa-apa dan hanya mengembalikan nilai baru. Kalau hasilnya dibuang, pemanggilnya hampir pasti salah paham.
```rust
#[must_use = "hasilnya adalah harga baru, harga lama tidak berubah"]
fn tambah_pajak(harga: u32) -> u32 {
    harga + harga / 10
}

fn main() {
    let harga = 10_000;
    tambah_pajak(harga);
    println!("Harga: {harga}");

    let teks = String::from("  halo  ");
    teks.trim();
    println!("[{teks}]");
}
```
```
warning: unused return value of `tambah_pajak` that must be used
 --> src/main.rs:8:5
  |
8 |     tambah_pajak(harga);
  |     ^^^^^^^^^^^^^^^^^^^
  |
  = note: hasilnya adalah harga baru, harga lama tidak berubah
  = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
  |
8 |     let _ = tambah_pajak(harga);
  |     +++++++

warning: unused return value of `core::str::<impl str>::trim` that must be used
  --> src/main.rs:12:5
   |
12 |     teks.trim();
   |     ^^^^^^^^^^^
   |
   = note: this returns the trimmed string as a slice, without modifying the original
```
Output program:
```
Harga: 10000
[  halo  ]
```
Warning kedua sangat membantu: banyak pemula mengira `teks.trim()` mengubah `teks`. Ternyata tidak. `.trim()` mengembalikan potongan baru, dan teks aslinya tetap berspasi. Method `trim` di library standar memang diberi `#[must_use]`.

Ingat warning `unused Result that must be used` di bagian 1.6? Itu karena tipe `Result` sendiri ditandai `#[must_use]`. Jadi **semua** `Result` yang dibuang akan diperingatkan.

### 3.7 ignore untuk test
`#[ignore]` membuat test **dilewati** saat `cargo test` biasa. Cocok untuk test yang lambat atau butuh hal khusus (internet, database).
```rust
fn main() {
    println!("Halo");
}

#[cfg(test)]
mod tests {
    #[test]
    fn cepat() {
        assert_eq!(1 + 1, 2);
    }

    #[test]
    #[ignore]
    fn lambat_sekali() {
        let mut total: u64 = 0;
        for i in 0..1_000_000 {
            total += i;
        }
        assert_eq!(total, 499_999_500_000);
    }

    #[test]
    #[ignore = "butuh koneksi internet"]
    fn cek_server() {
        assert_eq!(2 * 2, 4);
    }
}
```
Output `cargo test`:
```
running 3 tests
test tests::cek_server ... ignored, butuh koneksi internet
test tests::lambat_sekali ... ignored
test tests::cepat ... ok

test result: ok. 1 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out
```
| Perintah | Fungsi |
|---|---|
| `cargo test` | Jalankan semua test **kecuali** yang `#[ignore]` |
| `cargo test -- --ignored` | Jalankan **hanya** yang `#[ignore]` |
| `cargo test -- --include-ignored` | Jalankan **semuanya** |

### 3.8 cfg: kode khusus kondisi tertentu
`cfg` singkatan dari *configuration*. Kamu sudah kenal `#[cfg(test)]`: "compile hanya saat test". Kondisi lain yang sering dipakai adalah **sistem operasi**:
```rust
#[cfg(target_os = "macos")]
fn folder_data() -> &'static str {
    "~/Library/Application Support"
}

#[cfg(not(target_os = "macos"))]
fn folder_data() -> &'static str {
    "~/.local/share"
}

fn sistem_operasi() -> &'static str {
    if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else {
        "lainnya"
    }
}

fn main() {
    println!("Kamu memakai {}", sistem_operasi());
    println!("Folder data: {}", folder_data());

    if cfg!(debug_assertions) {
        println!("Mode debug (cargo run biasa)");
    } else {
        println!("Mode release (cargo run --release)");
    }
}
```
Output di macOS dengan `cargo run`:
```
Kamu memakai macOS
Folder data: ~/Library/Application Support
Mode debug (cargo run biasa)
```
| Bentuk | Cara kerja |
|---|---|
| `#[cfg(kondisi)]` (attribute) | Kalau kondisi salah, kode di bawahnya **dibuang sepenuhnya** saat compile, seolah tidak pernah ditulis |
| `cfg!(kondisi)` (macro) | Menghasilkan `true` atau `false`. Kode untuk kedua cabang tetap di-compile |

Itu sebabnya dua function `folder_data` dengan nama sama tidak bentrok: salah satunya selalu dibuang. Kondisi bisa digabung dengan `not(...)`, `all(...)`, dan `any(...)`.

### 3.9 inline
`#[inline]` adalah **saran** ke compiler: "salin isi function ini langsung ke tempat pemanggilnya, supaya tidak perlu melompat ke function". Kadang membuat program sedikit lebih cepat.

> 💡 Untuk saat ini, **jangan pakai** `#[inline]`. Compiler Rust sudah sangat pintar memutuskannya sendiri, apalagi di mode `--release`. Cukup tahu bahwa attribute ini ada saat kamu menemukannya di kode orang lain.

### 3.10 Doc comment juga attribute
Komentar dengan **tiga garis miring** `///` adalah **doc comment**: komentar khusus untuk dokumentasi. Diam-diam, `///` diubah compiler menjadi attribute `#[doc = "..."]`.
```rust
/// Menghitung luas persegi panjang.
///
/// Rumusnya: panjang dikali lebar.
/// Contoh: luas(5, 3) menghasilkan 15.
fn luas(panjang: u32, lebar: u32) -> u32 {
    panjang * lebar
}

#[doc = "Menghitung keliling persegi panjang."]
fn keliling(panjang: u32, lebar: u32) -> u32 {
    2 * (panjang + lebar)
}

fn main() {
    println!("Luas: {}", luas(5, 3));
    println!("Keliling: {}", keliling(5, 3));
}
```
Output:
```
Luas: 15
Keliling: 16
```
Kedua cara di atas sama artinya, tapi semua orang memakai `///` karena lebih enak dibaca.

| Komentar | Fungsi |
|---|---|
| `//` | Komentar biasa, diabaikan compiler |
| `///` | Dokumentasi untuk item **di bawahnya** (outer) |
| `//!` | Dokumentasi untuk item yang **membungkusnya**, biasanya di paling atas file (inner, seperti `#!`) |

Jalankan:
```bash
cargo doc --open
```
Cargo membuat **website dokumentasi** dari doc comment-mu dan membukanya di browser, dengan tampilan yang sama seperti dokumentasi resmi Rust di [docs.rs](https://docs.rs).

> 💡 Kalau kamu mengarahkan kursor ke nama function di VS Code, rust-analyzer juga menampilkan doc comment-nya. Jadi doc comment berguna bahkan tanpa membuka browser.

### ⚠️ Kesalahan umum
| Masalah | Penyebab | Solusi |
|---|---|---|
| `#![allow(...)]` di tengah file: `an inner attribute is not permitted in this context` | Inner attribute hanya boleh di paling atas file atau module | Pindahkan ke baris pertama, atau pakai `#[...]` biasa |
| Attribute tidak berpengaruh | Salah tempat. `#[...]` hanya untuk item **tepat di bawahnya** | Taruh tepat di atas function/struct/baris yang dimaksud |
| Salah ketik nama lint, misalnya `#[allow(dead_kode)]` | `warning: unknown lint: dead_kode` | Salin nama lint dari baris `note` di pesan warning |
| Test `#[ignore]` tidak pernah dijalankan | Lupa bahwa `cargo test` melewatinya | Jalankan `cargo test -- --ignored` sesekali |
| Mengira `teks.trim()` mengubah `teks` | Hasilnya dibuang (kena warning `must_use`) | `let teks = teks.trim();` |

### ✍️ Latihan mini
1. Buat function yang tidak pernah dipanggil. Lihat nama lint di pesan warning-nya, lalu diamkan dengan `#[allow(...)]` yang sesuai.
2. Tambahkan `#![deny(unused_variables)]` di baris pertama `main.rs`, lalu buat variabel yang tidak dipakai. Apa yang terjadi?
3. Buat function `diskon_lama` dengan `#[deprecated(note = "...")]` dan function pengganti `diskon_baru`. Panggil keduanya dan baca warning-nya.
4. Buat function `#[must_use] fn dobel(x: i32) -> i32`. Panggil tanpa menyimpan hasilnya, lihat warning-nya, lalu perbaiki.
5. Tulis program yang mencetak "Halo pengguna Mac", "Halo pengguna Windows", atau "Halo pengguna Linux" memakai `cfg!`.
6. Tulis doc comment `///` untuk tiga function di salah satu project-mu, lalu jalankan `cargo doc --open`.

---

## 4. Static

### 🤔 Apa itu?
**Static** adalah nilai global yang punya **satu tempat tetap di memori** dan **hidup sepanjang program berjalan**. Di Day 4 kamu sudah kenal `const`, dan dijanjikan bahwa `static` dibahas hari ini.

Analogi:
- `const` itu seperti **resep** yang **difotokopi** ke setiap dapur yang membutuhkannya. Setiap dapur punya salinan sendiri.
- `static` itu seperti **papan pengumuman di lobi kantor**. Hanya ada **satu**, di **satu tempat**, dan semua orang yang ingin membaca datang ke papan yang sama.

### 4.1 Membuat static
```rust
const PAJAK_PERSEN: u32 = 11;
static NAMA_APLIKASI: &str = "Kasir Warung Komang";
static HARI: [&str; 7] = [
    "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu",
];

fn main() {
    println!("Selamat datang di {NAMA_APLIKASI}");
    println!("Pajak: {PAJAK_PERSEN}%");
    println!("Hari ketiga: {}", HARI[2]);
    println!("Jumlah hari: {}", HARI.len());
}
```
Output:
```
Selamat datang di Kasir Warung Komang
Pajak: 11%
Hari ketiga: Rabu
Jumlah hari: 7
```
Cara menulisnya mirip `const`: nama `HURUF_BESAR`, tipe wajib ditulis, dan biasanya diletakkan di luar function.

### 4.2 static vs const
| | `const` | `static` |
|---|---|---|
| Cara kerja | Nilainya **disalin** ke setiap tempat yang memakainya (seperti fotokopi) | Ada **satu** lokasi memori tetap, semua yang memakai menunjuk ke sana |
| Alamat memori | Tidak punya alamat tetap | Punya **satu alamat tetap** |
| Umur | Tidak relevan (hanya disalin) | `'static`, hidup sepanjang program |
| Bisa diubah? | Tidak pernah | Hanya lewat `static mut` (berbahaya) atau tipe khusus seperti atomic |
| Kapan dipakai | **Hampir selalu**: angka, batas, teks pendek | Data besar yang sebaiknya tidak disalin-salin, atau butuh satu lokasi bersama |

> 💡 Aturan praktis: **pakai `const` dulu.** Pakai `static` hanya kalau kamu punya alasan khusus.

### 4.3 Aturan static
**1. Tipe wajib ditulis.**
```rust
static BATAS = 100;

fn main() {
    println!("{BATAS}");
}
```
```
error: missing type for `static` item
 --> src/main.rs:1:13
  |
1 | static BATAS = 100;
  |             ^ help: provide a type for the static variable: `: i32`
```

**2. Nilainya harus bisa dihitung saat compile.** Sama seperti `const`, kamu tidak bisa menulis `static NAMA: String = String::from("x");` karena `String::from` berjalan saat program sudah jalan. Itu sebabnya static teks biasanya bertipe `&str`.

**3. Tidak bisa diubah.**
```rust
static BATAS: u32 = 100;

fn main() {
    BATAS = 200;
    println!("{BATAS}");
}
```
```
error[E0594]: cannot assign to immutable static item `BATAS`
 --> src/main.rs:4:5
  |
1 | static BATAS: u32 = 100;
  | ----------------- this `static` cannot be written to
...
4 |     BATAS = 200;
  |     ^^^^^^^^^^^ cannot assign
```

**4. Reference di dalam static harus `'static`.** Menulis `static NAMA_APLIKASI: &str` sebenarnya singkatan dari `&'static str`. Ini cocok dengan bagian 2.9: string literal memang `&'static str`.

### 4.4 static mut dan kenapa dihindari
Rust memang punya `static mut`, static yang bisa diubah. Tapi coba lihat:
```rust
static mut PENGUNJUNG: u32 = 0;

fn main() {
    PENGUNJUNG += 1;
    println!("Pengunjung: {}", PENGUNJUNG);
}
```
```
error[E0133]: use of mutable static is unsafe and requires unsafe block
 --> src/main.rs:4:5
  |
4 |     PENGUNJUNG += 1;
  |     ^^^^^^^^^^ use of mutable static
  |
  = note: mutable statics can be mutated by multiple threads: aliasing violations or data races will cause undefined behavior
```
Rust menolak: memakai `static mut` dianggap **unsafe** (tidak aman). Kalau beberapa bagian program (misalnya beberapa thread) mengubahnya bersamaan, hasilnya bisa kacau, dan Rust tidak bisa menjaminnya.

Kalaupun dibungkus blok `unsafe { ... }` (artinya "aku yang tanggung jawab, compiler jangan mengecek"), di edisi 2024 Rust masih menolak sebagian besar pemakaiannya:
```rust
static mut PENGUNJUNG: u32 = 0;

fn main() {
    unsafe {
        PENGUNJUNG += 1;
        println!("Pengunjung: {}", PENGUNJUNG);
    }
}
```
```
error: creating a shared reference to mutable static
 --> src/main.rs:6:36
  |
6 |         println!("Pengunjung: {}", PENGUNJUNG);
  |                                    ^^^^^^^^^^ shared reference to mutable static
  |
  = note: shared references to mutable statics are dangerous; it's undefined behavior if the static is mutated or if a mutable reference is created for it while the shared reference lives
  = help: use a type that relies on "interior mutability" instead; to read more on this, visit <https://doc.rust-lang.org/reference/interior-mutability.html>
  = note: for more information, see <https://doc.rust-lang.org/edition-guide/rust-2024/static-mut-references.html>
  = note: `#[deny(static_mut_refs)]` (part of `#[deny(rust_2024_compatibility)]`) on by default
```
Pesan ini datang dari lint `static_mut_refs` yang levelnya `deny` (ingat bagian 3.4). `println!` butuh **reference** ke `PENGUNJUNG`, dan membuat reference ke `static mut` dilarang di edisi 2024.

> ⚠️ Kesimpulan untuk pemula: **jangan pakai `static mut`**. Hampir selalu ada cara yang lebih aman. Kata `unsafe` sendiri adalah topik lanjutan yang tidak kita bahas di kurikulum ini.

### 4.5 Alternatif yang aman
**Alternatif 1: nilai tetap? Pakai `const`.** Kalau nilainya tidak pernah berubah, kamu tidak butuh `static mut` sama sekali.

**Alternatif 2: kirim lewat parameter.** Simpan datanya di sebuah struct (misalnya `struct Toko { pengunjung: u32 }`), lalu pinjamkan ke function yang perlu mengubahnya dengan `&mut`, seperti yang kamu pelajari di Day 7 dan Day 8. Ini cara yang paling "Rust".

**Alternatif 3: penghitung global? Pakai atomic.** Tipe **atomic** (dari `std::sync::atomic`) adalah angka yang aman diubah walaupun static, karena perubahannya dilakukan dalam satu langkah yang tidak bisa disela. Perhatikan: `static` di bawah ini **tanpa** `mut`.
```rust
use std::sync::atomic::{AtomicU32, Ordering};

static PENGUNJUNG: AtomicU32 = AtomicU32::new(0);

fn tamu_datang(nama: &str) {
    let nomor = PENGUNJUNG.fetch_add(1, Ordering::SeqCst) + 1;
    println!("{nama} adalah pengunjung ke-{nomor}");
}

fn main() {
    tamu_datang("Komang");
    tamu_datang("Budi");
    tamu_datang("Sari");
    println!("Total pengunjung: {}", PENGUNJUNG.load(Ordering::SeqCst));
}
```
Output:
```
Komang adalah pengunjung ke-1
Budi adalah pengunjung ke-2
Sari adalah pengunjung ke-3
Total pengunjung: 3
```
| Kode | Arti |
|---|---|
| `AtomicU32::new(0)` | Angka `u32` atomic, mulai dari 0 |
| `.fetch_add(1, ...)` | Tambah 1, dan kembalikan nilai **sebelum** ditambah |
| `.load(...)` | Baca nilainya |
| `Ordering::SeqCst` | Aturan urutan antar-thread. Untuk sekarang, selalu pakai `SeqCst` (yang paling aman) |

> 💡 Cara mengubah sesuatu yang "tidak `mut`" seperti ini disebut **interior mutability**, persis kata yang muncul di pesan error tadi. Kamu akan mempelajarinya lebih dalam besok (Day 14) dengan `RefCell`.

### 4.6 Kapan memakai static?
| Situasi | Pilihan |
|---|---|
| Angka batas, persen pajak, teks pendek | `const` |
| Tabel data besar yang dibaca dari banyak tempat (misalnya daftar ribuan kata) | `static` |
| Penghitung global sederhana | `static` dengan atomic |
| Data yang berubah-ubah sesuai alur program | Struct biasa, kirim lewat parameter |
| Apa pun yang butuh `static mut` | Cari cara lain 🙂 |

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `static BATAS = 100;` | `missing type for static item` | Tulis tipenya: `static BATAS: i32 = 100;` |
| `BATAS = 200;` | `E0594 cannot assign to immutable static item` | Static tidak bisa diubah. Pakai struct atau atomic |
| `static mut` tanpa `unsafe` | `E0133 use of mutable static is unsafe` | Jangan pakai `static mut`. Pakai alternatif di 4.5 |
| `static mut` di dalam `unsafe` lalu dicetak | `creating a shared reference to mutable static` | Sama, pakai atomic atau struct |
| `static NAMA: String = String::from("x");` | `E0015 cannot call non-const associated function ... in statics` | Pakai `&str`: `static NAMA: &str = "x";` |
| `static nama: &str = "x";` | `warning: static variable nama should have an upper case name` | Pakai `NAMA` |

### ✍️ Latihan mini
1. Buat `static PESAN_SELAMAT_DATANG: &str` dan `const MAKS_PENGGUNA: u32`. Cetak keduanya.
2. Buat `static BULAN: [&str; 12]` lalu buat function `nama_bulan(n: usize) -> Option<&'static str>` yang memakai `BULAN.get(n - 1)`. Hati-hati dengan `n = 0`!
3. Buat penghitung `static PANGGILAN: AtomicU32` yang bertambah setiap kali function `sapa(nama: &str)` dipanggil. Panggil 4 kali, lalu cetak totalnya.
4. Coba tulis `static mut` sendiri dan baca error-nya. Lalu ubah menjadi versi atomic.

---

## 5. Macro

### 🤔 Apa itu?
**Macro** adalah **kode yang menulis kode**. Saat compile, setiap pemanggilan macro "dibuka" (*expand*) menjadi kode Rust biasa, baru setelah itu di-compile.

Analogi: **stempel**. Kamu cukup menekan satu stempel, dan hasilnya tulisan panjang yang rapi di kertas. Macro `println!("Halo {nama}")` adalah stempel yang menghasilkan belasan baris kode untuk memformat dan mencetak teks, tanpa kamu harus menulisnya sendiri.

Di Day 1 kamu diminta "ingat saja, `println` selalu pakai `!`". Hari ini kamu akan tahu kenapa, dan bahkan membuat macro sendiri.

### 5.1 Macro vs function
| | Function | Macro |
|---|---|---|
| Cara memanggil | `nama(...)` | `nama!(...)`, selalu dengan `!` |
| Kapan bekerja | Saat program **berjalan** | Saat **compile**: menghasilkan kode |
| Jumlah argumen | Tetap (sesuai parameter) | **Boleh berubah-ubah**: `println!("a")`, `println!("{} {}", x, y)` |
| Tipe argumen | Harus ditulis dan sesuai | Bisa menerima potongan kode apa saja: expression, nama, tipe |
| Bisa membuat function/struct baru? | Tidak | Bisa |
| Mudah dibaca dan di-debug? | ✅ Mudah | ❌ Lebih sulit |

Itu sebabnya `println!` harus macro: function Rust tidak bisa menerima jumlah argumen yang berubah-ubah, dan `println!` juga mengecek **saat compile** bahwa jumlah `{}` cocok dengan jumlah argumennya.

> 💡 Aturan emas: **kalau bisa dengan function, pakai function.** Macro hanya untuk hal yang tidak bisa dilakukan function.

Tiga bentuk kurung untuk memanggil macro semuanya sah: `vec![1, 2]`, `println!("a")`, dan `macro! { ... }`. Kebiasaannya: `[]` untuk yang mirip daftar, `()` untuk yang mirip pemanggilan function, `{}` untuk yang mirip blok kode.

### 5.2 Macro bawaan yang sudah kamu pakai
| Macro | Fungsi | Sejak |
|---|---|---|
| `println!`, `print!` | Mencetak ke layar | Day 1 |
| `format!` | Seperti `println!`, tapi menghasilkan `String` | Day 6 |
| `assert!`, `assert_eq!`, `assert_ne!` | Mengecek di test, panic kalau salah | Day 1 |
| `vec!` | Membuat `Vec` dengan isi awal | Day 12 |
| `panic!` | Menghentikan program | Hari ini, bagian 1.2 |
| `write!` | Seperti `format!`, tapi menulis ke `Formatter` (dipakai di `impl Display`) | Day 9 |

Ada juga `eprintln!` yang sama seperti `println!` tetapi mencetak ke **stderr** (saluran khusus pesan error), dan `debug_assert!` yang hanya mengecek saat mode debug.

### 5.3 Macro bawaan yang baru

### `todo!`: "belum dikerjakan"
Menandai kode yang **belum selesai** ditulis. Program tetap bisa di-compile, dan akan panic kalau bagian itu dijalankan.
```rust
fn hitung_diskon(_harga: u32) -> u32 {
    todo!("rumus diskon belum diputuskan")
}

fn main() {
    println!("Mulai");
    println!("{}", hitung_diskon(1000));
}
```
Output:
```
Mulai

thread 'main' (12345) panicked at src/main.rs:2:5:
not yet implemented: rumus diskon belum diputuskan
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
Sangat berguna saat merancang program: tulis semua kerangka function dengan `todo!()`, lalu isi satu per satu. Compiler tidak protes soal tipe return, karena `todo!` boleh berdiri di tempat tipe apa pun.

### `unimplemented!` dan `unreachable!`
```rust
fn nama_hari(nomor: u32) -> &'static str {
    match nomor % 7 {
        0 => "Minggu",
        1 => "Senin",
        2 => "Selasa",
        3 => "Rabu",
        4 => "Kamis",
        5 => "Jumat",
        6 => "Sabtu",
        _ => unreachable!("sisa bagi 7 pasti 0 sampai 6"),
    }
}

fn ekspor_pdf() {
    unimplemented!("ekspor PDF tidak didukung di versi ini")
}

fn main() {
    println!("{}", nama_hari(10));
    ekspor_pdf();
}
```
Output:
```
Rabu

thread 'main' (12345) panicked at src/main.rs:15:5:
not implemented: ekspor PDF tidak didukung di versi ini
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
| Macro | Arti | Pesan panic |
|---|---|---|
| `todo!()` | "Akan dikerjakan nanti" | `not yet implemented` |
| `unimplemented!()` | "Memang tidak/belum didukung" | `not implemented` |
| `unreachable!()` | "Baris ini **mustahil** tercapai. Kalau tercapai, berarti ada bug" | `internal error: entered unreachable code` |

Pada `nama_hari`, `match` wajib lengkap (Day 8). Kita tahu `nomor % 7` pasti 0 sampai 6, tapi compiler tidak tahu, jadi kita butuh cabang `_`. `unreachable!` menjelaskan maksud kita dengan jujur.

### `dbg!`: alat debug cepat
`dbg!` mencetak **file, baris, kode, dan nilainya**, lalu **mengembalikan nilai itu**, jadi bisa diselipkan di tengah perhitungan.
```rust
fn main() {
    let x = 5;
    let y = dbg!(x * 2) + 1;
    dbg!(y);
}
```
Output:
```
[src/main.rs:3:13] x * 2 = 10
[src/main.rs:4:5] y = 11
```
> 💡 `dbg!` mencetak ke stderr dan dimaksudkan untuk sementara saja. Hapus setelah bug-nya ketemu.

### `matches!`: cek pola, hasilnya bool
```rust
#[derive(Debug)]
enum Status {
    Aktif,
    Libur,
    Keluar,
}

fn main() {
    let semua = [Status::Aktif, Status::Libur, Status::Keluar];
    for s in &semua {
        let masih_karyawan = matches!(s, Status::Aktif | Status::Libur);
        println!("{:?} masih karyawan? {}", s, masih_karyawan);
    }

    let nilai = 85;
    println!("Lulus? {}", matches!(nilai, 75..=100));
}
```
Output:
```
Aktif masih karyawan? true
Libur masih karyawan? true
Keluar masih karyawan? false
Lulus? true
```
`matches!(nilai, pola)` adalah singkatan dari `match nilai { pola => true, _ => false }`.

### `include_str!`, `env!`, `concat!`
Macro-macro ini bekerja **saat compile**:
| Macro | Fungsi | Contoh |
|---|---|---|
| `include_str!("file")` | Memasukkan isi file teks ke dalam program sebagai `&'static str`. Path-nya relatif terhadap file `.rs` yang memanggil | `const PUISI: &str = include_str!("puisi.txt");` |
| `env!("NAMA")` | Mengambil environment variable **saat compile**. Cargo menyediakan beberapa, misalnya nama dan versi project | `env!("CARGO_PKG_VERSION")` |
| `concat!(...)` | Menggabungkan literal menjadi satu `&'static str` | `concat!("Rust", " ", 2024)` |

```rust
const PUISI: &str = include_str!("puisi.txt");

fn main() {
    let nama = env!("CARGO_PKG_NAME");
    let versi = env!("CARGO_PKG_VERSION");
    println!("{nama} versi {versi}");
    println!("{}", concat!("Rust", " ", 2024, "!"));

    println!("Jumlah baris puisi: {}", PUISI.lines().count());
    print!("{PUISI}");
}
```
Dengan file `src/puisi.txt` berisi:
```
Rust itu kepiting
Compiler-nya cerewet
Tapi baik hati
```
Output (di project `D13-Error-Lifetime-Macro`):
```
d13_error_lifetime_macro versi 0.1.0
Rust 2024!
Jumlah baris puisi: 3
Rust itu kepiting
Compiler-nya cerewet
Tapi baik hati
```
Kalau `puisi.txt` tidak ada, programnya **tidak bisa di-compile** sama sekali (`couldn't read ...`). Bandingkan dengan `fs::read_to_string` di bagian 1.5 yang membaca file **saat program jalan** dan mengembalikan `Result`.

### 5.4 Macro pertamamu dengan macro_rules
Macro sendiri dibuat dengan `macro_rules!`. Ini yang paling sederhana:
```rust
macro_rules! sapa {
    () => {
        println!("Halo dari macro!");
    };
}

fn main() {
    sapa!();
    sapa!();
}
```
Output:
```
Halo dari macro!
Halo dari macro!
```

### Membedah kodenya
```
macro_rules! sapa {          ← buat macro bernama `sapa` (tanpa ! saat mendefinisikan)
    () => {                  ← POLA: kalau dipanggil dengan isi kosong...
        println!("...");     ← HASIL: ...ganti dengan kode ini
    };                       ← akhir satu aturan
}
```
Setiap aturan berbentuk **`(pola) => { hasil };`**. Saat compile, `sapa!();` di `main` **diganti** dengan `println!("Halo dari macro!");`. Seperti fitur "cari dan ganti" di text editor, tapi jauh lebih pintar.

> ⚠️ Macro harus **ditulis di atas** tempat ia dipakai (berbeda dengan function yang urutannya bebas). Kalau tidak, muncul error `cannot find macro sapa in this scope` dengan saran `consider moving the definition of sapa before this call`.

### 5.5 Macro dengan argumen
Untuk menerima argumen, pola memakai **variabel macro** yang diawali `$`:
```rust
macro_rules! kuadrat {
    ($x:expr) => {
        $x * $x
    };
}

macro_rules! cetak_nilai {
    ($x:expr) => {
        println!("{} = {:?}", stringify!($x), $x);
    };
}

fn main() {
    println!("{}", kuadrat!(7));
    println!("{}", kuadrat!(2 + 3));
    cetak_nilai!(10 * 4);
    cetak_nilai!("rust".to_uppercase());
    cetak_nilai!(kuadrat!(3));
}
```
Output:
```
49
25
10 * 4 = 40
"rust".to_uppercase() = "RUST"
kuadrat!(3) = 9
```
| Bagian | Arti |
|---|---|
| `$x` | Nama variabel macro (bebas, asal diawali `$`) |
| `:expr` | **Jenis** potongan kode yang diterima. `expr` = *expression*, sesuatu yang menghasilkan nilai |
| `$x * $x` | Di bagian hasil, `$x` diganti dengan kode yang dikirim |
| `stringify!($x)` | Macro bawaan yang mengubah **kode** menjadi **teks**, tanpa menjalankannya |

Perhatikan `kuadrat!(2 + 3)` menghasilkan `25`, bukan `2 + 3 * 2 + 3 = 11`. Rust memperlakukan `$x:expr` sebagai **satu kesatuan**, seolah diberi kurung: `(2 + 3) * (2 + 3)`. Ini salah satu cara macro Rust lebih aman daripada macro di bahasa C.

Kalau argumennya tidak cocok dengan pola:
```rust
macro_rules! sapa {
    ($nama:expr) => {
        println!("Halo, {}!", $nama);
    };
}

fn main() {
    sapa!("Komang", "Bali");
}
```
```
error: no rules expected `,`
 --> src/main.rs:8:19
  |
1 | macro_rules! sapa {
  | ----------------- when calling this macro
...
8 |     sapa!("Komang", "Bali");
  |                   ^ no rules expected this token in macro call
```

### 5.6 Jenis-jenis fragment
Jenis potongan kode setelah `:` disebut **fragment specifier**. Yang paling sering dipakai:
| Fragment | Menerima | Contoh yang cocok |
|---|---|---|
| `expr` | Expression (menghasilkan nilai) | `5`, `a + b`, `hitung(3)`, `"teks"` |
| `ident` | Nama (identifier) | `halo`, `Siswa`, `total` |
| `ty` | Tipe data | `u8`, `String`, `Vec<i32>` |
| `literal` | Nilai literal saja | `5`, `"hip"`, `true`, `'a'` |
| `tt` | *Token tree*: satu token apa pun, atau satu grup dalam kurung | `+`, `x`, `(a b c)` |
| `pat` | Pola seperti di `match` | `Some(x)`, `1..=5` |
| `block` | Blok kode | `{ println!("a"); }` |

Contoh `ident` dan `ty`:
```rust
macro_rules! buat_fungsi {
    ($nama:ident) => {
        fn $nama() {
            println!("Function {} dipanggil", stringify!($nama));
        }
    };
}

buat_fungsi!(halo);
buat_fungsi!(selamat_pagi);

macro_rules! maks_dari_tipe {
    ($t:ty) => {
        println!("{} maksimal: {}", stringify!($t), <$t>::MAX);
    };
}

fn main() {
    halo();
    selamat_pagi();
    maks_dari_tipe!(u8);
    maks_dari_tipe!(i32);
}
```
Output:
```
Function halo dipanggil
Function selamat_pagi dipanggil
u8 maksimal: 255
i32 maksimal: 2147483647
```
`buat_fungsi!(halo)` **membuat function baru** bernama `halo`. Ini hal yang mustahil dilakukan function biasa.

### 5.7 Beberapa aturan dalam satu macro
Satu macro boleh punya banyak aturan. Rust mencoba aturan **dari atas ke bawah** dan memakai yang **pertama cocok**, mirip `match`.
```rust
macro_rules! sapa {
    () => {
        println!("Halo, siapa pun kamu!");
    };
    ($nama:expr) => {
        println!("Halo, {}!", $nama);
    };
    ($nama:expr, $kota:expr) => {
        println!("Halo, {} dari {}!", $nama, $kota);
    };
}

fn main() {
    sapa!();
    sapa!("Komang");
    sapa!("Budi", "Bandung");
}
```
Output:
```
Halo, siapa pun kamu!
Halo, Komang!
Halo, Budi dari Bandung!
```
Inilah cara macro menerima jumlah argumen yang berbeda-beda.

### 5.8 Pengulangan
Bagaimana kalau jumlah argumennya **bebas**, seperti `vec![1, 2, 3, 4, 5]`? Pakai **pengulangan**:
```
$( ... ),*     ← ulangi pola di dalam kurung, dipisah koma, NOL kali atau lebih
$( ... ),+     ← sama, tapi minimal SATU kali
$( ... )?      ← boleh ada, boleh tidak (nol atau satu kali)
```
Tanda di antara `)` dan `*` (di sini koma) adalah **pemisah**. Di bagian hasil, `$( ... )*` artinya "ulangi kode ini untuk setiap argumen".
```rust
macro_rules! jumlah {
    () => { 0 };
    ($($x:expr),+ $(,)?) => {
        0 $(+ $x)+
    };
}

macro_rules! daftar {
    ($($item:expr),* $(,)?) => {{
        #[allow(unused_mut)]
        let mut v = Vec::new();
        $(
            v.push($item);
        )*
        v
    }};
}

fn main() {
    println!("{}", jumlah!());
    println!("{}", jumlah!(5));
    println!("{}", jumlah!(1, 2, 3));
    println!("{}", jumlah!(10, 20, 30, 40,));

    let buah = daftar!["apel", "jeruk", "mangga"];
    println!("{:?}", buah);
    let kosong: Vec<i32> = daftar![];
    println!("{:?}", kosong);
}
```
Output:
```
0
5
6
100
["apel", "jeruk", "mangga"]
[]
```

### Membedah `jumlah!`
| Bagian | Arti |
|---|---|
| `$($x:expr),+` | Satu atau lebih expression, dipisah koma. Setiap expression bernama `$x` |
| `$(,)?` | Boleh ada koma di akhir, boleh tidak. Itu sebabnya `jumlah!(10, 20, 30, 40,)` tetap jalan |
| `0 $(+ $x)+` | Untuk setiap `$x`, tulis `+ $x`. Jadi `jumlah!(1, 2, 3)` menjadi `0 + 1 + 2 + 3` |

### Membedah `daftar!`
- Kurung **ganda** `{{ ... }}`: kurung luar adalah bagian dari aturan macro, kurung dalam membuat **blok** yang menghasilkan nilai (`v` di baris terakhir). Tanpa kurung dalam, `let mut v` tidak bisa dipakai sebagai nilai.
- `daftar!["apel", "jeruk", "mangga"]` dibuka menjadi:
```rust
{
    let mut v = Vec::new();
    v.push("apel");
    v.push("jeruk");
    v.push("mangga");
    v
}
```
- `#[allow(unused_mut)]`: untuk `daftar![]` yang kosong, tidak ada `push`, sehingga `mut` tidak terpakai dan compiler memberi warning. Attribute dari bagian 3 menyelesaikannya.

> 💡 Pola pengulangan juga bisa berisi lebih dari satu variabel, misalnya `$($kunci:expr => $nilai:expr),*` untuk membuat macro pengisi `HashMap` dengan gaya `"apel" => 10, "jeruk" => 5`. Coba di latihan mini!

### 5.9 Macro yang membuat struct
Macro bisa membuat struct lengkap dengan `derive`:
```rust
macro_rules! buat_struct {
    ($nama:ident { $($field:ident : $tipe:ty),* $(,)? }) => {
        #[derive(Debug)]
        struct $nama {
            $($field: $tipe),*
        }
    };
}

buat_struct!(Siswa {
    nama: String,
    umur: u32,
    nilai: f64,
});

buat_struct!(Titik { x: i32, y: i32 });

fn main() {
    let s = Siswa {
        nama: String::from("Komang"),
        umur: 17,
        nilai: 88.5,
    };
    println!("{:?}", s);
    println!("{} berumur {} dengan nilai {}", s.nama, s.umur, s.nilai);

    let t = Titik { x: 3, y: -2 };
    println!("{:?}", t);
    println!("x + y = {}", t.x + t.y);
}
```
Output:
```
Siswa { nama: "Komang", umur: 17, nilai: 88.5 }
Komang berumur 17 dengan nilai 88.5
Titik { x: 3, y: -2 }
x + y = 1
```
Contoh ini hanya untuk menunjukkan kemampuan macro. Di kode sungguhan, menulis struct biasa jauh lebih mudah dibaca.

### 5.10 Tempat menaruh macro dan macro_export
Untuk program kecil, tulis macro di bagian atas `main.rs`. Kalau macro-nya banyak, pindahkan ke module sendiri (ingat module di Day 9). Supaya macro bisa dipakai dari module lain, tambahkan `#[macro_export]`. Macro itu lalu tersedia di **akar crate** dan bisa dipanggil dengan `crate::nama!()`.

```rust
// src/macros.rs
#[macro_export]
macro_rules! garis {
    () => {
        println!("{}", "=".repeat(20));
    };
}
```
Di `main.rs` cukup tulis `mod macros;`, lalu `garis!();` bisa dipanggil di `main`, dan module lain bisa memanggilnya dengan `crate::garis!();`.

> 💡 `#[macro_export]` juga yang membuat macro dari **library** (crate lain) bisa kamu pakai. `vec!` dan `println!` sendiri diekspor dengan cara serupa dari library standar Rust.

### 5.11 Hygiene: macro tidak mengotori variabelmu
Macro Rust bersifat **hygienic** (higienis, bersih): variabel yang dibuat **di dalam** macro tidak bisa "bocor" keluar, dan tidak bisa bertabrakan dengan variabel milikmu.
```rust
macro_rules! buat_variabel {
    () => {
        let rahasia = 42;
    };
}

fn main() {
    buat_variabel!();
    println!("{}", rahasia);
}
```
```
error[E0425]: cannot find value `rahasia` in this scope
 --> src/main.rs:9:20
  |
9 |     println!("{}", rahasia);
  |                    ^^^^^^^ not found in this scope
  |
help: an identifier with the same name is defined here, but is not accessible due to macro hygiene
```
Analogi: macro seperti tukang yang bekerja di **ruangan tertutup**. Alat yang ia bawa masuk tidak tercampur dengan barang-barangmu. Karena itu, macro bisa memakai nama variabel seperti `hasil` atau `v` di dalamnya tanpa takut menimpa variabel `hasil` milikmu.
```rust
macro_rules! dobel {
    ($x:expr) => {{
        let hasil = $x * 2;
        hasil
    }};
}

fn main() {
    let hasil = 100;
    let a = dobel!(hasil);
    println!("hasil = {hasil}, a = {a}");
}
```
Output:
```
hasil = 100, a = 200
```
`hasil` di dalam macro dan `hasil` di `main` dianggap dua variabel **berbeda**, walaupun namanya sama.

### 5.12 Melihat hasil macro dengan cargo expand
Ingin melihat kode apa yang sebenarnya dihasilkan sebuah macro? Ada tool tambahan bernama **cargo-expand**:
```bash
cargo install cargo-expand
cargo expand
```
`cargo expand` menampilkan seluruh kode `main.rs` setelah semua macro dibuka, termasuk `println!`, yang ternyata cukup panjang. Tool ini membutuhkan toolchain *nightly* (versi Rust eksperimental), dan akan menawarkan cara memasangnya. Ini **opsional**, cukup tahu bahwa alatnya ada.

### 5.13 Procedural macro (konsep saja)
`macro_rules!` disebut **declarative macro** (macro berbasis pola). Rust punya jenis kedua yang lebih kuat: **procedural macro**. Procedural macro adalah program Rust kecil yang **membaca kode dan menulis kode baru**.

Kamu sudah memakainya tanpa sadar:
| Jenis | Bentuk | Contoh |
|---|---|---|
| Derive macro | `#[derive(...)]` | `#[derive(Debug, Clone, PartialEq)]` |
| Attribute macro | `#[nama]` di atas item | `#[tokio::main]` (Week 3) |
| Function-like macro | `nama!(...)` | `sqlx::query!(...)` (Week 4) |

Saat kamu menulis `#[derive(Debug)]`, sebuah procedural macro membaca struct-mu lalu **menulis `impl Debug` untukmu**. Di Week 3 kamu akan memakai `#[derive(Serialize, Deserialize)]` dari library **serde** untuk mengubah struct menjadi JSON dan sebaliknya, juga lewat procedural macro.

Membuat procedural macro sendiri itu topik lanjutan. Untuk sekarang, cukup paham **cara memakainya**.

### ⚠️ Kesalahan umum
| Masalah | Pesan error | Perbaikan |
|---|---|---|
| Memanggil macro sebelum ditulis | `cannot find macro ... in this scope` | Pindahkan `macro_rules!` ke atas pemanggilnya |
| Jumlah/bentuk argumen tidak cocok | `no rules expected ...` | Cek pola macro, atau tambahkan aturan baru |
| Lupa `$` di pola atau hasil | Macro tidak mengganti apa pun, atau `cannot find value x` | Selalu tulis `$x` |
| Lupa jenis fragment, misalnya `($x) =>` | `missing fragment specifier` | Tulis `($x:expr) =>` |
| Macro menghasilkan beberapa statement tapi dipakai sebagai nilai | Error tipe atau `expected expression` | Bungkus dengan kurung ganda `{{ ... }}` |
| Memakai variabel dari dalam macro di luar macro | `E0425 cannot find value` (karena hygiene) | Kembalikan nilainya sebagai hasil macro |
| `todo!()` tertinggal di kode | Panic `not yet implemented` saat jalan | Cari semua `todo!` sebelum menganggap kode selesai |

### ✍️ Latihan mini
1. Pakai `dbg!` untuk melihat nilai di tengah sebuah rantai perhitungan, misalnya `let total = dbg!(harga * jumlah) - diskon;`.
2. Buat kerangka 3 function dengan `todo!()`, pastikan program bisa di-compile, lalu isi satu per satu.
3. Buat macro `maks!` dengan dua aturan: `maks!(a)` menghasilkan `a`, dan `maks!(a, b)` menghasilkan yang lebih besar.
4. Buat macro `kali_semua!` yang menerima angka sebanyak apa pun dan mengalikan semuanya. `kali_semua!(2, 3, 4)` harus menghasilkan `24`. (Petunjuk: tiru `jumlah!`, mulai dari `1`.)
5. Buat macro `cetak_semua!` yang mencetak setiap argumennya di baris sendiri, dengan nomor urut: `cetak_semua!("a", "b")` mencetak `- a` lalu `- b`.
6. Buat macro `buat_getter!` yang menerima nama function dan sebuah angka, lalu membuat function yang mengembalikan angka itu: `buat_getter!(umur_minimal, 17);` lalu `umur_minimal()` menghasilkan `17`.

---

## 6. Rangkuman

| Topik | Inti |
|---|---|
| Dua jenis error | **panic** untuk bug/keadaan darurat (program berhenti), **`Result`** untuk kegagalan yang bisa diperkirakan |
| `panic!` | Menghentikan program dengan pesan. Tepat untuk bug, test, dan prototipe |
| `Result<T, E>` | Enum `Ok(T)` atau `Err(E)`. Seperti `Option`, tapi kegagalannya membawa **alasan** |
| Menangani Result | `match` (lengkap), `if let` (satu kemungkinan), `unwrap_or` / `unwrap_or_else` (nilai cadangan) |
| `unwrap` / `expect` | Buka paksa, panic kalau `Err`. Hanya untuk test, contoh, atau yang pasti berhasil |
| `map` / `map_err` | Mengubah isi `Ok` / isi `Err` |
| `ok()` / `ok_or()` | `Result` jadi `Option` / `Option` jadi `Result` |
| Operator `?` | Kalau `Ok` ambil isinya, kalau `Err` langsung `return Err(e.into())`. Hanya di function yang mengembalikan `Result`/`Option` |
| `main` dengan Result | `fn main() -> Result<(), E>`, akhiri dengan `Ok(())`. Error dicetak dengan Debug |
| Error sendiri | `enum` dengan `#[derive(Debug)]`, `impl Display`, dan `impl std::error::Error` |
| `impl From` | Membuat `?` mengubah error lain ke error-mu secara otomatis |
| `Box<dyn Error>` | Penampung semua jenis error. Praktis untuk `main` dan program kecil |
| Test dan Result | Bandingkan dengan `Ok(...)`/`Err(...)`, pakai `.is_err()`, atau test `-> Result<(), E>` dengan `?` |
| Lifetime | Label hubungan umur antar reference. **Tidak memperpanjang umur** apa pun |
| `'a` di function | "Hasil boleh dipakai selama input berlabel `'a` masih hidup" |
| Elision | Rust menebak lifetime kalau hanya ada satu input reference, atau ada `&self` |
| Struct dengan reference | `struct Kutipan<'a> { teks: &'a str }`, struct tidak boleh hidup lebih lama dari datanya |
| `'static` | Hidup sepanjang program. String literal bertipe `&'static str` |
| Saran pemula | Ragu soal lifetime? Pakai `String` |
| Attribute | `#[...]` untuk item di bawahnya, `#![...]` untuk seluruh file |
| Lint | `allow`, `warn`, `deny`. Nama lint ada di baris `note` pesan warning |
| Attribute lain | `deprecated`, `must_use`, `ignore`, `cfg`, `inline`. Doc comment `///` juga attribute |
| `static` | Satu lokasi memori tetap, hidup sepanjang program, tipe wajib ditulis |
| `static` vs `const` | `const` disalin ke setiap pemakai. **Pakai `const` dulu** |
| `static mut` | Unsafe dan ditolak di edisi 2024. Pakai struct atau atomic |
| Macro | Kode yang menulis kode saat compile. Bisa menerima jumlah argumen bebas |
| Macro bawaan baru | `todo!`, `unimplemented!`, `unreachable!`, `dbg!`, `matches!`, `include_str!`, `env!`, `concat!` |
| `macro_rules!` | Aturan `(pola) => { hasil };`, variabel `$x:expr`, dicoba dari atas ke bawah |
| Pengulangan | `$( ... ),*` (nol atau lebih), `$( ... ),+` (satu atau lebih), `$( ... )?` (opsional) |
| Hygiene | Variabel di dalam macro tidak bocor dan tidak bertabrakan dengan variabelmu |
| Procedural macro | `#[derive(...)]` dan kawan-kawan. Akan sering dipakai bersama serde |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Apa beda error **recoverable** dan **unrecoverable**? Beri satu contoh masing-masing.
2. Tulis ulang `let x = a.parse::<i32>()?;` dalam bentuk `match`.
3. Kenapa `?` tidak bisa dipakai di `fn main()` biasa?
4. Apa beda `unwrap_or(0)` dan `unwrap_or_else(|e| ...)`?
5. Kenapa kode berikut error, padahal `parse` dan function-nya sama-sama mengembalikan `Result`? `fn f(s: &str) -> Result<i32, String> { let x: i32 = s.parse()?; Ok(x) }`
6. Tiga hal apa yang biasanya dibuat untuk tipe error sendiri, dan satu lagi supaya bisa dipakai dengan `?` dari `ParseIntError`?
7. Apakah `'a` membuat sebuah variabel hidup lebih lama? Lalu apa gunanya?
8. Kenapa `fn terpanjang(a: &str, b: &str) -> &str` error, sedangkan `fn kata_pertama(s: &str) -> &str` tidak?
9. Apa beda `#[allow(dead_code)]` dan `#![allow(dead_code)]`?
10. Kenapa `teks.trim();` (tanpa menyimpan hasilnya) memunculkan warning?
11. Apa beda `const` dan `static`? Mana yang sebaiknya dipilih lebih dulu?
12. Kenapa `println!` harus berupa macro, bukan function?
13. Apa hasil `kuadrat!(2 + 3)` dengan `macro_rules! kuadrat { ($x:expr) => { $x * $x }; }`, dan kenapa?

<details>
<summary>Lihat jawaban</summary>

1. **Recoverable**: kegagalan yang bisa diperkirakan dan ditangani, misalnya user mengetik huruf saat diminta angka (pakai `Result`). **Unrecoverable**: keadaan yang tidak bisa dilanjutkan, biasanya karena bug, misalnya index di luar batas (panic).
2. Bentuk `match`-nya:
```rust
let x = match a.parse::<i32>() {
    Ok(angka) => angka,
    Err(e) => return Err(e.into()),
};
```
3. Karena saat gagal, `?` melakukan `return Err(...)`, padahal `main` biasa mengembalikan `()` dan tidak bisa mengembalikan error. Solusinya `fn main() -> Result<(), ...>`.
4. `unwrap_or(0)` selalu menyiapkan nilai `0`, bahkan saat hasilnya `Ok`. `unwrap_or_else` menjalankan closure **hanya** saat `Err`, dan closure itu menerima error-nya.
5. Karena tipe error-nya berbeda: `parse` memberi `ParseIntError`, sedangkan function menjanjikan `String`. Tidak ada `impl From<ParseIntError> for String`, jadi `?` tidak tahu cara mengubahnya. Perbaiki dengan `map_err` atau tipe error sendiri yang punya `impl From`.
6. `#[derive(Debug)]`, `impl fmt::Display`, dan `impl std::error::Error`. Tambahan untuk `?`: `impl From<ParseIntError> for ErrorKu`.
7. Tidak. `'a` hanya **label** yang menjelaskan hubungan: misalnya "hasil function hanya valid selama kedua input masih hidup". Compiler memakai label ini untuk menolak kode yang memakai reference setelah datanya dibuang.
8. `terpanjang` punya **dua** input reference, jadi Rust tidak tahu hasilnya dipinjam dari yang mana. `kata_pertama` hanya punya **satu** input reference, jadi aturan elision langsung menyimpulkan hasilnya dipinjam dari `s`.
9. `#[allow(dead_code)]` (outer) berlaku untuk item tepat di bawahnya saja. `#![allow(dead_code)]` (inner) berlaku untuk item yang membungkusnya, misalnya seluruh file kalau ditulis di baris pertama.
10. Karena `trim` diberi `#[must_use]`: ia tidak mengubah `teks`, melainkan mengembalikan potongan baru. Membuang hasilnya hampir pasti kesalahan.
11. `const` disalin ke setiap tempat yang memakainya dan tidak punya alamat tetap. `static` punya satu lokasi memori tetap yang hidup sepanjang program. Pilih `const` lebih dulu.
12. Karena `println!` menerima jumlah argumen yang berubah-ubah, dan mengecek kecocokan `{}` dengan argumennya saat compile. Function biasa tidak bisa melakukan keduanya.
13. `25`. Fragment `$x:expr` diperlakukan sebagai satu kesatuan, seperti `(2 + 3) * (2 + 3)`, bukan `2 + 3 * 2 + 3`.

</details>

---

## 7. Challenge

### 🟡 Parser Perintah
Buat program yang mengubah **teks perintah** dari user menjadi **enum `Perintah`**, dengan error yang jelas kalau perintahnya salah. Program ini adalah fondasi untuk **Boss Todo CLI** besok (Day 14): besok kamu tinggal menambahkan penyimpanan todo-nya.

Kerjakan di project `D13-Error-Lifetime-Macro` (atau project baru `parser_perintah`).

**Tipe yang harus dibuat:**
```rust
#[derive(Debug, PartialEq)]
enum Perintah {
    Tambah(String),
    Selesai(u32),
    Hapus(u32),
    Daftar,
    Keluar,
}

#[derive(Debug, PartialEq)]
enum ParseError {
    Kosong,
    PerintahTakDikenal(String),
    IdTidakValid(String),
    ArgumenKurang(&'static str),
}
```
`ArgumenKurang` menyimpan **nama** argumen yang kurang, misalnya `"id"` atau `"judul todo"`. Karena nama itu selalu string literal yang kamu tulis sendiri, tipenya cukup `&'static str` (bagian 2.9).

**Function utama:**
```rust
fn parse(input: &str) -> Result<Perintah, ParseError>
```

**Aturan parsing:**
| Input | Hasil |
|---|---|
| `tambah Beli susu` | `Ok(Perintah::Tambah("Beli susu"))` |
| `  tambah   Belajar Rust  ` | `Ok(Perintah::Tambah("Belajar Rust"))` (spasi di pinggir dibuang) |
| `tambah` | `Err(ParseError::ArgumenKurang("judul todo"))` |
| `selesai 3` | `Ok(Perintah::Selesai(3))` |
| `selesai abc` | `Err(ParseError::IdTidakValid("abc"))` |
| `hapus 10` | `Ok(Perintah::Hapus(10))` |
| `hapus -1` | `Err(ParseError::IdTidakValid("-1"))` |
| `hapus` | `Err(ParseError::ArgumenKurang("id"))` |
| `daftar` | `Ok(Perintah::Daftar)` |
| `DAFTAR` | `Ok(Perintah::Daftar)` (huruf besar/kecil tidak masalah) |
| `keluar` | `Ok(Perintah::Keluar)` |
| (kosong atau hanya spasi) | `Err(ParseError::Kosong)` |
| `terbang ke bulan` | `Err(ParseError::PerintahTakDikenal("terbang"))` |

**Pesan error (`impl Display` untuk `ParseError`):**
| Error | Pesan |
|---|---|
| `Kosong` | `perintah kosong, ketik sesuatu` |
| `PerintahTakDikenal("terbang")` | `perintah 'terbang' tidak dikenal` |
| `IdTidakValid("abc")` | `'abc' bukan id yang valid (harus angka positif)` |
| `ArgumenKurang("id")` | `argumen kurang: id wajib diisi` |

**Contoh sesi:**
```
=== Parser Perintah ===
Perintah: tambah <judul>, selesai <id>, hapus <id>, daftar, keluar
> tambah Beli susu
✅ Tambah("Beli susu"): menambah todo "Beli susu"
> selesai 3
✅ Selesai(3): menandai todo #3 selesai
> hapus abc
❌ Error: 'abc' bukan id yang valid (harus angka positif)
> tambah
❌ Error: argumen kurang: judul todo wajib diisi
>
❌ Error: perintah kosong, ketik sesuatu
> terbang ke bulan
❌ Error: perintah 'terbang' tidak dikenal
> daftar
✅ Daftar: menampilkan semua todo
> hapus
❌ Error: argumen kurang: id wajib diisi
> SELESAI 12
✅ Selesai(12): menandai todo #12 selesai
> keluar
👋 Sampai jumpa!
```

**Syarat:**
- `ParseError` punya `impl fmt::Display` dan `impl std::error::Error`
- `parse` memakai operator `?` minimal sekali (misalnya untuk mem-parse id), dibantu `map_err` atau `impl From`
- Buat function `jelaskan(perintah: &Perintah) -> String` yang menghasilkan teks seperti `menambah todo "Beli susu"`
- `main` berisi **loop REPL** (*Read-Eval-Print Loop*: baca input, proses, cetak hasil, ulangi) yang berhenti saat `keluar`
- **Tidak boleh ada `unwrap()` atau `expect()`** di luar test. Error dari `read_line` dan `flush` juga harus ditangani (petunjuk: `fn main() -> io::Result<()>` dan `?`)
- Buat macro `cek_perintah!` untuk mempersingkat test, misalnya `cek_perintah!("daftar" => Ok(Perintah::Daftar));`
- Minimal **8 unit test** di `#[cfg(test)] mod tests`, mencakup semua baris tabel aturan parsing di atas, dan minimal satu test berbentuk `-> Result<(), ParseError>` yang memakai `?`
- `cargo test` lulus semua
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**

**Petunjuk:**
- Mulai dengan `let input = input.trim();`, lalu cek `input.is_empty()`.
- Untuk memisahkan kata pertama dari sisanya, pakai `input.split_once(' ')`. Hasilnya `Option<(&str, &str)>`: `Some(("tambah", "Beli susu"))`, atau `None` kalau tidak ada spasi (misalnya `"daftar"`). Jangan lupa `.trim()` bagian sisanya.
- Untuk huruf besar/kecil: `match kata.to_lowercase().as_str() { "tambah" => ..., ... }`.
- Buat function bantu `fn parse_id(teks: &str) -> Result<u32, ParseError>` yang mengembalikan `ArgumenKurang("id")` kalau teks kosong, dan memakai `teks.parse::<u32>().map_err(|_| ParseError::IdTidakValid(teks.to_string()))` untuk sisanya. Di `parse`, cukup tulis `Ok(Perintah::Selesai(parse_id(sisa)?))`.
- Kenapa `map_err` lebih cocok daripada `impl From<ParseIntError>` di sini? Karena `IdTidakValid` perlu menyimpan **teks aslinya** (`"abc"`), sedangkan `ParseIntError` tidak menyimpannya.
- Kerangka REPL:
```rust
fn main() -> io::Result<()> {
    loop {
        print!("> ");
        io::stdout().flush()?;

        let mut baris = String::new();
        let terbaca = io::stdin().read_line(&mut baris)?;
        if terbaca == 0 {
            break; // input habis (Ctrl+D di macOS/Linux, Ctrl+Z lalu Enter di Windows)
        }

        match parse(&baris) {
            Ok(Perintah::Keluar) => break,
            Ok(perintah) => println!("✅ {:?}: {}", perintah, jelaskan(&perintah)),
            Err(e) => println!("❌ Error: {e}"),
        }
    }
    Ok(())
}
```
  Kamu butuh `use std::io::{self, Write};` di baris paling atas.
- Macro `cek_perintah!` bisa ditulis di dalam `mod tests`:
```rust
macro_rules! cek_perintah {
    ($input:expr => $hasil:expr) => {
        assert_eq!(parse($input), $hasil, "input: {:?}", $input);
    };
}
```
  Argumen ketiga dan seterusnya di `assert_eq!` adalah pesan tambahan yang muncul kalau test gagal, jadi kamu langsung tahu input mana yang bermasalah.

**Bonus:**
- Ubah `cek_perintah!` supaya bisa menerima banyak kasus sekaligus dengan pengulangan `$( ... ),+`, sehingga satu test bisa berisi beberapa baris `"input" => hasil,`.
- Tambahkan perintah `ubah <id> <judul baru>` dengan varian `Ubah(u32, String)`. Error apa saja yang mungkin muncul?
- Tambahkan perintah `bantuan` yang mencetak daftar perintah.
- Tambahkan `#[must_use]` pada `parse`, lalu coba panggil `parse("daftar");` tanpa memakai hasilnya. Warning apa yang muncul?
- Buat penghitung `static PERINTAH_VALID: AtomicU32` yang bertambah setiap kali perintah valid dimasukkan, lalu cetak totalnya saat `keluar`.

---

⬅️ **Sebelumnya: [Day 12: Collection & Iterator](../D12-Collection-Iterator/README.md)**

➡️ **Selanjutnya: [Day 14: Smart Pointer](../D14-Smart-Pointer/README.md)**
