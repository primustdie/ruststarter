# 🦀 Day 06: Function & Ownership

> **Target hari ini:** kamu bisa memecah program menjadi function-function kecil yang rapi dan punya unit test, lalu memahami **ownership**: aturan Rust tentang siapa yang "memiliki" sebuah data dan kapan data itu dibersihkan dari memori.
>
> ⏱️ Perkiraan waktu: 5–6 jam. Ini hari yang **berat** 🔴, jadi sangat disarankan dipecah menjadi 2 hari: hari pertama bagian 1 (Function), hari kedua bagian 2 dan 3 (Ownership).

> 💡 Ownership adalah konsep yang membuat Rust berbeda dari bahasa lain. Hampir semua orang bingung saat pertama kali bertemu konsep ini. Baca pelan-pelan, ketik semua contohnya, dan **sengaja buat error-nya**. Tidak apa-apa kalau baru benar-benar paham besok atau lusa.

## Daftar Isi
1. [Function](#1-function)
   - [1.1 Membuat dan memanggil function](#11-membuat-dan-memanggil-function)
   - [1.2 Aturan nama function](#12-aturan-nama-function)
   - [1.3 Parameter dan argumen](#13-parameter-dan-argumen)
   - [1.4 Mengembalikan nilai (return value)](#14-mengembalikan-nilai-return-value)
   - [1.5 Statement vs expression](#15-statement-vs-expression)
   - [1.6 Keluar lebih awal dengan return](#16-keluar-lebih-awal-dengan-return)
   - [1.7 Function memanggil function](#17-function-memanggil-function)
   - [1.8 Mengembalikan banyak nilai dengan tuple](#18-mengembalikan-banyak-nilai-dengan-tuple)
   - [1.9 Function tanpa nilai kembali (unit)](#19-function-tanpa-nilai-kembali-unit)
   - [1.10 Mengembalikan String dengan format](#110-mengembalikan-string-dengan-format)
   - [1.11 Recursion](#111-recursion)
   - [1.12 Testing function](#112-testing-function)
2. [Ownership](#2-ownership)
   - [2.1 Mengingat lagi stack dan heap](#21-mengingat-lagi-stack-dan-heap)
   - [2.2 Tiga aturan ownership](#22-tiga-aturan-ownership)
   - [2.3 Scope dan drop](#23-scope-dan-drop)
   - [2.4 Move (kepemilikan berpindah)](#24-move-kepemilikan-berpindah)
   - [2.5 Kenapa Rust melakukan move?](#25-kenapa-rust-melakukan-move)
   - [2.6 Clone (membuat salinan penuh)](#26-clone-membuat-salinan-penuh)
   - [2.7 Copy (tipe yang otomatis disalin)](#27-copy-tipe-yang-otomatis-disalin)
   - [2.8 Move vs Copy vs Clone](#28-move-vs-copy-vs-clone)
3. [Ownership di Function](#3-ownership-di-function)
   - [3.1 Mengirim String ke function](#31-mengirim-string-ke-function)
   - [3.2 Mengirim angka ke function](#32-mengirim-angka-ke-function)
   - [3.3 Return menyerahkan kepemilikan](#33-return-menyerahkan-kepemilikan)
   - [3.4 Pola "kembalikan lagi" yang merepotkan](#34-pola-kembalikan-lagi-yang-merepotkan)
   - [3.5 Clone sebagai jalan pintas](#35-clone-sebagai-jalan-pintas)
   - [3.6 Solusi yang lebih baik ada besok](#36-solusi-yang-lebih-baik-ada-besok)
4. [Rangkuman](#4-rangkuman)
5. [Challenge](#5-challenge)

---

## 1. Function

### 🤔 Apa itu?
**Function** adalah sekumpulan perintah yang **diberi nama**, sehingga bisa dipanggil (dijalankan) kapan saja hanya dengan menyebut namanya.

Bayangkan sebuah **mesin jus**:
```
   buah (input)  ──▶  [ MESIN JUS ]  ──▶  jus (output)
                      potong, blender,
                      saring
```
- Kamu **tidak perlu tahu** isi mesinnya setiap kali mau membuat jus. Cukup masukkan buah, tekan tombol.
- Mesin yang sama bisa dipakai **berkali-kali**, dengan buah yang **berbeda-beda**: mangga, jeruk, alpukat.
- Kalau ada yang salah dengan rasanya, kamu cukup memperbaiki **satu mesin**, bukan setiap gelas jus.

Function juga begitu: ada **input** (disebut *parameter*), ada **proses** (isi function), dan ada **output** (disebut *return value*).

Sebenarnya kamu sudah memakai function sejak Day 1:
- `fn main()` adalah function, tempat program mulai berjalan
- `.len()`, `.trim()`, `.to_uppercase()` yang kamu pakai di Day 4 juga function (lebih tepatnya *method*, yaitu function yang "menempel" pada sebuah nilai)

Hari ini kamu akan **membuat function sendiri**.

### Kenapa butuh function?
| Tanpa function | Dengan function |
|---|---|
| Kode yang sama ditulis berulang-ulang | Ditulis sekali, dipanggil berkali-kali |
| Kalau ada bug, harus diperbaiki di banyak tempat | Cukup diperbaiki di satu tempat |
| `main` jadi sangat panjang dan sulit dibaca | `main` pendek, nama function menjelaskan isinya |
| Sulit dites | Setiap function bisa dites sendiri-sendiri |

### 1.1 Membuat dan memanggil function

**Membuat** function = menulis resepnya. **Memanggil** function = benar-benar memasak resep itu.

```rust
fn main() {
    println!("Program dimulai");
    sapa();
    sapa();
    println!("Program selesai");
}

fn sapa() {
    println!("Halo! Selamat belajar Rust 🦀");
}
```
Output:
```
Program dimulai
Halo! Selamat belajar Rust 🦀
Halo! Selamat belajar Rust 🦀
Program selesai
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `fn` | Kata kunci untuk membuat function (*function*) |
| `sapa` | Nama function-nya |
| `()` | Tempat parameter (input). Kosong artinya function ini tidak butuh input |
| `{ ... }` | Isi function: perintah-perintah yang dijalankan saat function dipanggil |
| `sapa();` | **Memanggil** function: tulis namanya, diikuti `()` dan `;` |

### Alur program
Saat `sapa()` dipanggil, program "melompat" ke dalam function `sapa`, menjalankan isinya, lalu **kembali** ke baris setelah pemanggilan:
```
main mulai
  │  cetak "Program dimulai"
  ├──▶ sapa() ──▶ cetak "Halo!..." ──┐
  │◀─────────────────────────────────┘
  ├──▶ sapa() ──▶ cetak "Halo!..." ──┐
  │◀─────────────────────────────────┘
  │  cetak "Program selesai"
main selesai
```

### Contoh: menghindari kode berulang
Misalnya kamu mencetak struk belanja dengan garis pemisah:
```rust
fn cetak_garis() {
    println!("==============================");
}

fn main() {
    cetak_garis();
    println!("   STRUK BELANJA WARUNG BUDI");
    cetak_garis();
    println!("Nasi goreng           15000");
    println!("Es teh                 5000");
    cetak_garis();
    println!("Total                 20000");
    cetak_garis();
}
```
Output:
```
==============================
   STRUK BELANJA WARUNG BUDI
==============================
Nasi goreng           15000
Es teh                 5000
==============================
Total                 20000
==============================
```
Kalau besok garisnya mau diganti menjadi `------`, kamu cukup mengubah **satu baris** di dalam `cetak_garis`, bukan empat baris.

### Urutan penulisan tidak penting
Perhatikan contoh pertama: `sapa` ditulis **di bawah** `main`, tapi tetap bisa dipanggil dari `main`. Di Rust, urutan menulis function **bebas**. Compiler membaca seluruh file dulu sebelum menjalankan apa pun.

Yang penting: function itu **ada** di file (atau project) yang sama. Kebiasaan yang umum: `main` di paling atas, function lain di bawahnya.

> 💡 Program **selalu** mulai dari `main`, tidak peduli di mana `main` ditulis. Function lain hanya berjalan kalau **dipanggil**. Function yang tidak pernah dipanggil tidak akan pernah berjalan.

### 1.2 Aturan nama function
Nama function di Rust memakai gaya **snake_case**: semua huruf kecil, antar kata dipisah garis bawah `_`. Sama seperti nama variabel di Day 2.

| ✅ Benar | ❌ Hindari | Alasan |
|---|---|---|
| `hitung_luas` | `hitungLuas` | Gaya *camelCase*, bukan gaya Rust |
| `cetak_garis` | `CetakGaris` | Huruf besar di awal dipakai untuk hal lain (Day 8) |
| `is_genap` | `genap?` | Tanda `?` tidak boleh dipakai di nama |
| `hitung_total_2` | `2_hitung` | Nama tidak boleh diawali angka |

Kalau kamu menulis `fn hitungLuas()`, kodenya tetap jalan, tapi compiler memberi **warning** (peringatan):
```
warning: function `hitungLuas` should have a snake case name
 --> src/main.rs:1:4
  |
1 | fn hitungLuas(p: i32, l: i32) -> i32 {
  |    ^^^^^^^^^^ help: convert the identifier to snake case: `hitung_luas`
```

**Tips memilih nama:**
| Tips | Contoh |
|---|---|
| Pakai **kata kerja** yang menjelaskan apa yang dikerjakan | `hitung_total`, `cetak_struk`, `buat_salam` |
| Function yang menjawab "ya/tidak" diawali `is_` atau `bisa_` | `is_genap`, `is_lulus`, `bisa_masuk` |
| Hindari nama yang terlalu umum | `proses`, `data`, `f` tidak menjelaskan apa-apa |

### 1.3 Parameter dan argumen
Function `sapa()` tadi selalu mencetak hal yang sama. Supaya lebih berguna, function bisa menerima **input**.

```rust
fn sapa_nama(nama: &str) {
    println!("Halo, {nama}!");
}

fn main() {
    sapa_nama("Komang");
    sapa_nama("Budi");
    sapa_nama("Wayan");
}
```
Output:
```
Halo, Komang!
Halo, Budi!
Halo, Wayan!
```

Ada dua istilah yang sering tertukar:
| Istilah | Arti | Di contoh |
|---|---|---|
| **Parameter** | "Kotak kosong" yang ditulis saat **membuat** function. Punya nama dan tipe | `nama: &str` |
| **Argumen** | Nilai yang **dimasukkan** ke kotak itu saat **memanggil** function | `"Komang"`, `"Budi"` |

Analogi mesin jus: **parameter** adalah lubang bertuliskan "masukkan buah di sini", sedangkan **argumen** adalah mangga yang benar-benar kamu masukkan.

> 💡 `&str` adalah tipe teks yang kamu pelajari di Day 4 (teks dalam tanda kutip, seperti `"Komang"`).

### Tipe parameter wajib ditulis
Di dalam function, Rust tidak menebak tipe parameter. Kamu **harus** menuliskannya:
```rust
fn cetak_kuadrat(angka: i32) {
    println!("{angka} x {angka} = {}", angka * angka);
}

fn main() {
    cetak_kuadrat(4);
    cetak_kuadrat(9);
}
```
Output:
```
4 x 4 = 16
9 x 9 = 81
```

Kalau tipenya lupa ditulis:
```rust
fn sapa(nama) {
    println!("Halo, {nama}!");
}
```
```
error: expected one of `:`, `@`, or `|`, found `)`
 --> src/main.rs:1:13
  |
1 | fn sapa(nama) {
  |             ^ expected one of `:`, `@`, or `|`
  |
help: if this is a parameter name, give it a type
  |
1 | fn sapa(nama: TypeName) {
  |             ++++++++++
```
Baris `help:` menyarankan: "kalau ini nama parameter, beri tipe". Jadi perbaikannya `fn sapa(nama: &str)`.

### Banyak parameter
Pisahkan dengan koma. Setiap parameter punya tipenya sendiri:
```rust
fn perkenalan(nama: &str, umur: u32, kota: &str) {
    println!("Nama saya {nama}, umur {umur} tahun, dari {kota}.");
}

fn main() {
    perkenalan("Komang", 23, "Denpasar");
    perkenalan("Budi", 30, "Singaraja");

    // Argumen juga boleh berupa variabel
    let nama_teman = "Wayan";
    let umur_teman = 25;
    perkenalan(nama_teman, umur_teman, "Tabanan");
}
```
Output:
```
Nama saya Komang, umur 23 tahun, dari Denpasar.
Nama saya Budi, umur 30 tahun, dari Singaraja.
Nama saya Wayan, umur 25 tahun, dari Tabanan.
```

Hal penting dari contoh di atas:
- **Urutan** argumen harus sama dengan urutan parameter: pertama nama, lalu umur, lalu kota.
- **Jumlah** argumen harus pas. Rust tidak punya "parameter opsional".
- Nama variabel argumen (`nama_teman`) **tidak harus sama** dengan nama parameter (`nama`). Yang dikirim adalah **nilainya**.

Kalau jumlah argumennya kurang:
```
error[E0061]: this function takes 2 arguments but 1 argument was supplied
 --> src/main.rs:6:20
  |
6 |     println!("{}", tambah(2));
  |                    ^^^^^^--- argument #2 of type `i32` is missing
```
Kalau tipenya salah, misalnya mengirim teks `"20"` ke parameter `umur: i32`:
```
error[E0308]: mismatched types
 --> src/main.rs:6:28
  |
6 |     let hasil = umur_depan("20");
  |                 ---------- ^^^^ expected `i32`, found `&str`
  |                 |
  |                 arguments to this function are incorrect
```
`"20"` dan `20` itu berbeda: yang pertama **teks**, yang kedua **angka**.

### Function tidak bisa melihat variabel milik function lain
Setiap function punya **scope** (wilayah) sendiri, seperti blok `{}` di Day 4. Variabel di `main` **tidak terlihat** dari function lain:
```rust
fn main() {
    let x = 10;
    tampilkan();
}

fn tampilkan() {
    println!("{x}");
}
```
```
error[E0425]: cannot find value `x` in this scope
 --> src/main.rs:7:16
  |
7 |     println!("{x}");
  |                ^ not found in this scope
```
Solusinya: **kirim lewat parameter**.
```rust
fn main() {
    let x = 10;
    tampilkan(x);
}

fn tampilkan(x: i32) {
    println!("{x}");
}
```

### Parameter juga immutable
Seperti variabel biasa, parameter **tidak bisa diubah** kecuali diberi `mut`:
```rust
fn hitung_mundur_dari(mut n: i32) {
    while n > 0 {
        print!("{n} ");
        n -= 1;
    }
    println!("Mulai!");
}

fn main() {
    hitung_mundur_dari(5);
}
```
Output:
```
5 4 3 2 1 Mulai!
```

### 1.4 Mengembalikan nilai (return value)
Sejauh ini function kita hanya **mencetak** sesuatu. Sekarang kita buat function yang **menghasilkan** nilai dan memberikannya kembali ke pemanggil, seperti mesin jus yang mengeluarkan jus.

```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let hasil = tambah(2, 3);
    println!("2 + 3 = {hasil}");

    println!("10 + 20 = {}", tambah(10, 20));

    let total = tambah(1, 2) + tambah(3, 4);
    println!("Total: {total}");

    let bersarang = tambah(tambah(1, 1), 5);
    println!("Bersarang: {bersarang}");
}
```
Output:
```
2 + 3 = 5
10 + 20 = 30
Total: 10
Bersarang: 7
```

| Bagian | Arti |
|---|---|
| `-> i32` | "Function ini **mengembalikan** nilai bertipe `i32`". Tanda `->` dibaca "menghasilkan" |
| `a + b` | Baris terakhir **tanpa titik koma** = nilai yang dikembalikan |
| `let hasil = tambah(2, 3);` | Nilai yang dikembalikan disimpan ke variabel `hasil` |

Pemanggilan function yang punya return value bisa dipakai **di mana saja** sebuah nilai bisa dipakai: disimpan ke variabel, dicetak, dijumlahkan, bahkan dijadikan argumen function lain (`tambah(tambah(1, 1), 5)`).

### Contoh lain
```rust
fn celcius_ke_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn is_genap(n: i32) -> bool {
    n % 2 == 0
}

fn luas_persegi(sisi: f64) -> f64 {
    sisi * sisi
}

fn main() {
    println!("30°C = {}°F", celcius_ke_fahrenheit(30.0));
    println!("37.5°C = {}°F", celcius_ke_fahrenheit(37.5));
    println!("Apakah 8 genap? {}", is_genap(8));
    println!("Apakah 7 genap? {}", is_genap(7));
    println!("Luas persegi sisi 2.5: {}", luas_persegi(2.5));
}
```
Output:
```
30°C = 86°F
37.5°C = 99.5°F
Apakah 8 genap? true
Apakah 7 genap? false
Luas persegi sisi 2.5: 6.25
```

### Return value vs mencetak
Ini sering membingungkan pemula:
| | `fn cetak_tambah(a: i32, b: i32)` | `fn tambah(a: i32, b: i32) -> i32` |
|---|---|---|
| Isinya | `println!("{}", a + b);` | `a + b` |
| Hasilnya | Muncul di **layar**, lalu hilang | **Diberikan** ke pemanggil, bisa dipakai lagi |
| Bisa disimpan ke variabel? | ❌ | ✅ |
| Bisa dites dengan `assert_eq!`? | ❌ | ✅ |

> 💡 Usahakan function **menghitung dan mengembalikan** nilai, lalu biarkan `main` yang mencetaknya. Function seperti ini lebih mudah dipakai ulang dan dites (bagian 1.12).

### Tipe return harus cocok
Kalau tipe yang dikembalikan tidak sama dengan yang dijanjikan di `->`, compiler menolak:
```rust
fn luas(p: f64, l: f64) -> i32 {
    p * l
}
```
```
error[E0308]: mismatched types
 --> src/main.rs:2:5
  |
1 | fn luas(p: f64, l: f64) -> i32 {
  |                            --- expected `i32` because of return type
2 |     p * l
  |     ^^^^^ expected `i32`, found `f64`
```
Perbaikannya: ubah tipe return menjadi `-> f64`.

### 1.5 Statement vs expression
Untuk memahami kenapa baris terakhir **tidak boleh** pakai `;`, kamu perlu kenal dua istilah ini:

| Istilah | Arti | Contoh |
|---|---|---|
| **Statement** (pernyataan) | Perintah yang **melakukan sesuatu**, tapi **tidak menghasilkan** nilai | `let x = 5;`, `println!("halo");` |
| **Expression** (ekspresi) | Sesuatu yang **menghasilkan nilai** | `5`, `a + b`, `tambah(1, 2)`, `x > 3` |

Analogi: expression itu seperti **soal hitungan** (`2 + 3` menghasilkan `5`), statement itu seperti **perintah** ("simpan angka ini di laci").

Kamu sudah bertemu expression di Day 5: `if` bisa menghasilkan nilai.
```rust
fn main() {
    let nilai = 80;
    let status = if nilai >= 75 { "lulus" } else { "remedial" };
    println!("{status}");
}
```

Blok `{ }` juga expression. Nilainya adalah **baris terakhir tanpa `;`**:
```rust
fn main() {
    let hasil = {
        let a = 3;
        let b = 4;
        a * b // tanpa ; → inilah nilai blok ini
    };
    println!("{hasil}");
}
```
Output:
```
12
```

Isi function adalah blok juga. Jadi **baris terakhir tanpa `;`** menjadi nilai yang dikembalikan function.

### Apa yang dilakukan `;`?
Titik koma **mengubah expression menjadi statement**. Nilainya "dibuang". Seperti mesin jus yang sudah membuat jus, lalu **menumpahkannya** sebelum sampai ke gelas.

```rust
fn tambah(a: i32, b: i32) -> i32 {
    a + b;
}

fn main() {
    println!("{}", tambah(2, 3));
}
```
```
error[E0308]: mismatched types
 --> src/main.rs:1:30
  |
1 | fn tambah(a: i32, b: i32) -> i32 {
  |    ------                    ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     a + b;
  |          - help: remove this semicolon to return this value
```

Cara membaca error ini:
| Bagian error | Artinya |
|---|---|
| `expected i32, found ()` | Kamu menjanjikan `i32`, tapi yang dikembalikan `()` (artinya "tidak ada apa-apa", dibahas di bagian 1.9) |
| `implicitly returns () as its body has no tail ... expression` | Isi function tidak punya expression di akhir (*tail expression*), karena semuanya diakhiri `;` |
| `help: remove this semicolon to return this value` | Saran perbaikan: **hapus titik koma** itu |

> 💡 Aturan sederhana: di dalam function yang punya `->`, **baris terakhir tidak pakai `;`**. Baris-baris lain tetap pakai `;` seperti biasa.

### 1.6 Keluar lebih awal dengan return
Kadang kamu ingin function **berhenti di tengah jalan** dan langsung mengembalikan nilai. Untuk itu ada kata kunci `return`:
```rust
fn harga_tiket(umur: u32) -> u32 {
    if umur < 5 {
        return 0; // balita gratis, langsung keluar
    }
    if umur >= 60 {
        return 15000; // lansia dapat potongan, langsung keluar
    }
    30000 // selain itu, harga normal
}

fn main() {
    println!("Umur 3: Rp{}", harga_tiket(3));
    println!("Umur 20: Rp{}", harga_tiket(20));
    println!("Umur 65: Rp{}", harga_tiket(65));
}
```
Output:
```
Umur 3: Rp0
Umur 20: Rp30000
Umur 65: Rp15000
```

Begitu `return` dijalankan, sisa kode di bawahnya **tidak dijalankan lagi**. Ini disebut **early return** (keluar lebih awal). Seperti satpam di pintu masuk: "Balita? Silakan masuk gratis", tanpa perlu cek apa-apa lagi.

Function yang sama bisa juga ditulis dengan `if` sebagai expression (Day 5):
```rust
fn harga_tiket(umur: u32) -> u32 {
    if umur < 5 {
        0
    } else if umur >= 60 {
        15000
    } else {
        30000
    }
}
```
Keduanya benar. Pilih yang paling mudah kamu baca.

### `return` di function tanpa nilai kembali
`return;` (tanpa nilai) juga bisa dipakai untuk menghentikan function lebih awal:
```rust
fn tarik_tunai(saldo: i32, jumlah: i32) {
    if jumlah > saldo {
        println!("❌ Saldo tidak cukup");
        return;
    }
    println!("✅ Berhasil tarik {jumlah}, sisa saldo {}", saldo - jumlah);
}

fn main() {
    tarik_tunai(100000, 50000);
    tarik_tunai(100000, 200000);
}
```
Output:
```
✅ Berhasil tarik 50000, sisa saldo 50000
❌ Saldo tidak cukup
```

### Jangan pakai `return` di baris terakhir
Ini **bisa jalan**, tapi bukan gaya Rust:
```rust
fn kali(a: i32, b: i32) -> i32 {
    return a * b; // ⚠️ tidak perlu return di baris terakhir
}
```
`cargo clippy` akan memberi saran:
```
warning: unneeded `return` statement
 --> src/main.rs:2:5
  |
2 |     return a * b; // ⚠️ tidak perlu return di baris terakhir
  |     ^^^^^^^^^^^^
  |
help: remove `return`
```
Gunakan `return` **hanya** untuk keluar lebih awal. Di baris terakhir, cukup tulis nilainya tanpa `;`.

### 1.7 Function memanggil function
Function boleh memanggil function lain. Dengan begini, masalah besar bisa dipecah menjadi langkah-langkah kecil.

```rust
fn hitung_subtotal(harga: u32, jumlah: u32) -> u32 {
    harga * jumlah
}

fn hitung_pajak(nominal: u32) -> u32 {
    nominal * 11 / 100 // pajak 11%
}

fn hitung_total(harga: u32, jumlah: u32) -> u32 {
    let subtotal = hitung_subtotal(harga, jumlah);
    let pajak = hitung_pajak(subtotal);
    subtotal + pajak
}

fn main() {
    let total = hitung_total(20000, 3);
    println!("Total bayar: Rp{total}");
}
```
Output:
```
Total bayar: Rp66600
```

Alurnya:
```
main
 └─▶ hitung_total(20000, 3)
       ├─▶ hitung_subtotal(20000, 3)  → 60000
       ├─▶ hitung_pajak(60000)        → 6600
       └─ 60000 + 6600                → 66600 dikembalikan ke main
```
Setiap function mengerjakan **satu tugas kecil**. Kalau aturan pajak berubah (misalnya jadi 12%), kamu cukup mengubah `hitung_pajak`.

> 💡 Prinsip yang bagus: **satu function, satu tugas**. Kalau sebuah function mulai panjang (lebih dari ±30 baris) atau namanya butuh kata "dan" (`hitung_dan_cetak_dan_simpan`), pertimbangkan untuk memecahnya.

### 1.8 Mengembalikan banyak nilai dengan tuple
Function hanya bisa mengembalikan **satu** nilai. Tapi kalau butuh lebih dari satu, bungkus saja dalam **tuple** (Day 3).

```rust
fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b { (a, b) } else { (b, a) }
}

fn bagi_dengan_sisa(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b)
}

fn main() {
    // Cara 1: bongkar langsung ke beberapa variabel (destructuring)
    let (kecil, besar) = min_max(9, 3);
    println!("Kecil: {kecil}, besar: {besar}");

    // Cara 2: simpan tuple-nya, lalu ambil dengan .0 dan .1
    let hasil = bagi_dengan_sisa(17, 5);
    println!("17 / 5 = {} sisa {}", hasil.0, hasil.1);

    // Cara 3: abaikan nilai yang tidak dibutuhkan dengan _
    let (_, sisa) = bagi_dengan_sisa(10, 3);
    println!("Sisa 10 / 3 = {sisa}");
}
```
Output:
```
Kecil: 3, besar: 9
17 / 5 = 3 sisa 2
Sisa 10 / 3 = 1
```

Tipe di dalam tuple **boleh berbeda**. Contoh menghitung rapor dari array nilai (Day 3):
```rust
fn statistik(nilai: [i32; 5]) -> (i32, i32, f64) {
    let mut total = 0;
    let mut tertinggi = nilai[0];
    for n in nilai {
        total += n;
        if n > tertinggi {
            tertinggi = n;
        }
    }
    let rata_rata = total as f64 / 5.0;
    (total, tertinggi, rata_rata)
}

fn main() {
    let nilai_budi = [80, 75, 92, 68, 85];
    let (total, tertinggi, rata_rata) = statistik(nilai_budi);
    println!("Total: {total}");
    println!("Tertinggi: {tertinggi}");
    println!("Rata-rata: {rata_rata}");
}
```
Output:
```
Total: 400
Tertinggi: 92
Rata-rata: 80
```

> 💡 Tuple cocok untuk 2–3 nilai. Kalau lebih dari itu, `hasil.3` mulai membingungkan ("yang ke-3 itu apa ya?"). Di Day 8 kamu akan belajar **struct**, cara yang lebih rapi untuk memberi nama pada setiap nilai.

### 1.9 Function tanpa nilai kembali (unit)
Bagaimana dengan function yang tidak menulis `->`, seperti `sapa()`? Sebenarnya function itu tetap mengembalikan sesuatu: **`()`**, dibaca **unit**.

`()` adalah tuple kosong, artinya "tidak ada nilai apa-apa". Dua function ini **sama persis**:
```rust
fn sapa() {
    println!("Halo");
}

fn sapa_juga() -> () {
    println!("Halo");
}
```
Karena sama, Rust tidak mengharuskan menulis `-> ()`. Bahkan `cargo clippy` akan menyarankan untuk menghapusnya:
```
warning: unneeded unit return type
 --> src/main.rs:5:15
  |
5 | fn sapa_juga() -> () {
  |               ^^^^^^ help: remove the `-> ()`
```

Inilah alasan error di bagian 1.5 berbunyi `expected i32, found ()`: karena ada `;`, function itu jadi tidak mengembalikan apa-apa, alias `()`.

| Function | Mengembalikan |
|---|---|
| `fn sapa()` | `()` (tidak ada nilai) |
| `fn main()` | `()` |
| `fn tambah(a: i32, b: i32) -> i32` | Sebuah `i32` |
| `fn min_max(a: i32, b: i32) -> (i32, i32)` | Tuple berisi dua `i32` |

### 1.10 Mengembalikan String dengan format
Sering kali function perlu **menyusun teks** lalu mengembalikannya. Untuk itu pakai macro **`format!`**. Cara kerjanya sama persis dengan `println!`, tapi hasilnya **tidak dicetak**, melainkan dikembalikan sebagai `String`.

```rust
fn buat_salam(nama: &str, kota: &str) -> String {
    format!("Halo {nama} dari {kota}! Selamat datang.")
}

fn main() {
    let salam = buat_salam("Komang", "Denpasar");
    println!("{salam}");
    println!("Panjang teks salam: {} huruf", salam.len());

    println!("{}", buat_salam("Budi", "Singaraja"));
}
```
Output:
```
Halo Komang dari Denpasar! Selamat datang.
Panjang teks salam: 42 huruf
Halo Budi dari Singaraja! Selamat datang.
```

| Macro | Hasil |
|---|---|
| `println!("Halo {nama}")` | Langsung **dicetak** ke layar, tidak bisa disimpan |
| `format!("Halo {nama}")` | Menghasilkan **`String`** yang bisa disimpan, dikembalikan, dicetak nanti |

Contoh lain, teks beberapa baris:
```rust
fn kartu_nama(nama: &str, umur: u32, hobi: &str) -> String {
    format!("Nama : {nama}\nUmur : {umur}\nHobi : {hobi}")
}

fn main() {
    let kartu = kartu_nama("Komang", 23, "Mancing");
    println!("{kartu}");
}
```
Output:
```
Nama : Komang
Umur : 23
Hobi : Mancing
```

### ⚠️ Jebakan: lupa `format!`
```rust
fn sapa(nama: &str) -> String {
    "Halo, {nama}!".to_string()
}

fn main() {
    println!("{}", sapa("Komang"));
}
```
Kode ini **bisa jalan**, tapi hasilnya:
```
Halo, {nama}!
```
Tulisan `{nama}` tidak diganti! `{}` hanya bekerja di dalam macro seperti `println!` dan `format!`. Untungnya compiler memberi petunjuk lewat warning:
```
warning: unused variable: `nama`
 --> src/main.rs:1:9
  |
1 | fn sapa(nama: &str) -> String {
  |         ^^^^
2 |     "Halo, {nama}!".to_string()
  |     --------------- you might have meant to use string interpolation in this string literal
  |
help: string interpolation only works in `format!` invocations
```
Perbaikannya: `format!("Halo, {nama}!")`. Tidak perlu `.to_string()` lagi, karena `format!` sudah menghasilkan `String`.

### 1.11 Recursion

### 🤔 Apa itu?
**Recursion** adalah function yang **memanggil dirinya sendiri**.

Analogi: kamu berdiri di sebuah **antrean panjang** dan ingin tahu kamu urutan ke berapa. Kamu tidak bisa melihat ke depan, jadi kamu bertanya ke orang di depanmu: "Kamu urutan ke berapa?". Orang itu juga tidak tahu, jadi dia bertanya ke orang di depannya, dan seterusnya. Sampai akhirnya orang **paling depan** menjawab: "Aku urutan ke-1" (dia tahu tanpa bertanya). Lalu jawabannya mengalir kembali ke belakang: "aku ke-2", "aku ke-3", sampai ke kamu.

Setiap recursion wajib punya dua bagian:
| Bagian | Arti | Di analogi antrean |
|---|---|---|
| **Base case** (kasus dasar) | Kondisi **berhenti**: jawabannya langsung diketahui | Orang paling depan: "aku ke-1" |
| **Recursive case** | Memanggil diri sendiri dengan masalah yang **lebih kecil** | Bertanya ke orang di depan, lalu tambah 1 |

### Contoh: hitung mundur
```rust
fn hitung_mundur(n: u32) {
    if n == 0 {
        println!("🚀 Meluncur!"); // base case: berhenti di sini
        return;
    }
    println!("{n}...");
    hitung_mundur(n - 1); // recursive case: n semakin kecil
}

fn main() {
    hitung_mundur(3);
}
```
Output:
```
3...
2...
1...
🚀 Meluncur!
```

### Contoh: faktorial
**Faktorial** dari n (ditulis `n!`) adalah hasil perkalian dari n sampai 1. Misalnya `5! = 5 × 4 × 3 × 2 × 1 = 120`.

Perhatikan polanya: `5! = 5 × 4!`, dan `4! = 4 × 3!`, dan seterusnya, sampai `1! = 1`. Ini sangat cocok untuk recursion:
```rust
fn faktorial(n: i32) -> i32 {
    if n <= 1 {
        return 1; // base case
    }
    n * faktorial(n - 1) // recursive case
}

fn main() {
    println!("1! = {}", faktorial(1));
    println!("5! = {}", faktorial(5));
    println!("10! = {}", faktorial(10));
}
```
Output:
```
1! = 1
5! = 120
10! = 3628800
```

Cara kerja `faktorial(4)`:
```
faktorial(4)
= 4 * faktorial(3)
      = 3 * faktorial(2)
            = 2 * faktorial(1)
                  = 1               ← base case, mulai kembali ke atas
            = 2 * 1 = 2
      = 3 * 2 = 6
= 4 * 6 = 24
```
Setiap panggilan yang belum selesai **ditumpuk** di memori **stack** (Day 4), seperti tumpukan piring. Setelah base case tercapai, tumpukan diselesaikan dari yang paling atas.

### ⚠️ Bahaya 1: lupa base case → stack overflow
```rust
fn hitung_mundur(n: i32) {
    println!("{n}");
    hitung_mundur(n - 1); // tidak ada kondisi berhenti!
}

fn main() {
    hitung_mundur(3);
}
```
Compiler sudah memberi peringatan:
```
warning: function cannot return without recursing
 --> src/main.rs:1:1
  |
1 | fn hitung_mundur(n: i32) {
  | ^^^^^^^^^^^^^^^^^^^^^^^^ cannot return without recursing
2 |     println!("{n}");
3 |     hitung_mundur(n - 1);
  |     -------------------- recursive call site
```
Kalau tetap dijalankan, angkanya terus turun (`3, 2, 1, 0, -1, -2, ...`) sampai tumpukan stack **penuh**, lalu program crash:
```
-104322
-104323

thread 'main' (568677) has overflowed its stack
fatal runtime error: stack overflow, aborting
```
Ini disebut **stack overflow**: tumpukan piring terlalu tinggi sampai roboh. (Angka terakhir dan angka di dalam kurung bisa berbeda di komputermu.)

### ⚠️ Bahaya 2: hasilnya terlalu besar → overflow angka
Faktorial tumbuh **sangat cepat**. Coba cetak `10!` sampai `13!` dengan function `faktorial` versi `i32` tadi:
```rust
fn faktorial(n: i32) -> i32 {
    if n <= 1 {
        return 1;
    }
    n * faktorial(n - 1)
}

fn main() {
    for n in 10..=13 {
        println!("{n}! = {}", faktorial(n));
    }
}
```
Output:
```
10! = 3628800
11! = 39916800
12! = 479001600

thread 'main' (568152) panicked at src/main.rs:5:5:
attempt to multiply with overflow
```
`13! = 6.227.020.800`, padahal batas maksimal `i32` hanya `2.147.483.647` (Day 2). Hasilnya tidak muat, jadi program **panic** (berhenti dengan error).

Perbaikannya: pakai tipe yang lebih besar, misalnya **`u64`** (batasnya sekitar 18 triliun juta). Faktorial juga tidak pernah negatif, jadi tipe *unsigned* (`u`) cocok:
```rust
fn faktorial(n: u64) -> u64 {
    if n <= 1 {
        return 1;
    }
    n * faktorial(n - 1)
}

fn main() {
    println!("13! = {}", faktorial(13));
    println!("20! = {}", faktorial(20));
}
```
Output:
```
13! = 6227020800
20! = 2432902008176640000
```
| Tipe | Faktorial terbesar yang muat |
|---|---|
| `i32` | `12!` |
| `u64` | `20!` |

Bahkan `u64` pun akan overflow di `21!`. Tidak ada tipe angka yang tak terbatas. Cara menangani overflow dengan lebih elegan akan dipelajari di Day 10.

### Recursion vs loop
Semua recursion **bisa** ditulis ulang dengan loop (Day 5):
```rust
fn faktorial_loop(n: u64) -> u64 {
    let mut hasil = 1;
    for i in 2..=n {
        hasil *= i;
    }
    hasil
}

fn main() {
    println!("5! = {}", faktorial_loop(5));
}
```
| | Recursion | Loop |
|---|---|---|
| Bentuk kode | Sering lebih singkat, mirip rumus matematika | Kadang lebih panjang |
| Risiko | Stack overflow kalau terlalu dalam | Aman |
| Cocok untuk | Masalah bertingkat (folder di dalam folder, menu di dalam menu) | Hitungan berulang biasa |

> 💡 Untuk hitungan biasa, **utamakan loop**. Recursion berguna untuk masalah yang bentuknya memang bertingkat. Yang penting hari ini: kamu paham cara kerjanya dan tahu bahayanya.

### 1.12 Testing function
Di Day 1 kamu sudah menulis test sederhana seperti `assert_eq!(2 + 2, 4)`. Sekarang test-nya jadi benar-benar berguna: kamu bisa mengetes **function buatanmu sendiri**.

### Cara yang rapi: `#[cfg(test)] mod tests`
Cara standar di Rust adalah mengumpulkan semua test di dalam satu "wadah" di **bagian bawah file**:
```rust
fn main() {
    println!("2 + 3 = {}", tambah(2, 3));
    println!("Apakah 4 genap? {}", is_genap(4));
}

fn tambah(a: i32, b: i32) -> i32 {
    a + b
}

fn is_genap(n: i32) -> bool {
    n % 2 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tambah() {
        assert_eq!(tambah(2, 3), 5);
        assert_eq!(tambah(-1, 1), 0);
        assert_eq!(tambah(0, 0), 0);
    }

    #[test]
    fn test_is_genap() {
        assert!(is_genap(4));
        assert!(!is_genap(7));
        assert!(is_genap(0));
    }
}
```
Jalankan dengan `cargo test`:
```
running 2 tests
test tests::test_is_genap ... ok
test tests::test_tambah ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `mod tests { ... }` | Membuat **module** (wadah/ruangan terpisah) bernama `tests`. Module dibahas lengkap di Day 9 |
| `#[cfg(test)]` | Label: "ruangan ini **hanya** ikut di-compile saat `cargo test`". Saat `cargo run`, seluruh isinya dibuang |
| `use super::*;` | "Ambil **semua** function dari luar ruangan ini". `super` = ruangan di atasnya (isi file), `*` = semuanya. Tanpa baris ini, `tambah` tidak terlihat dari dalam `tests` |
| `#[test]` | Menandai function di bawahnya sebagai test |
| `tests::test_tambah` | Nama lengkap test di output: `nama_module::nama_test` |

Analogi: `mod tests` itu seperti **ruang ujian** di sekolah. Ruangannya hanya dibuka saat ujian (`cargo test`). Di hari biasa (`cargo run`), ruangan itu dikunci dan tidak dipakai. `use super::*` itu seperti membawa semua buku dari kelas ke ruang ujian.

> 💡 Urutan test di output bisa berbeda-beda setiap kali dijalankan, karena Rust menjalankan beberapa test **bersamaan** supaya cepat. Itu normal.

### Saat test gagal
Misalnya kamu salah menulis function `kali` (tidak sengaja pakai `+`):
```rust
fn main() {
    println!("4 x 5 = {}", kali(4, 5));
}

fn kali(a: i32, b: i32) -> i32 {
    a + b // ❌ bug! seharusnya a * b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kali() {
        assert_eq!(kali(4, 5), 20);
    }
}
```
```
running 1 test
test tests::test_kali ... FAILED

failures:

---- tests::test_kali stdout ----

thread 'tests::test_kali' (573163) panicked at src/main.rs:15:9:
assertion `left == right` failed
  left: 9
 right: 20
```
Test langsung menangkap bug-nya: `kali(4, 5)` menghasilkan `9`, padahal seharusnya `20`. Tanpa test, bug seperti ini bisa lama tidak ketahuan.

### Kenapa muncul warning `function is never used`?
Coba kode ini. Function `kuadrat` hanya dipakai di test, tidak dipanggil dari `main`:
```rust
fn main() {
    println!("Program jalan");
}

fn kuadrat(x: i32) -> i32 {
    x * x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kuadrat() {
        assert_eq!(kuadrat(3), 9);
    }
}
```
`cargo test` lulus, tapi `cargo run` (atau `cargo build`) menampilkan:
```
warning: function `kuadrat` is never used
 --> src/main.rs:5:4
  |
5 | fn kuadrat(x: i32) -> i32 {
  |    ^^^^^^^
  |
  = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default
```
**Penyebabnya:** ingat, `#[cfg(test)]` membuat isi `mod tests` **dibuang** saat `cargo run`. Jadi saat `cargo run`, satu-satunya pemakai `kuadrat` (yaitu test) tidak ada. Dari sudut pandang compiler, `kuadrat` adalah **kode mati** (*dead code*): ditulis tapi tidak pernah dipakai.

| Perintah | Isi `mod tests` ikut? | Ada yang memakai `kuadrat`? | Warning? |
|---|---|---|---|
| `cargo run` / `cargo build` | ❌ Dibuang | Tidak ada | ⚠️ `never used` |
| `cargo test` | ✅ Ikut | Ya, `test_kuadrat` | Tidak ada |

**Cara mengatasinya:**
1. **Panggil dari `main`**, kalau function itu memang bagian dari programmu. Ini cara yang paling umum: function dibuat untuk dipakai program, test hanya mengeceknya.
2. **Pindahkan ke dalam `mod tests`**, kalau function itu memang hanya alat bantu untuk test. Di dalam `mod tests`, ia ikut dibuang saat `cargo run`, jadi tidak ada warning.
3. Hapus function-nya, kalau ternyata memang tidak dibutuhkan.

> 💡 Warning ini justru berguna: ia memberi tahu kalau kamu lupa memakai function yang sudah kamu buat.

### Test function yang mengembalikan nilai, bukan yang mencetak
Bandingkan dua function ini:
```rust
fn cetak_salam(nama: &str) {
    println!("Halo, {nama}!");
}

fn buat_salam(nama: &str) -> String {
    format!("Halo, {nama}!")
}

fn main() {
    cetak_salam("Komang");
    println!("{}", buat_salam("Budi"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cetak_salam() {
        cetak_salam("Komang"); // ⚠️ test ini selalu lulus, tidak mengecek apa-apa
    }

    #[test]
    fn test_buat_salam() {
        assert_eq!(buat_salam("Komang"), "Halo, Komang!"); // ✅ benar-benar mengecek
    }
}
```
- `test_cetak_salam` **selalu lulus**, bahkan kalau isi `println!` salah ketik. Test tidak bisa "melihat" layar.
- `test_buat_salam` benar-benar **mencocokkan hasilnya**. Kalau teksnya salah, test gagal.

Function yang hanya **menerima input dan mengembalikan output**, tanpa mencetak atau membaca keyboard, disebut **pure function** (function murni). Function seperti inilah yang paling mudah dites.

> 💡 Pola yang bagus: function **menghitung** (mudah dites), `main` yang **membaca input dan mencetak**. Pola ini akan kamu pakai di Challenge.

### Mengetes panic dengan `#[should_panic]`
Kadang kamu justru ingin memastikan sebuah function **panic**. Tambahkan `#[should_panic]`:
```rust
fn faktorial(n: u64) -> u64 {
    if n <= 1 {
        return 1;
    }
    n * faktorial(n - 1)
}

fn main() {
    println!("5! = {}", faktorial(5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_faktorial() {
        assert_eq!(faktorial(0), 1);
        assert_eq!(faktorial(5), 120);
        assert_eq!(faktorial(20), 2432902008176640000);
    }

    #[test]
    #[should_panic(expected = "attempt to multiply with overflow")]
    fn test_faktorial_overflow() {
        faktorial(21);
    }
}
```
Test kedua **lulus** karena `faktorial(21)` memang panic dengan pesan yang diharapkan.

### Perintah `cargo test` yang berguna
| Perintah | Fungsi |
|---|---|
| `cargo test` | Jalankan semua test |
| `cargo test faktorial` | Jalankan test yang namanya **mengandung** kata `faktorial` |
| `cargo test -- --nocapture` | Tampilkan juga output `println!` dari dalam test |

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `fn sapa(nama) {` | `expected one of ':', '@', or '\|', found ')'` | Tulis tipenya: `fn sapa(nama: &str)` |
| `a + b;` di baris terakhir function `-> i32` | `E0308 mismatched types: expected i32, found ()` + `help: remove this semicolon` | Hapus `;` di baris terakhir |
| `fn luas(...) -> i32 { p * l }` dengan `p`, `l` bertipe `f64` | `E0308 mismatched types: expected i32, found f64` | Samakan tipe return: `-> f64` |
| `tambah(2)` padahal butuh 2 argumen | `E0061 this function takes 2 arguments but 1 argument was supplied` | Lengkapi argumennya: `tambah(2, 3)` |
| `umur_depan("20")` padahal parameter `i32` | `E0308 expected i32, found &str` | Kirim angka, bukan teks: `umur_depan(20)` |
| Memanggil `sapa()` yang belum dibuat / salah ketik | `E0425 cannot find function sapa in this scope` | Cek ejaan nama function |
| Memakai variabel `main` di function lain | `E0425 cannot find value x in this scope` | Kirim lewat parameter |
| `fn hitungLuas()` | `warning: function hitungLuas should have a snake case name` | Ganti jadi `hitung_luas` |
| `"Halo {nama}".to_string()` | `warning: unused variable` + `help: string interpolation only works in format! invocations` | Pakai `format!("Halo {nama}")` |
| `return x;` di baris terakhir | clippy: `unneeded return statement` | Cukup tulis `x` |
| Recursion tanpa base case | `warning: function cannot return without recursing`, lalu `stack overflow` saat jalan | Tambahkan kondisi berhenti |
| `faktorial(13)` dengan `i32` | `attempt to multiply with overflow` (panic saat jalan) | Pakai tipe lebih besar, misalnya `u64` |
| Function hanya dipakai di test | `warning: function ... is never used` | Panggil dari `main`, atau pindahkan ke dalam `mod tests` |
| Lupa `use super::*;` di `mod tests` | `E0425 cannot find function ... in this scope` | Tambahkan `use super::*;` di baris pertama `mod tests` |

### ✍️ Latihan mini
1. Buat function `cetak_bintang(jumlah: u32)` yang mencetak `*` sebanyak `jumlah` dalam satu baris. Panggil dengan 3, 5, dan 1.
2. Buat function `luas_segitiga(alas: f64, tinggi: f64) -> f64`. Cetak hasilnya untuk alas 10 dan tinggi 6 (hasilnya `30`).
3. Buat function `is_lulus(nilai: u32) -> bool` yang menghasilkan `true` kalau nilai minimal 75. Tulis test-nya di `#[cfg(test)] mod tests` dengan minimal 3 `assert!`.
4. Buat function `nilai_huruf(nilai: u32) -> char` yang memakai **early return**: `'A'` untuk 85 ke atas, `'B'` untuk 70 ke atas, `'C'` untuk 55 ke atas, selain itu `'D'`.
5. Buat function `jumlah_dan_selisih(a: i32, b: i32) -> (i32, i32)`. Bongkar hasilnya di `main`.
6. Buat function recursive `jumlah_sampai(n: u32) -> u32` yang menghitung `1 + 2 + ... + n`. Petunjuk: base case `n == 0` hasilnya `0`, selain itu `n + jumlah_sampai(n - 1)`. Cek: `jumlah_sampai(10)` harus `55`.
7. Sengaja tambahkan `;` di baris terakhir salah satu function-mu, jalankan `cargo run`, lalu baca error-nya sampai paham. Kembalikan seperti semula.

---

## 2. Ownership

### 🤔 Apa itu?
**Ownership** (kepemilikan) adalah sistem aturan yang dipakai Rust untuk mengatur **memori**: kapan sebuah data dibuat, siapa yang bertanggung jawab atasnya, dan kapan data itu dihapus.

Kenapa ini penting? Setiap program memakai memori. Memori yang sudah tidak dipakai **harus dikembalikan**, kalau tidak program akan terus "makan" memori sampai komputer melambat. Bahasa lain punya dua cara:

| Cara | Dipakai di | Masalahnya |
|---|---|---|
| **Manual**: programmer sendiri yang menghapus memori | C, C++ | Lupa menghapus = memori bocor (*memory leak*). Menghapus dua kali = program crash atau celah keamanan |
| **Garbage collector** (GC): "petugas kebersihan" otomatis yang berkeliling mencari memori tak terpakai | Java, Python, JavaScript, Go | Aman, tapi petugasnya butuh waktu kerja, jadi program sedikit lebih lambat dan kadang "tersendat" |
| **Ownership**: compiler mengecek aturan kepemilikan **sebelum** program jalan | **Rust** | Aman **dan** cepat. Gantinya: kamu harus mengikuti aturannya |

Rust tidak punya garbage collector, dan kamu juga tidak perlu menghapus memori secara manual. Rahasianya adalah ownership.

### 2.1 Mengingat lagi stack dan heap
Di Day 4 kamu sudah berkenalan dengan dua tempat penyimpanan di memori:

| | **Stack** | **Heap** |
|---|---|---|
| Analogi | **Tumpukan piring**: taruh di atas, ambil dari atas | **Gudang**: barang ditaruh di rak mana saja yang kosong, lalu kamu dapat **nomor rak** |
| Ukuran data | Harus **pasti** dan **tetap** saat compile | Boleh **berubah-ubah** (bisa bertambah/berkurang) |
| Kecepatan | Sangat cepat | Lebih lambat (harus mencari tempat, lalu mengikuti nomor rak) |
| Contoh tipe | `i32`, `f64`, `bool`, `char`, tuple/array berisi tipe-tipe itu | Isi teks dari `String` |
| Dibersihkan | Otomatis saat function/blok selesai | **Perlu diatur**, dan di sinilah ownership bekerja |

Sebuah `String` sebenarnya terdiri dari **dua bagian**:
```
   STACK (variabel nama)                  HEAP (gudang)
   +----------+-------+
   | ptr      |   ────┼──────────▶  +---+---+---+---+---+---+
   | len      |   6   |             | K | o | m | a | n | g |
   | capacity |   6   |             +---+---+---+---+---+---+
   +----------+-------+
```
| Bagian | Arti |
|---|---|
| `ptr` (*pointer*) | "Nomor rak" di gudang, yaitu alamat tempat teks disimpan |
| `len` (*length*) | Panjang teks sekarang |
| `capacity` | Kapasitas rak yang sudah dipesan |

Bagian kecil di stack itu seperti **kunci + catatan alamat**, sedangkan teks aslinya ada di gudang (heap). Ingat gambar ini, karena akan sangat membantu.

### 2.2 Tiga aturan ownership
Seluruh sistem ownership hanya berdiri di atas **tiga aturan**:

> 1. Setiap nilai di Rust punya **pemilik** (*owner*), yaitu variabel yang menyimpannya.
> 2. Dalam satu waktu, sebuah nilai hanya punya **satu pemilik**.
> 3. Saat pemiliknya **keluar dari scope**, nilainya otomatis **dibuang** (memorinya dibebaskan).

Analogi: **kunci rumah**.
- 🏠 Rumah = data di heap (misalnya teks `"Komang"`)
- 🔑 Kunci = variabel pemilik
- **Aturan 1:** setiap rumah punya satu orang yang memegang kuncinya.
- **Aturan 2:** kuncinya hanya **satu**. Kalau kamu menyerahkan kunci ke Budi, kamu **tidak punya kunci lagi**. Kamu tidak bisa masuk rumah itu lagi.
- **Aturan 3:** saat pemegang kunci terakhir **pindah kota** (keluar dari scope), rumahnya dibongkar dan tanahnya dikembalikan (memori dibebaskan).

Karena kuncinya hanya satu, **tidak pernah ada kebingungan** siapa yang bertanggung jawab membongkar rumah. Itulah inti ownership.

### 2.3 Scope dan drop
**Scope** adalah wilayah di mana sebuah variabel berlaku, biasanya dari baris `let` sampai kurung kurawal `}` penutup bloknya (Day 4).

Saat pemilik keluar dari scope, Rust otomatis memanggil proses bernama **drop**: membebaskan memori milik nilai itu.

```rust
fn main() {
    let kota = String::from("Denpasar"); // kota mulai berlaku
    println!("Kota: {kota}");

    {
        let hobi = String::from("Mancing"); // hobi mulai berlaku
        println!("Hobi: {hobi}");
    } // ← hobi keluar dari scope → memori "Mancing" dibebaskan (drop)

    // println!("{hobi}"); // ❌ hobi sudah tidak ada di sini

    println!("Kota masih ada: {kota}");
} // ← kota keluar dari scope → memori "Denpasar" dibebaskan (drop)
```
Output:
```
Kota: Denpasar
Hobi: Mancing
Kota masih ada: Denpasar
```

Kamu **tidak menulis apa pun** untuk membebaskan memori. Rust menyisipkannya otomatis di setiap `}`. Karena aturan "satu pemilik", Rust selalu tahu **tepat di `}` mana** sebuah data harus dibuang.

### Membuang lebih awal dengan `drop()`
Kalau ingin membuang sebuah nilai **sebelum** scope-nya selesai, panggil function bawaan `drop`:
```rust
fn main() {
    let nama = String::from("Komang");
    println!("Sebelum drop: {nama}");
    drop(nama); // memori "Komang" dibebaskan sekarang juga
    println!("Setelah drop, nama sudah tidak bisa dipakai");
}
```
Output:
```
Sebelum drop: Komang
Setelah drop, nama sudah tidak bisa dipakai
```
Kalau kamu mencoba memakai `nama` setelah `drop(nama)`, compiler menolak dengan error `borrow of moved value: nama`. Kata **moved** di situ adalah topik berikutnya.

> 💡 Sehari-hari kamu hampir tidak pernah perlu menulis `drop()` sendiri. Contoh ini hanya untuk menunjukkan bahwa membuang memori itu benar-benar terjadi.

### 2.4 Move (kepemilikan berpindah)
Sekarang bagian yang paling mengejutkan. Perhatikan kode ini:
```rust
fn main() {
    let a = String::from("halo");
    let b = a;
    println!("{a}");
    println!("{b}");
}
```
Di kebanyakan bahasa lain, kode seperti ini normal saja. Di Rust:
```
error[E0382]: borrow of moved value: `a`
 --> src/main.rs:4:16
  |
2 |     let a = String::from("halo");
  |         - move occurs because `a` has type `String`, which does not implement the `Copy` trait
3 |     let b = a;
  |             - value moved here
4 |     println!("{a}");
  |                ^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let b = a.clone();
  |              ++++++++
```

Mari baca error ini pelan-pelan, baris per baris:
| Bagian error | Artinya dalam bahasa sehari-hari |
|---|---|
| `borrow of moved value: a` | "Kamu mencoba memakai `a`, padahal isinya sudah **dipindahkan**" |
| `move occurs because a has type String, which does not implement the Copy trait` | "Pemindahan terjadi karena `a` adalah `String`, dan `String` **tidak otomatis disalin**" (soal `Copy` ada di bagian 2.7) |
| `value moved here` (menunjuk `let b = a;`) | "**Di baris inilah** kepemilikan pindah dari `a` ke `b`" |
| `value borrowed here after move` | "Lalu di sini kamu memakai `a` lagi, padahal sudah pindah" |
| `help: consider cloning the value...` | Saran: "kalau memang butuh dua salinan, pakai `.clone()`" (bagian 2.6) |

Yang terjadi pada `let b = a;` adalah **move**: kunci rumah diserahkan dari `a` ke `b`. Setelah itu `a` **tidak memegang apa-apa** lagi, dan Rust melarang kamu memakainya.

```
Sebelum `let b = a;`         Sesudah `let b = a;`

 a 🔑 ──▶ 🏠 "halo"            a ❌ (kosong, tidak boleh dipakai)
                               b 🔑 ──▶ 🏠 "halo"
```

Perbaikan paling sederhana: pakai saja `b`, karena sekarang `b` pemiliknya.
```rust
fn main() {
    let a = String::from("halo");
    let b = a;
    println!("{b}"); // ✅
}
```

### Move juga terjadi di tempat lain
Move bukan hanya di `let b = a;`. Setiap kali sebuah `String` "diserahkan", kepemilikannya pindah:
```rust
fn main() {
    let nama = String::from("Budi");
    let data = (nama, 25); // nama pindah ke dalam tuple
    println!("{} umur {}", data.0, data.1);
    // println!("{nama}"); // ❌ nama sudah pindah ke data
}
```
Output:
```
Budi umur 25
```
Di bagian 3 kamu akan melihat bahwa **mengirim String ke function** juga sebuah move.

### Mengisi ulang variabel `mut`
Kalau variabel `mut` diisi nilai baru, nilai **lama** langsung dibuang:
```rust
fn main() {
    let mut pesan = String::from("Selamat pagi");
    println!("{pesan}");
    pesan = String::from("Selamat malam"); // "Selamat pagi" langsung di-drop di sini
    println!("{pesan}");
}
```
Output:
```
Selamat pagi
Selamat malam
```
Rumah lama dibongkar karena tidak ada lagi yang memegang kuncinya.

### Bagaimana dengan `println!` dan `.len()`?
Mungkin kamu bertanya: "Kalau begitu, kenapa `println!("{nama}")` atau `nama.len()` tidak membuat `nama` pindah?"
```rust
fn main() {
    let nama = String::from("Komang");
    println!("{nama}");
    println!("Panjang: {}", nama.len());
    println!("Besar: {}", nama.to_uppercase());
    println!("Masih bisa dipakai: {nama}");
}
```
Output:
```
Komang
Panjang: 6
Besar: KOMANG
Masih bisa dipakai: Komang
```
Karena `println!`, `.len()`, dan `.to_uppercase()` hanya **melihat** isinya, tidak mengambil kepemilikannya. Seperti tamu yang **dipinjami** kunci sebentar lalu langsung mengembalikannya. Cara "meminjam" seperti ini punya nama: **borrowing**, dan itu materi besok (Day 7).

### 2.5 Kenapa Rust melakukan move?
Kenapa Rust tidak menyalin saja isinya seperti bahasa lain? Mari lihat apa yang terjadi kalau `let b = a;` hanya **menyalin bagian stack** (kunci + alamat) tanpa memindahkan kepemilikan:
```
   STACK                                   HEAP
   a: [ ptr | len 4 | cap 4 ] ──┐
                                ├────▶  +---+---+---+---+
   b: [ ptr | len 4 | cap 4 ] ──┘       | h | a | l | o |
                                        +---+---+---+---+
```
Sekarang ada **dua kunci** untuk **satu rumah**. Lalu di akhir scope (`}`):
1. `b` keluar dari scope → rumah `"halo"` dibongkar ✅
2. `a` keluar dari scope → Rust mencoba membongkar rumah `"halo"` **lagi**, padahal rumahnya **sudah tidak ada** 💥

Kesalahan ini punya nama: **double free** (membebaskan memori yang sama dua kali). Di bahasa seperti C, bug ini bisa membuat program crash secara acak atau menjadi celah keamanan yang dimanfaatkan peretas.

**Solusi Rust:** setelah `let b = a;`, Rust menganggap `a` **tidak berlaku lagi**. Hanya `b` yang memegang kunci, jadi hanya `b` yang membongkar rumah. Tidak ada double free.
```
   STACK                                   HEAP
   a: [ tidak berlaku lagi ]
                                        +---+---+---+---+
   b: [ ptr | len 4 | cap 4 ] ────────▶ | h | a | l | o |
                                        +---+---+---+---+
```

Perhatikan juga: move itu **murah**. Yang disalin hanya 3 angka kecil di stack (ptr, len, capacity). Teks di heap **tidak disentuh sama sekali**, mau sepanjang apa pun teksnya.

> 💡 Inilah kehebatan Rust: bug double free **tidak mungkin terjadi**, karena compiler menolaknya **sebelum** program jalan. Error E0382 yang tadi terasa menyebalkan sebenarnya sedang **melindungi** programmu.

### 2.6 Clone (membuat salinan penuh)
Bagaimana kalau kamu **memang** butuh dua `String` yang berdiri sendiri? Pakai **`.clone()`**:
```rust
fn main() {
    let a = String::from("halo");
    let b = a.clone(); // buat salinan baru di heap
    println!("a = {a}");
    println!("b = {b}");
}
```
Output:
```
a = halo
b = halo
```

`.clone()` membuat **salinan lengkap** (*deep copy*): bagian stack **dan** isi heap-nya. Hasilnya dua rumah terpisah, masing-masing dengan kuncinya sendiri:
```
   STACK                                   HEAP
   a: [ ptr | len 4 | cap 4 ] ────────▶ | h | a | l | o |   (rumah 1)

   b: [ ptr | len 4 | cap 4 ] ────────▶ | h | a | l | o |   (rumah 2)
```
Karena terpisah, mengubah yang satu **tidak memengaruhi** yang lain:
```rust
fn main() {
    let asli = String::from("Komang");
    let mut salinan = asli.clone();
    salinan.push_str(" Apriana");
    println!("asli    = {asli}");
    println!("salinan = {salinan}");
}
```
Output:
```
asli    = Komang
salinan = Komang Apriana
```

### Clone itu ada harganya
| | Move | Clone |
|---|---|---|
| Yang disalin | Hanya bagian kecil di stack | Bagian stack **dan seluruh isi heap** |
| Kecepatan | Sangat cepat, tidak tergantung panjang teks | Makin panjang teksnya, makin lambat |
| Memori | Tidak bertambah | Bertambah sebesar data yang disalin |

Menyalin teks 6 huruf memang tidak terasa. Tapi bayangkan menyalin teks berisi 1 juta huruf, 1000 kali di dalam loop. Itu 1 miliar huruf yang disalin!

> 💡 Anggap `.clone()` sebagai tanda "di sini ada biaya tambahan". Boleh dipakai, apalagi saat belajar, tapi jangan asal menaburkan `.clone()` hanya supaya error hilang. Besok kamu akan belajar cara yang lebih hemat.

### 2.7 Copy (tipe yang otomatis disalin)
Coba kode yang mirip dengan contoh move, tapi pakai angka:
```rust
fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
}
```
Output:
```
x = 5
y = 5
```
Tidak ada error! Kenapa `x` tidak pindah seperti `String`?

Karena `i32` disimpan **seluruhnya di stack**, ukurannya kecil dan pasti. Tidak ada bagian di heap, tidak ada "rumah" yang perlu dibongkar. Menyalinnya sama murahnya dengan memindahkannya. Jadi Rust langsung **menyalin** nilainya, dan `x` maupun `y` punya angka `5` masing-masing.

Tipe yang otomatis disalin seperti ini disebut tipe **`Copy`**. Ingat pesan error tadi: *"`String`, which does not implement the `Copy` trait"*. Artinya `String` **bukan** tipe `Copy`, sedangkan `i32` **adalah** tipe `Copy`.

| Tipe | `Copy`? | Alasan |
|---|---|---|
| Semua bilangan bulat: `i32`, `u8`, `u64`, `usize`, dll. | ✅ | Kecil, seluruhnya di stack |
| Bilangan desimal: `f32`, `f64` | ✅ | Kecil, seluruhnya di stack |
| `bool` | ✅ | Hanya `true`/`false` |
| `char` | ✅ | Satu karakter, ukurannya tetap |
| `&str` (teks literal, misalnya `"halo"`) | ✅ | Hanya "penunjuk" ke teks yang sudah ada sepanjang program berjalan |
| Tuple berisi tipe `Copy` saja, misalnya `(i32, bool)` | ✅ | Semua isinya `Copy` |
| Array berisi tipe `Copy`, misalnya `[i32; 5]` | ✅ | Semua isinya `Copy` |
| `String` | ❌ | Punya data di heap |
| Tuple yang berisi `String`, misalnya `(String, i32)` | ❌ | Ada satu isi yang bukan `Copy` |

Contoh berbagai tipe `Copy`:
```rust
fn main() {
    let harga = 15000.5;
    let harga2 = harga;

    let aktif = true;
    let aktif2 = aktif;

    let huruf = 'K';
    let huruf2 = huruf;

    let titik = (3, 4);
    let titik2 = titik;

    let nilai = [80, 90, 75];
    let nilai2 = nilai;

    let sapaan = "halo";
    let sapaan2 = sapaan;

    // Semua variabel asli masih bisa dipakai
    println!("{harga} {aktif} {huruf} {titik:?} {nilai:?} {sapaan}");
    println!("{harga2} {aktif2} {huruf2} {titik2:?} {nilai2:?} {sapaan2}");
}
```
Output:
```
15000.5 true K (3, 4) [80, 90, 75] halo
15000.5 true K (3, 4) [80, 90, 75] halo
```

Tapi tuple yang berisi `String` **bukan** `Copy`, jadi ia pindah:
```rust
fn main() {
    let data = (String::from("Budi"), 25);
    let data2 = data;
    println!("{}", data.1);
}
```
```
error[E0382]: borrow of moved value: `data`
```

> 💡 Cara mudah mengingat: kalau datanya **kecil dan ukurannya pasti** (angka, bool, char), ia **disalin**. Kalau datanya bisa **tumbuh** (seperti `String`), ia **dipindah**.

### 2.8 Move vs Copy vs Clone
| | **Move** | **Copy** | **Clone** |
|---|---|---|---|
| Terjadi pada | Tipe yang punya data di heap (`String`) | Tipe kecil di stack (`i32`, `f64`, `bool`, `char`) | Kamu tulis sendiri `.clone()` |
| Cara menulis | `let b = a;` | `let b = a;` | `let b = a.clone();` |
| Otomatis? | ✅ | ✅ | ❌ Harus ditulis |
| `a` masih bisa dipakai? | ❌ | ✅ | ✅ |
| Yang disalin | Hanya bagian stack (ptr, len, capacity) | Seluruh nilai (memang kecil) | Bagian stack **dan** isi heap |
| Biaya | Sangat murah | Sangat murah | Bisa mahal untuk data besar |
| Analogi | Menyerahkan kunci rumah | Memfotokopi selembar kertas | Membangun rumah kembar |

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `let b = a;` lalu `println!("{a}")` (a = `String`) | `E0382 borrow of moved value: a` | Pakai `b`, atau `let b = a.clone();` kalau memang butuh dua |
| `let data2 = data;` lalu pakai `data` (tuple berisi `String`) | `E0382 borrow of moved value: data` | Sama: pakai `data2`, atau clone |
| `drop(nama);` lalu pakai `nama` | `E0382 borrow of moved value: nama` | Jangan pakai variabel setelah di-drop |
| Memakai variabel setelah bloknya selesai `}` | `E0425 cannot find value ... in this scope` | Buat variabel di scope yang lebih luar |
| Menambahkan `.clone()` di mana-mana supaya error hilang | Tidak error, tapi boros memori | Pahami dulu siapa pemiliknya. Besok ada cara yang lebih baik |

### ✍️ Latihan mini
1. Tanpa menjalankan, tebak: apakah kode ini error? Kenapa? Lalu buktikan dengan `cargo run`.
   ```rust
   let skor = 90;
   let skor_baru = skor;
   println!("{skor}");
   ```
2. Tebak juga yang ini. Kalau error, perbaiki dengan **dua cara** berbeda (tanpa clone, lalu dengan clone).
   ```rust
   let kota = String::from("Gianyar");
   let kota_baru = kota;
   println!("{kota}");
   ```
3. Buat `String` berisi namamu, clone ke variabel lain, lalu tambahkan nama belakang ke salinannya dengan `push_str`. Cetak keduanya dan pastikan yang asli tidak berubah.
4. Gambar sendiri (di kertas) diagram stack dan heap untuk `let a = String::from("Bali"); let b = a;`. Tandai mana yang tidak berlaku lagi.
5. Isi tabel ini: `(i32, f64)`, `[bool; 3]`, `(String, bool)`, `char`, `String`. Mana yang `Copy`?

---

## 3. Ownership di Function

### 🤔 Apa itu?
Di bagian 2 kamu belajar bahwa kepemilikan bisa **pindah**. Sekarang kita lihat hal yang sangat sering terjadi: kepemilikan berpindah saat data **dikirim ke function** dan saat function **mengembalikan** nilai.

Aturannya sama persis dengan `let b = a;`:
- Mengirim argumen ke function = seperti `let parameter = argumen;`
- Jadi `String` akan **pindah** (move), sedangkan `i32` akan **disalin** (copy).

### 3.1 Mengirim String ke function
```rust
fn cetak(teks: String) {
    println!("Isi: {teks}");
} // ← teks keluar dari scope di sini → memorinya di-drop

fn main() {
    let pesan = String::from("Halo Budi");
    cetak(pesan); // kepemilikan pesan pindah ke parameter teks
    println!("{pesan}"); // ❌
}
```
```
error[E0382]: borrow of moved value: `pesan`
 --> src/main.rs:8:16
  |
6 |     let pesan = String::from("Halo Budi");
  |         ----- move occurs because `pesan` has type `String`, which does not implement the `Copy` trait
7 |     cetak(pesan); // kepemilikan pesan pindah ke parameter teks
  |           ----- value moved here
8 |     println!("{pesan}"); // ❌
  |                ^^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `cetak` to borrow instead if owning the value isn't necessary
 --> src/main.rs:1:16
  |
1 | fn cetak(teks: String) {
  |    -----       ^^^^^^ this parameter takes ownership of the value
  |    |
  |    in this function
help: consider cloning the value if the performance cost is acceptable
  |
7 |     cetak(pesan.clone()); // kepemilikan pesan pindah ke parameter teks
  |                ++++++++
```

Apa yang terjadi, langkah demi langkah:
```
1. let pesan = String::from("Halo Budi");   pesan 🔑 ──▶ 🏠
2. cetak(pesan);                            kunci diserahkan ke teks (di dalam cetak)
                                            pesan ❌    teks 🔑 ──▶ 🏠
3. cetak selesai, sampai di }               teks keluar dari scope → 🏠 dibongkar (drop)
4. println!("{pesan}");                     pesan sudah tidak memegang apa-apa → ERROR
```
Jadi rumah `"Halo Budi"` sudah **dibongkar di akhir function `cetak`**, bukan di akhir `main`.

Perhatikan bagian baru di error ini:
| Bagian error | Artinya |
|---|---|
| `this parameter takes ownership of the value` | "Parameter `teks: String` **mengambil kepemilikan** nilai yang dikirim" |
| `consider changing this parameter type ... to borrow instead if owning the value isn't necessary` | "Kalau function ini sebenarnya tidak perlu **memiliki** nilainya, ubah parameternya supaya hanya **meminjam**". Ini persis materi besok! |
| `help: consider cloning the value` | Jalan pintas: kirim salinannya (bagian 3.5) |

### Jebakan di dalam loop
Move di dalam loop juga sering terjadi:
```rust
fn cetak(teks: String) {
    println!("{teks}");
}

fn main() {
    let pesan = String::from("halo");
    for _ in 0..3 {
        cetak(pesan);
    }
}
```
```
error[E0382]: use of moved value: `pesan`
 --> src/main.rs:8:15
  |
6 |     let pesan = String::from("halo");
  |         ----- move occurs because `pesan` has type `String`, which does not implement the `Copy` trait
7 |     for _ in 0..3 {
  |     ------------- inside of this loop
8 |         cetak(pesan);
  |               ^^^^^ value moved here, in previous iteration of loop
```
`value moved here, in previous iteration of loop` artinya: di putaran **pertama**, `pesan` sudah pindah ke `cetak`. Di putaran **kedua**, `pesan` sudah kosong. Kuncinya hanya satu, tidak bisa diserahkan tiga kali.

### 3.2 Mengirim angka ke function
Angka adalah tipe `Copy`, jadi yang dikirim ke function adalah **salinannya**. Variabel aslinya tetap aman:
```rust
fn cetak_angka(n: i32) {
    println!("Angka di dalam function: {n}");
}

fn main() {
    let umur = 20;
    cetak_angka(umur); // yang dikirim salinan dari umur
    println!("umur masih bisa dipakai: {umur}");
}
```
Output:
```
Angka di dalam function: 20
umur masih bisa dipakai: 20
```

Bahkan kalau function mengubah parameternya, variabel asli **tidak ikut berubah**, karena yang diubah hanya salinannya:
```rust
fn tambah_sepuluh(mut n: i32) -> i32 {
    n += 10;
    n
}

fn main() {
    let skor = 50;
    let skor_baru = tambah_sepuluh(skor);
    println!("skor = {skor}, skor_baru = {skor_baru}");
}
```
Output:
```
skor = 50, skor_baru = 60
```

Inilah kenapa semua contoh function di bagian 1 tidak pernah bermasalah: parameternya `i32`, `u32`, `f64`, `bool`, dan `&str`, yang semuanya tipe `Copy`.

| Tipe argumen | Yang terjadi saat dikirim ke function | Variabel asli masih bisa dipakai? |
|---|---|---|
| `i32`, `f64`, `bool`, `char`, `&str`, dll. | **Copy** (disalin) | ✅ |
| `String` | **Move** (pindah) | ❌ |

### 3.3 Return menyerahkan kepemilikan
Kepemilikan juga bisa berpindah **keluar** dari function lewat return value. Function yang membuat `String` lalu mengembalikannya sedang **menyerahkan kunci** ke pemanggil:
```rust
fn buat_nama_lengkap(depan: &str, belakang: &str) -> String {
    let lengkap = format!("{depan} {belakang}"); // lengkap dimiliki function ini
    lengkap // kepemilikan diserahkan ke pemanggil, TIDAK di-drop
}

fn main() {
    let nama = buat_nama_lengkap("Komang", "Apriana"); // sekarang nama pemiliknya
    println!("{nama}");
} // ← nama di-drop di sini
```
Output:
```
Komang Apriana
```
Biasanya, variabel `lengkap` akan di-drop saat function selesai. Tapi karena nilainya **dikembalikan**, kepemilikannya pindah ke `nama` di `main`, jadi tidak di-drop. Rumahnya selamat, hanya pemegang kuncinya yang berganti.

Sebuah function juga bisa **menerima** String, **mengubahnya**, lalu **mengembalikannya**:
```rust
fn tambah_gelar(mut nama: String) -> String {
    nama.push_str(", S.Kom.");
    nama // kembalikan kepemilikan ke pemanggil
}

fn main() {
    let nama = String::from("Komang Apriana");
    let nama = tambah_gelar(nama); // kirim, lalu terima kembali (shadowing)
    println!("{nama}");
}
```
Output:
```
Komang Apriana, S.Kom.
```
```
main:          nama 🔑 ──▶ 🏠 "Komang Apriana"
tambah_gelar:  kunci masuk ke function, rumah direnovasi jadi "Komang Apriana, S.Kom."
main:          kunci kembali lewat return → nama (yang baru) 🔑 ──▶ 🏠
```

| Arah | Contoh | Siapa pemiliknya sesudahnya? |
|---|---|---|
| Masuk ke function | `cetak(pesan)` | Parameter function (`teks`) |
| Keluar dari function | `let nama = buat_nama_lengkap(...)` | Variabel yang menerima (`nama`) |
| Masuk lalu keluar lagi | `let nama = tambah_gelar(nama)` | Kembali ke pemanggil |

### 3.4 Pola "kembalikan lagi" yang merepotkan
Sekarang bayangkan kamu ingin membuat function yang **hanya menghitung panjang** sebuah String, lalu tetap memakai String itu sesudahnya. Dengan yang kita tahu sekarang, satu-satunya cara tanpa clone adalah: **kembalikan lagi** String-nya bersama hasilnya, dalam bentuk tuple.
```rust
fn hitung_panjang(teks: String) -> (String, usize) {
    let panjang = teks.len();
    (teks, panjang) // kembalikan teks-nya juga, supaya bisa dipakai lagi
}

fn main() {
    let kalimat = String::from("Belajar Rust di Bali");
    let (kalimat, panjang) = hitung_panjang(kalimat);
    println!("'{kalimat}' panjangnya {panjang} huruf");
}
```
Output:
```
'Belajar Rust di Bali' panjangnya 20 huruf
```

Berhasil, tapi... **repot sekali**:
- Function yang seharusnya hanya mengembalikan angka jadi harus mengembalikan tuple
- Pemanggil harus selalu "menangkap kembali" String-nya
- Bayangkan kalau ada 3 function yang hanya ingin **melihat** String itu:
```rust
fn hitung_panjang(teks: String) -> (String, usize) {
    let panjang = teks.len();
    (teks, panjang)
}

fn hitung_spasi(teks: String) -> (String, usize) {
    let spasi = teks.matches(' ').count();
    (teks, spasi)
}

fn ada_kata_rust(teks: String) -> (String, bool) {
    let ada = teks.contains("Rust");
    (teks, ada)
}

fn main() {
    let kalimat = String::from("Belajar Rust di Bali");
    let (kalimat, panjang) = hitung_panjang(kalimat);
    let (kalimat, spasi) = hitung_spasi(kalimat);
    let (kalimat, ada_rust) = ada_kata_rust(kalimat);
    println!("{kalimat}");
    println!("Panjang: {panjang}, spasi: {spasi}, ada kata Rust: {ada_rust}");
}
```
Output:
```
Belajar Rust di Bali
Panjang: 20, spasi: 3, ada kata Rust: true
```
Ini seperti meminjamkan buku ke teman hanya untuk dibaca sampulnya, tapi caranya dengan **menyerahkan kepemilikan buku** lalu memintanya **menyerahkan kembali** secara resmi. Bisa, tapi melelahkan. 😩

### 3.5 Clone sebagai jalan pintas
Cara lain yang sering dipakai pemula: kirim **salinannya**, supaya yang asli tetap dimiliki `main`. Ini juga yang disarankan compiler di bagian `help:`:
```rust
fn cetak(teks: String) {
    println!("{teks}");
}

fn main() {
    let pesan = String::from("halo");
    for _ in 0..3 {
        cetak(pesan.clone()); // kirim salinan, pesan tetap milik main
    }
    println!("Pesan asli masih ada: {pesan}");
}
```
Output:
```
halo
halo
halo
Pesan asli masih ada: halo
```

Ini **berhasil**, dan untuk program kecil tidak masalah. Tapi kenapa tidak ideal?
| Masalah | Penjelasan |
|---|---|
| **Boros** | Setiap `.clone()` membuat rumah baru di heap, lalu langsung dibongkar lagi di akhir `cetak`. Di contoh atas, 3 kali bangun dan 3 kali bongkar, hanya untuk **mencetak** |
| **Tidak masuk akal** | `cetak` hanya perlu **melihat** teksnya. Ia tidak perlu **memiliki** salinan sendiri |
| **Menutupi masalah** | Kalau `.clone()` dipakai hanya supaya error hilang, kamu tidak belajar memahami siapa pemilik data |

### 3.6 Solusi yang lebih baik ada besok
Coba ingat lagi pesan error di bagian 3.1:
```
note: consider changing this parameter type in function `cetak` to borrow instead
      if owning the value isn't necessary
```
Compiler sudah memberi petunjuk: kalau function **tidak perlu memiliki** nilainya, cukup **pinjam** saja (*borrow*).

Analogi kunci rumah: daripada **menyerahkan** kunci (move) atau **membangun rumah kembar** (clone), kamu cukup **meminjamkan** kunci ke tamu sebentar. Tamu masuk, melihat-lihat, lalu kuncinya otomatis kembali ke kamu. Kamu tetap pemiliknya.

Di Rust, meminjam ditulis dengan simbol **`&`**. Itulah materi **Day 7: References & Borrowing**. Dengan borrowing, ketiga function di bagian 3.4 tidak perlu mengembalikan tuple lagi, dan contoh loop di bagian 3.5 tidak perlu `.clone()` lagi.

> 💡 Kamu sebenarnya sudah memakai "meminjam" tanpa sadar: `&str` dan `read_line(&mut input)` dari Day 5 sama-sama memakai `&`. Besok semuanya akan masuk akal.

| Cara | Kode | Kelebihan | Kekurangan |
|---|---|---|---|
| Move | `fn f(s: String)` | Function benar-benar memiliki datanya | Pemanggil kehilangan datanya |
| Kembalikan lagi | `fn f(s: String) -> (String, usize)` | Pemanggil mendapat datanya kembali | Repot, kode jadi panjang |
| Clone | `f(s.clone())` | Mudah, cepat ditulis | Boros memori dan waktu |
| **Borrow** (besok) | Pakai `&` | Hemat **dan** rapi | Ada aturan baru yang perlu dipelajari |

### Kapan function memang sebaiknya mengambil kepemilikan?
Move tidak selalu buruk. Function **sebaiknya** mengambil kepemilikan kalau ia memang **memakai habis** atau **mengubah dan mengembalikan** datanya, seperti `tambah_gelar` di bagian 3.3. Contoh lain: function yang menyimpan data ke dalam sebuah daftar (Day 12).

Pertanyaan yang bisa kamu tanyakan setiap membuat function: **"Apakah function ini perlu memiliki datanya, atau cukup melihat?"**
- Perlu memiliki → parameter `String` (move)
- Cukup melihat → pinjam (`&`, besok)

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan (untuk hari ini) |
|---|---|---|
| `cetak(pesan);` lalu `println!("{pesan}")` | `E0382 borrow of moved value: pesan` + `note: ... this parameter takes ownership of the value` | Kembalikan lagi dari function, atau `cetak(pesan.clone())`. Besok: borrowing |
| `cetak(pesan);` di dalam loop | `E0382 use of moved value: pesan` + `value moved here, in previous iteration of loop` | `cetak(pesan.clone())`, atau besok: borrowing |
| `let nama = tambah_gelar(nama);` ditulis `tambah_gelar(nama);` saja | Tidak error di baris itu, tapi hasilnya hilang dan `nama` tidak bisa dipakai lagi (E0382 kalau dipakai) | Tangkap hasilnya: `let nama = tambah_gelar(nama);` |
| Mengira mengubah parameter `i32` ikut mengubah variabel asli | Tidak error, tapi hasilnya tidak sesuai harapan | Kembalikan nilai barunya lewat return |

### ✍️ Latihan mini
1. Buat function `teriak(teks: String) -> String` yang mengembalikan teks dalam huruf besar ditambah `"!"` (misalnya `"halo"` → `"HALO!"`). Panggil dari `main` dan cetak hasilnya.
2. Setelah memanggil `teriak(kata)`, coba cetak `kata`. Baca error-nya. Lalu perbaiki dengan cara **menangkap kembali** hasilnya.
3. Buat function `hitung_huruf_a(teks: String) -> (String, usize)` yang menghitung berapa kali huruf `a` muncul (petunjuk: `teks.matches('a').count()`), dan mengembalikan teks-nya juga.
4. Buat function `gandakan(n: i32) -> i32`. Di `main`, kirim sebuah variabel ke function itu, lalu cetak variabel asli **dan** hasilnya. Kenapa variabel asli tidak error dan tidak berubah?
5. Untuk setiap function berikut, jawab: "perlu memiliki" atau "cukup melihat"? (a) mencetak nama, (b) menghitung panjang teks, (c) menambahkan gelar ke nama lalu mengembalikannya.

---

## 4. Rangkuman

| Topik | Inti |
|---|---|
| Function | Kumpulan perintah bernama: `fn nama(param: Tipe) -> TipeReturn { ... }` |
| Nama function | `snake_case`, kata kerja yang jelas. Urutan penulisan function bebas |
| Parameter & argumen | Parameter = "kotak" di definisi (tipe **wajib**). Argumen = nilai saat memanggil. Jumlah, urutan, dan tipe harus cocok |
| Return value | `-> Tipe`, dan baris terakhir **tanpa `;`** menjadi nilai yang dikembalikan |
| Statement vs expression | Statement melakukan sesuatu, expression menghasilkan nilai. `;` mengubah expression menjadi statement |
| Early return | `return nilai;` untuk keluar lebih awal. Jangan pakai `return` di baris terakhir |
| Banyak nilai | Bungkus dalam tuple: `-> (i32, i32)`, lalu bongkar dengan `let (a, b) = ...` |
| Unit `()` | Nilai "kosong" untuk function tanpa `->`. Tidak perlu ditulis |
| `format!` | Seperti `println!`, tapi menghasilkan `String` |
| Recursion | Function memanggil dirinya sendiri. Wajib punya **base case**. Hati-hati stack overflow dan overflow angka |
| Testing | `#[cfg(test)] mod tests { use super::*; #[test] fn ... }`. Test function yang **mengembalikan nilai** |
| Dead code warning | Function yang hanya dipakai test dianggap tidak terpakai saat `cargo run` |
| Ownership | 3 aturan: satu nilai satu pemilik, hanya satu pemilik dalam satu waktu, nilai di-drop saat pemilik keluar scope |
| Move | `String` berpindah pemilik saat di-assign atau dikirim ke function. Pemilik lama tidak bisa dipakai lagi |
| Clone | `.clone()` membuat salinan penuh (stack + heap). Aman tapi ada biayanya |
| Copy | Tipe kecil di stack (`i32`, `f64`, `bool`, `char`, `&str`) otomatis disalin, tidak pindah |
| Ownership di function | Kirim `String` = move. Kirim angka = copy. Return = menyerahkan kepemilikan ke pemanggil |
| Solusi lebih baik | **Borrowing** dengan `&` (Day 7) |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Apa beda **parameter** dan **argumen**?
2. Kenapa `fn tambah(a: i32, b: i32) -> i32 { a + b; }` error? Apa arti `found ()` di pesan error-nya?
3. Kapan sebaiknya memakai `return`?
4. Apa dua bagian wajib dari recursion, dan apa yang terjadi kalau salah satunya tidak ada?
5. Kenapa function yang hanya dipakai di dalam `mod tests` memunculkan warning `function is never used` saat `cargo run`?
6. Sebutkan 3 aturan ownership.
7. Kenapa `let b = a;` membuat `a` tidak bisa dipakai kalau `a` bertipe `String`, tapi tidak kalau `a` bertipe `i32`?
8. Apa itu **double free**, dan bagaimana move mencegahnya?
9. Setelah `cetak(pesan)` dengan `fn cetak(teks: String)`, kapan memori `pesan` dibebaskan?
10. Kenapa `.clone()` bukan solusi terbaik untuk function yang hanya ingin **melihat** sebuah String?

<details>
<summary>Lihat jawaban</summary>

1. Parameter adalah variabel di **definisi** function (lengkap dengan tipenya, misalnya `nama: &str`). Argumen adalah **nilai** yang dikirim saat memanggil (misalnya `"Komang"`).
2. Karena `;` mengubah `a + b` menjadi statement, sehingga nilainya dibuang dan function tidak mengembalikan apa-apa. "Tidak ada apa-apa" di Rust ditulis `()` (unit), padahal function menjanjikan `i32`.
3. Hanya untuk **keluar lebih awal** dari function (early return). Di baris terakhir cukup tulis nilainya tanpa `;`.
4. **Base case** (kondisi berhenti) dan **recursive case** (memanggil diri sendiri dengan masalah yang lebih kecil). Tanpa base case, function terus memanggil dirinya sampai **stack overflow**.
5. Karena `#[cfg(test)]` membuat isi `mod tests` dibuang saat `cargo run`. Akibatnya tidak ada yang memanggil function itu, sehingga compiler menganggapnya kode mati (*dead code*).
6. (1) Setiap nilai punya pemilik. (2) Hanya ada satu pemilik dalam satu waktu. (3) Saat pemilik keluar dari scope, nilainya di-drop.
7. `String` punya data di heap, jadi `let b = a;` **memindahkan** kepemilikan (move) supaya hanya ada satu pemilik. `i32` adalah tipe `Copy` yang seluruhnya di stack, jadi nilainya langsung **disalin**.
8. Double free adalah membebaskan memori yang sama dua kali, yang bisa membuat program crash atau tidak aman. Dengan move, hanya ada **satu** pemilik, jadi memori hanya dibebaskan **sekali**.
9. Di akhir function `cetak` (saat parameter `teks` keluar dari scope), bukan di akhir `main`.
10. Karena `.clone()` menyalin seluruh isi heap, padahal function itu hanya perlu melihat. Itu boros memori dan waktu. Cara yang lebih baik adalah **meminjam** (borrowing), yang dipelajari di Day 7.

</details>

---

## 5. Challenge

### 🟡 Kalkulator Function
Buat program kalkulator di project `D06-Function-Ownership` (atau project baru `kalkulator_function`). Setiap operasi **wajib** menjadi function sendiri, dan setiap function hitungan wajib punya unit test.

**Function yang harus dibuat:**
```rust
fn tambah(a: f64, b: f64) -> f64
fn kurang(a: f64, b: f64) -> f64
fn kali(a: f64, b: f64) -> f64
fn bagi(a: f64, b: f64) -> f64
fn luas_persegi_panjang(panjang: f64, lebar: f64) -> f64
fn keliling_persegi_panjang(panjang: f64, lebar: f64) -> f64
fn buat_salam(nama: String) -> String
```

**Kenapa pakai `f64`, bukan `i32`?**
Coba pikirkan pembagian dengan nol:
| Tipe | `10 / 0` | Akibatnya |
|---|---|---|
| Bilangan bulat (`i32`) | Program **panic**: `attempt to divide by zero` | Program berhenti mendadak |
| Desimal (`f64`) | Menghasilkan `inf` (*infinity*, tak hingga) | Program tetap jalan |

Selain itu, `f64` juga bisa menampilkan hasil seperti `10 / 4 = 2.5`, sedangkan `i32` akan membulatkannya jadi `2`. Jadi untuk kalkulator, `f64` lebih cocok.

> 💡 Di `f64`, `10.0 / 0.0` menghasilkan `inf`, `-10.0 / 0.0` menghasilkan `-inf`, dan `0.0 / 0.0` menghasilkan `NaN` (*Not a Number*, "bukan angka").

**Tentang `buat_salam`:**
Function ini menerima `String` (bukan `&str`), jadi **mengambil kepemilikan** nama. Ia mengembalikan salam berupa `String` baru, misalnya `"Halo, Komang! Selamat datang di Kalkulator Function."`. Setelah memanggil `buat_salam(nama)`, variabel `nama` **tidak bisa dipakai lagi** di `main`. Tulis komentar di kodemu yang menjelaskan kenapa.

**Alur program:**
1. Minta nama user, lalu cetak salam dari `buat_salam`
2. Minta angka pertama dan angka kedua (pakai `read_line` + `trim` + `parse::<f64>()` + `expect`, seperti Day 5)
3. Cetak hasil keempat operasi, luas, dan keliling

**Contoh output** (input user: `Komang`, `12`, `4`):
```
=== Kalkulator Function ===
Siapa nama kamu? Komang
Halo, Komang! Selamat datang di Kalkulator Function.
Masukkan angka pertama: 12
Masukkan angka kedua: 4

12 + 4 = 16
12 - 4 = 8
12 x 4 = 48
12 / 4 = 3

Persegi panjang 12 x 4
Luas     = 48
Keliling = 32
```

Contoh lain (input: `Budi`, `10`, `0`):
```
=== Kalkulator Function ===
Siapa nama kamu? Budi
Halo, Budi! Selamat datang di Kalkulator Function.
Masukkan angka pertama: 10
Masukkan angka kedua: 0

10 + 0 = 10
10 - 0 = 10
10 x 0 = 0
10 / 0 = inf

Persegi panjang 10 x 0
Luas     = 0
Keliling = 20
```

**Syarat:**
- Semua function di atas dibuat dan dipakai di `main` (tidak boleh ada warning `function is never used`)
- Function hitungan **tidak boleh** memakai `println!`. Mereka hanya menghitung dan mengembalikan nilai. Yang mencetak hanya `main`
- Minimal **6 unit test** di dalam `#[cfg(test)] mod tests` dengan `use super::*;`, misalnya:
  - `tambah(2.0, 3.0)` hasilnya `5.0`
  - `kurang(10.0, 4.0)` hasilnya `6.0`
  - `kali(3.0, 4.0)` hasilnya `12.0`
  - `bagi(10.0, 4.0)` hasilnya `2.5`
  - `bagi(1.0, 0.0)` hasilnya `f64::INFINITY`
  - `luas_persegi_panjang(5.0, 3.0)` hasilnya `15.0`
  - `keliling_persegi_panjang(5.0, 3.0)` hasilnya `16.0`
  - `buat_salam(String::from("Komang"))` hasilnya `"Halo, Komang! Selamat datang di Kalkulator Function."`
- `cargo test` lulus semua
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**

**Petunjuk:**
- Supaya teks pertanyaan dan jawaban user ada di baris yang sama, pakai `print!` lalu `io::stdout().flush().expect("gagal flush");` sebelum `read_line`. Kamu perlu `use std::io::{self, Write};` di baris paling atas.
- Membaca angka dua kali itu kode yang berulang. Bagaimana kalau kamu buat function `baca_angka(pertanyaan: &str) -> f64` yang menampilkan pertanyaan, membaca input, lalu mengembalikan angkanya? (Function ini tidak perlu dites, karena membaca keyboard.)
- Untuk nama, baca dengan `read_line`, lalu ubah jadi `String` yang bersih dengan `.trim().to_string()`.
- Untuk membandingkan `f64` di test, `assert_eq!(bagi(10.0, 4.0), 2.5);` aman untuk angka-angka sederhana seperti contoh di atas.

**Bonus:**
- Tampilkan hasil bagi dengan 2 angka di belakang koma: `{:.2}` (misalnya `10 / 3 = 3.33`)
- Tambahkan function `pangkat(basis: f64, eksponen: u32) -> f64` versi **recursive**, lengkap dengan test-nya
- Tambahkan function `sisa_bagi(a: i32, b: i32) -> i32` dan pikirkan: apa yang terjadi kalau `b` bernilai `0`? Tulis jawabanmu sebagai komentar.

---

⬅️ **Sebelumnya: [Day 05: Control Flow](../D05-Control-Flow/README.md)**

➡️ **Selanjutnya: [Day 07: References, Borrowing & Slice](../D07-Borrowing-Slice/README.md)**
