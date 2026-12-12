# 🦀 Day 10: Generic, Operator & Option

> **Target hari ini:** kamu bisa menulis **satu** function atau struct yang bekerja untuk banyak tipe sekaligus (generic), membuat struct buatanmu bisa dijumlahkan dengan `+`, memakai `Option` untuk nilai yang "mungkin ada, mungkin tidak", dan membandingkan atau mengurutkan data dengan `==`, `<`, `max`, dan `sort`.
>
> ⏱️ Perkiraan waktu: 5–6 jam. Ini hari yang **berat** 🔴, jadi sangat disarankan dipecah menjadi 2 hari: hari pertama bagian 1 dan 2 (Generic dan Operator), hari kedua bagian 3 dan 4 (Option dan Comparing).

> 💡 Hari ini banyak memakai **trait** dari Day 9. Kalau kamu lupa, ingat saja satu kalimat ini: **trait adalah daftar kemampuan** yang bisa dimiliki sebuah tipe. `Display` artinya "bisa dicetak dengan `{}`", `Debug` artinya "bisa dicetak dengan `{:?}`". Hari ini kamu akan bertemu banyak trait baru dengan pola yang sama.

## Daftar Isi
1. [Generic](#1-generic)
   - [1.1 Masalahnya: function kembar](#11-masalahnya-function-kembar)
   - [1.2 Function generic pertama](#12-function-generic-pertama)
   - [1.3 Trait bound: syarat untuk T](#13-trait-bound-syarat-untuk-t)
   - [1.4 Klausa where](#14-klausa-where)
   - [1.5 Struct generic](#15-struct-generic)
   - [1.6 Method pada struct generic](#16-method-pada-struct-generic)
   - [1.7 Enum generic](#17-enum-generic)
   - [1.8 Kapan Rust tidak bisa menebak tipe](#18-kapan-rust-tidak-bisa-menebak-tipe)
   - [1.9 Monomorphization: generic itu gratis](#19-monomorphization-generic-itu-gratis)
2. [Overloadable Operators](#2-overloadable-operators)
   - [2.1 Operator sebenarnya adalah trait](#21-operator-sebenarnya-adalah-trait)
   - [2.2 Menjumlahkan struct sendiri dengan Add](#22-menjumlahkan-struct-sendiri-dengan-add)
   - [2.3 Sub dan Neg](#23-sub-dan-neg)
   - [2.4 Mul dengan tipe yang berbeda](#24-mul-dengan-tipe-yang-berbeda)
   - [2.5 AddAssign untuk operator gabungan](#25-addassign-untuk-operator-gabungan)
   - [2.6 Index: operator kurung siku](#26-index-operator-kurung-siku)
   - [2.7 Operator untuk struct generic](#27-operator-untuk-struct-generic)
   - [2.8 Daftar operator dan trait-nya](#28-daftar-operator-dan-trait-nya)
   - [2.9 Kapan sebaiknya overload operator?](#29-kapan-sebaiknya-overload-operator)
3. [Optional Values](#3-optional-values)
   - [3.1 Kisah null, kesalahan satu miliar dolar](#31-kisah-null-kesalahan-satu-miliar-dolar)
   - [3.2 Option: Some atau None](#32-option-some-atau-none)
   - [3.3 Option bukan isinya](#33-option-bukan-isinya)
   - [3.4 Function yang mengembalikan Option](#34-function-yang-mengembalikan-option)
   - [3.5 Membuka Option dengan match](#35-membuka-option-dengan-match)
   - [3.6 if let dan let else](#36-if-let-dan-let-else)
   - [3.7 unwrap dan expect](#37-unwrap-dan-expect)
   - [3.8 Nilai cadangan: unwrap_or dan teman-temannya](#38-nilai-cadangan-unwrap_or-dan-teman-temannya)
   - [3.9 Operator tanda tanya pada Option](#39-operator-tanda-tanya-pada-option)
   - [3.10 Option di dalam struct](#310-option-di-dalam-struct)
   - [3.11 Mengetes function yang mengembalikan Option](#311-mengetes-function-yang-mengembalikan-option)
   - [3.12 Intip besok: map dan and_then](#312-intip-besok-map-dan-and_then)
4. [Comparing](#4-comparing)
   - [4.1 Sama atau tidak: PartialEq](#41-sama-atau-tidak-partialeq)
   - [4.2 Lebih besar atau lebih kecil: PartialOrd](#42-lebih-besar-atau-lebih-kecil-partialord)
   - [4.3 Cara derive membandingkan](#43-cara-derive-membandingkan)
   - [4.4 Eq dan Ord, dan kenapa f64 hanya Partial](#44-eq-dan-ord-dan-kenapa-f64-hanya-partial)
   - [4.5 Ordering dan cmp](#45-ordering-dan-cmp)
   - [4.6 max dan min](#46-max-dan-min)
   - [4.7 Mengurutkan array dengan sort](#47-mengurutkan-array-dengan-sort)
   - [4.8 Mengurutkan f64](#48-mengurutkan-f64)
   - [4.9 Menulis PartialEq sendiri](#49-menulis-partialeq-sendiri)
   - [4.10 Menulis PartialOrd sendiri](#410-menulis-partialord-sendiri)
5. [Rangkuman](#5-rangkuman)
6. [Challenge](#6-challenge)

---

## 1. Generic

### 🤔 Apa itu?
**Generic** adalah cara menulis kode **sekali** yang bisa dipakai untuk **banyak tipe data**. Tipenya dikosongkan dulu, lalu diisi belakangan saat kode itu dipakai.

Bayangkan sebuah **formulir kosong**:
```
FORMULIR PENDAFTARAN
Nama   : ____________
Kelas  : ____________
```
Formulirnya dicetak **sekali**, tapi bisa diisi oleh Komang, Budi, atau siapa pun. Bagian yang kosong (`____`) baru diisi saat formulir dipakai.

Generic sama persis. Kamu menulis function dengan "tipe kosong", biasanya diberi nama `T`. Saat function dipanggil dengan `i32`, `T` menjadi `i32`. Saat dipanggil dengan `f64`, `T` menjadi `f64`.

Analogi lain: **wadah serbaguna** (misalnya kotak bekal). Kotaknya sama, isinya bisa nasi, roti, atau buah. Kamu tidak perlu membeli kotak khusus untuk setiap jenis makanan.

| Istilah | Arti sederhana |
|---|---|
| **Generic** | Kode yang tipenya "dikosongkan" supaya bisa dipakai untuk banyak tipe |
| **Type parameter** (parameter tipe) | Nama untuk tipe yang dikosongkan, biasanya `T`. Ditulis di dalam `< >` |
| **Trait bound** (batasan trait) | Syarat untuk `T`, misalnya "`T` harus bisa dibandingkan" |
| **Konkret** | Tipe yang sudah jelas, misalnya `i32`, `f64`, `String`. Lawan dari generic |

Sebenarnya kamu **sudah memakai** generic sejak lama tanpa sadar:
- `&[i32]` dan `&[&str]` adalah slice (Day 7). Slice bekerja untuk tipe isi apa pun: itu generic.
- `[i32; 3]` dan `[f64; 3]` adalah array dengan tipe isi yang berbeda.
- `parse::<i32>()` di Day 5: tanda `::<i32>` itu mengisi parameter tipe milik `parse`.

Hari ini kamu belajar **membuat** generic sendiri.

### 1.1 Masalahnya: function kembar

Misalkan kamu ingin mencari angka terbesar di sebuah daftar. Untuk `i32` kamu menulis:
```rust
fn terbesar_i32(daftar: &[i32]) -> i32 {
    let mut terbesar = daftar[0];
    for item in daftar {
        if *item > terbesar {
            terbesar = *item;
        }
    }
    terbesar
}

fn terbesar_f64(daftar: &[f64]) -> f64 {
    let mut terbesar = daftar[0];
    for item in daftar {
        if *item > terbesar {
            terbesar = *item;
        }
    }
    terbesar
}

fn main() {
    let umur = [25, 17, 42, 30];
    let suhu = [30.5, 28.0, 33.2, 29.9];

    println!("Umur tertua   : {}", terbesar_i32(&umur));
    println!("Suhu tertinggi: {}", terbesar_f64(&suhu));
}
```
Output:
```
Umur tertua   : 42
Suhu tertinggi: 33.2
```

> 💡 Ingat dari Day 7: `item` di dalam `for item in daftar` adalah **reference** (`&i32`). Tanda `*` di `*item` artinya "ambil nilai yang ditunjuk reference itu".

Perhatikan: isi kedua function **persis sama**. Bedanya hanya tipe `i32` dan `f64`. Kalau nanti butuh versi `u8`, `char`, `u64`, kamu harus menyalin function yang sama berkali-kali. Kalau ada bug, kamu harus memperbaikinya di semua salinan. Ini persis masalah yang dulu diselesaikan oleh function (Day 6), hanya saja sekarang yang berulang adalah **tipenya**.

Solusinya: tulis sekali dengan generic.

### 1.2 Function generic pertama

Kita mulai dari function paling sederhana: menukar dua nilai.
```rust
fn tukar<T>(a: T, b: T) -> (T, T) {
    (b, a)
}

fn main() {
    println!("{:?}", tukar(1, 2));
    println!("{:?}", tukar("kiri", "kanan"));
    println!("{:?}", tukar(true, false));
    println!("{:?}", tukar(1.5, 2.5));
}
```
Output:
```
(2, 1)
("kanan", "kiri")
(false, true)
(2.5, 1.5)
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `fn tukar` | Function biasa bernama `tukar` |
| `<T>` | "Function ini punya **satu tipe kosong** bernama `T`." Ditulis **setelah nama function**, sebelum `(` |
| `a: T, b: T` | Parameter `a` dan `b` bertipe `T`. Keduanya harus bertipe **sama** |
| `-> (T, T)` | Mengembalikan tuple berisi dua nilai bertipe `T` |

Saat kamu memanggil `tukar(1, 2)`, Rust melihat argumennya `i32`, lalu mengisi `T = i32`. Saat memanggil `tukar("kiri", "kanan")`, Rust mengisi `T = &str`. Kamu **tidak perlu** menulis tipenya, Rust menebaknya sendiri (*type inference*).

### Nama parameter tipe
Nama `T` hanya kebiasaan (singkatan *Type*). Kamu boleh memakai nama lain, tapi programmer Rust biasanya memakai satu huruf kapital:

| Nama | Biasa dipakai untuk |
|---|---|
| `T` | Tipe apa saja (pilihan pertama) |
| `U` | Tipe kedua, kalau butuh dua tipe berbeda |
| `E` | Tipe error (*Error*), misalnya di `Result<T, E>` |
| `K`, `V` | Kunci dan nilai (*Key*, *Value*), dipakai di Day 12 |

### `T` harus sama di satu panggilan
Karena `a` dan `b` sama-sama `T`, keduanya harus bertipe sama:
```rust
fn tukar<T>(a: T, b: T) -> (T, T) {
    (b, a)
}

fn main() {
    let hasil = tukar(1, "dua");
    println!("{:?}", hasil);
}
```
Error:
```
error[E0308]: mismatched types
 --> src/main.rs:6:26
  |
6 |     let hasil = tukar(1, "dua");
  |                 ----- -  ^^^^^ expected integer, found `&str`
  |                 |     |
  |                 |     expected all arguments to be this integer type because they need to match the type of this parameter
  |                 arguments to this function are incorrect
```
Argumen pertama membuat `T = integer`, jadi argumen kedua juga harus integer. Kalau memang butuh dua tipe berbeda, pakai dua parameter tipe: `<T, U>` (dibahas di bagian 1.5).

### Generic dengan slice
Function generic juga bisa menerima slice `&[T]`, yaitu "potongan daftar berisi apa saja":
```rust
fn pertama<T>(daftar: &[T]) -> &T {
    &daftar[0]
}

fn main() {
    let angka = [10, 20, 30];
    let nama = ["Komang", "Budi", "Wayan"];

    println!("{}", pertama(&angka));
    println!("{}", pertama(&nama));
}
```
Output:
```
10
Komang
```
Function `pertama` tidak peduli isinya angka atau teks. Ia hanya mengambil elemen pertama dan mengembalikan reference ke elemen itu.

> 💡 `pertama(&[])` dengan slice kosong akan **panic** karena `daftar[0]` tidak ada. Di bagian 3 kamu akan belajar cara yang lebih aman dengan `Option`.

### ✍️ Latihan mini
1. Buat function generic `duplikat<T: Copy>(x: T) -> (T, T)` yang mengembalikan `(x, x)`. Panggil dengan `5`, `'A'`, dan `true`. (Arti `: Copy` dijelaskan di bagian berikutnya.)
2. Buat function generic `terakhir<T>(daftar: &[T]) -> &T` yang mengembalikan elemen terakhir. Petunjuk: `daftar.len() - 1`.

### 1.3 Trait bound: syarat untuk T

Sekarang kita coba membuat `terbesar` versi generic. Cukup ganti `i32` dengan `T`:
```rust
fn terbesar<T>(daftar: &[T]) -> T {
    let mut terbesar = daftar[0];
    for item in daftar {
        if *item > terbesar {
            terbesar = *item;
        }
    }
    terbesar
}

fn main() {
    println!("{}", terbesar(&[3, 9, 4]));
}
```
Error:
```
error[E0369]: binary operation `>` cannot be applied to type `T`
 --> src/main.rs:4:18
  |
4 |         if *item > terbesar {
  |            ----- ^ -------- T
  |            |
  |            T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn terbesar<T: std::cmp::PartialOrd>(daftar: &[T]) -> T {
  |              ++++++++++++++++++++++
```

### Kenapa error?
`T` artinya "tipe **apa saja**". Apa saja itu termasuk tipe yang **tidak bisa** dibandingkan dengan `>`. Misalnya, struct `Kucing` buatanmu: kucing mana yang "lebih besar"? Tidak jelas. Rust tidak mau menebak, jadi ia menolak.

Solusinya: beri **syarat** untuk `T`. Syarat ini disebut **trait bound**. Kalimatnya kira-kira: "`T` boleh tipe apa saja, **asalkan** punya kemampuan dibandingkan."

Kemampuan "bisa dibandingkan dengan `<` dan `>`" adalah trait bernama **`PartialOrd`** (dibahas lengkap di bagian 4). Ikuti saran compiler:
```rust
fn terbesar<T: PartialOrd>(daftar: &[T]) -> T {
    let mut terbesar = daftar[0];
    for item in daftar {
        if *item > terbesar {
            terbesar = *item;
        }
    }
    terbesar
}

fn main() {
    println!("{}", terbesar(&[3, 9, 4]));
}
```
Error baru:
```
error[E0508]: cannot move out of type `[T]`, a non-copy slice
 --> src/main.rs:2:24
  |
2 |     let mut terbesar = daftar[0];
  |                        ^^^^^^^^^
  |                        |
  |                        cannot move out of here
  |                        move occurs because `daftar[_]` has type `T`, which does not implement the `Copy` trait
```
Ingat Day 6: menyalin nilai seperti `let a = b;` hanya boleh untuk tipe **`Copy`** (angka, `bool`, `char`). Untuk tipe lain seperti `String`, nilainya **pindah** (move). Di sini kita mencoba memindahkan elemen keluar dari slice **pinjaman**, dan itu dilarang. Karena `T` bisa saja `String`, Rust menolak.

Solusinya: tambah syarat kedua, "`T` juga harus `Copy`". Beberapa syarat digabung dengan tanda `+`:
```rust
fn terbesar<T: PartialOrd + Copy>(daftar: &[T]) -> T {
    let mut terbesar = daftar[0];
    for item in daftar {
        if *item > terbesar {
            terbesar = *item;
        }
    }
    terbesar
}

fn main() {
    let umur = [25, 17, 42, 30];
    let suhu = [30.5, 28.0, 33.2, 29.9];
    let huruf = ['k', 'o', 'm', 'a', 'n', 'g'];

    println!("Umur tertua   : {}", terbesar(&umur));
    println!("Suhu tertinggi: {}", terbesar(&suhu));
    println!("Huruf terakhir: {}", terbesar(&huruf));
}
```
Output:
```
Umur tertua   : 42
Suhu tertinggi: 33.2
Huruf terakhir: o
```
Satu function, tiga tipe. 🎉 (Huruf "terbesar" artinya paling akhir di urutan abjad.)

### Membedah syaratnya
```
fn terbesar<T: PartialOrd + Copy>(daftar: &[T]) -> T
            │  │            │
            │  │            └── syarat 2: T bisa disalin otomatis
            │  └── syarat 1: T bisa dibandingkan dengan < dan >
            └── tipe kosong bernama T
```

### Versi tanpa `Copy`: kembalikan reference
Syarat `Copy` membuat function ini tidak bisa dipakai untuk `String`. Ada cara lain: jangan salin nilainya, cukup kembalikan **reference** ke elemen terbesar.
```rust
fn terbesar<T: PartialOrd>(daftar: &[T]) -> &T {
    let mut terbesar = &daftar[0];
    for item in daftar {
        if item > terbesar {
            terbesar = item;
        }
    }
    terbesar
}

fn main() {
    let umur = [25, 17, 42, 30];
    let nama = [
        String::from("Budi"),
        String::from("Wayan"),
        String::from("Komang"),
    ];

    println!("{}", terbesar(&umur));
    println!("{}", terbesar(&nama));
}
```
Output:
```
42
Wayan
```
Sekarang `terbesar` hanya **menunjuk** ke elemen di dalam slice, tanpa memindahkan atau menyalin. Syarat `Copy` tidak dibutuhkan lagi, jadi `String` pun bisa. Kamu akan memakai pola ini di Challenge.

> 💡 `String` dibandingkan menurut urutan abjad (seperti kamus), jadi `"Wayan"` dianggap paling besar.

### Syarat yang sering dipakai
| Trait bound | Artinya `T` bisa... | Contoh pemakaian di dalam function |
|---|---|---|
| `PartialOrd` | dibandingkan `<`, `>`, `<=`, `>=` | `if a > b` |
| `PartialEq` | dibandingkan `==` dan `!=` | `if a == b` |
| `Copy` | disalin otomatis | `let x = daftar[0];` |
| `Clone` | disalin dengan `.clone()` | `let x = daftar[0].clone();` |
| `std::fmt::Display` | dicetak dengan `{}` | `println!("{}", x)` |
| `std::fmt::Debug` | dicetak dengan `{:?}` | `println!("{:?}", x)` |

Contoh lain: mencetak isi slice butuh `Display`. Tanpa syarat itu:
```rust
fn cetak_semua<T>(daftar: &[T]) {
    for item in daftar {
        println!("- {}", item);
    }
}

fn main() {
    cetak_semua(&[1, 2, 3]);
}
```
Error:
```
error[E0277]: `T` doesn't implement `std::fmt::Display`
 --> src/main.rs:3:26
  |
3 |         println!("- {}", item);
  |                     --   ^^^^ `T` cannot be formatted with the default formatter
  |                     |
  |                     required by this formatting parameter
  |
help: consider restricting type parameter `T` with trait `Display`
  |
1 | fn cetak_semua<T: std::fmt::Display>(daftar: &[T]) {
  |                 +++++++++++++++++++
```
Versi yang benar, dengan `use` supaya tidak perlu menulis `std::fmt::` berulang kali:
```rust
use std::fmt::Display;

fn cetak_semua<T: Display>(daftar: &[T]) {
    for item in daftar {
        println!("- {}", item);
    }
}

fn main() {
    cetak_semua(&[1, 2, 3]);
    cetak_semua(&["kopi", "teh"]);
}
```
Output:
```
- 1
- 2
- 3
- kopi
- teh
```

> 💡 **Pola penting:** compiler Rust hampir selalu memberi tahu syarat yang kurang lewat baris `help: consider restricting type parameter T with trait ...`. Kalau bingung syarat apa yang dibutuhkan, tulis dulu tanpa syarat, lalu baca error-nya.

### Hubungan dengan `impl Trait` dari Day 9
Di Day 9 kamu menulis parameter seperti `x: impl Display`. Itu sebenarnya **singkatan** dari generic dengan trait bound:
```rust
use std::fmt::Display;

// Dua function ini artinya sama
fn cetak_a(x: impl Display) {
    println!("[{}]", x);
}

fn cetak_b<T: Display>(x: T) {
    println!("[{}]", x);
}

// Bedanya terlihat kalau ada dua parameter
fn pasangan_bebas(a: impl Display, b: impl Display) {
    println!("{} & {}", a, b);
}

fn pasangan_sama<T: Display>(a: T, b: T) {
    println!("{} & {}", a, b);
}

fn main() {
    cetak_a(10);
    cetak_b("halo");
    pasangan_bebas(1, "dua"); // boleh: tipe a dan b bebas
    pasangan_sama(1, 2); // a dan b wajib bertipe sama
}
```
Output:
```
[10]
[halo]
1 & dua
1 & 2
```
| Bentuk | Kapan dipakai |
|---|---|
| `impl Trait` | Lebih singkat, cocok untuk parameter sederhana |
| `<T: Trait>` | Saat beberapa parameter harus bertipe **sama**, atau `T` dipakai juga di tipe return |

### 1.4 Klausa where

Kalau syaratnya banyak, baris pertama function jadi panjang dan sulit dibaca:
```rust
fn laporan<T: PartialOrd + Copy + std::fmt::Display, U: std::fmt::Display>(daftar: &[T], judul: U) {
    // ...
}
```
Rust punya cara yang lebih rapi: **klausa `where`**. Syaratnya dipindah ke bawah, setelah tipe return:
```rust
use std::fmt::Display;

fn laporan<T, U>(daftar: &[T], judul: U)
where
    T: PartialOrd + Copy + Display,
    U: Display,
{
    let mut terbesar = daftar[0];
    for item in daftar {
        if *item > terbesar {
            terbesar = *item;
        }
    }
    println!("== {} ==", judul);
    println!("Jumlah data : {}", daftar.len());
    println!("Terbesar    : {}", terbesar);
}

fn main() {
    laporan(&[70, 95, 88], "Nilai Ujian");
    laporan(&[1.5, 0.75], 2026);
}
```
Output:
```
== Nilai Ujian ==
Jumlah data : 3
Terbesar    : 95
== 2026 ==
Jumlah data : 2
Terbesar    : 1.5
```
Artinya sama persis dengan menulis syarat di dalam `< >`. Hanya beda tempat. Aturan praktis: kalau syaratnya lebih dari satu baris pendek, pakai `where`.

> 💡 Perhatikan: `{` pembuka isi function ditulis di **baris baru** setelah `where`. Itu gaya standar yang dipakai `cargo fmt`.

### 1.5 Struct generic

Struct juga bisa generic. Misalnya titik koordinat: kadang koordinatnya bilangan bulat (posisi di papan catur), kadang desimal (posisi di peta).
```rust
#[derive(Debug)]
struct Titik<T> {
    x: T,
    y: T,
}

fn main() {
    let papan_catur = Titik { x: 3, y: 5 };
    let peta = Titik { x: -8.65, y: 115.21 };
    let huruf = Titik { x: 'a', y: 'b' };

    println!("{:?}", papan_catur);
    println!("{:?}", peta);
    println!("{:?}", huruf);
}
```
Output:
```
Titik { x: 3, y: 5 }
Titik { x: -8.65, y: 115.21 }
Titik { x: 'a', y: 'b' }
```
- `struct Titik<T>` artinya "struct `Titik` punya satu tipe kosong `T`".
- `x: T, y: T` artinya `x` dan `y` bertipe **sama**.
- Tipe lengkapnya ditulis `Titik<i32>`, `Titik<f64>`, `Titik<char>`. Ketiganya dianggap **tipe yang berbeda**.

> 💡 Saat menjalankan contoh di atas, mungkin muncul `warning: fields x and y are never read`. Itu karena field-nya hanya dicetak lewat `{:?}`, dan Rust tidak menghitung `Debug` sebagai "membaca" field. Warning ini aman diabaikan untuk contoh-contoh pendek hari ini. Di program sungguhan, field biasanya dipakai di method, jadi warning-nya hilang sendiri.

Karena `x` dan `y` sama-sama `T`, keduanya tidak boleh berbeda tipe:
```rust
#[derive(Debug)]
struct Titik<T> {
    x: T,
    y: T,
}

fn main() {
    let t = Titik { x: 5, y: 4.5 };
    println!("{:?}", t);
}
```
Error:
```
error[E0308]: mismatched types
 --> src/main.rs:8:30
  |
8 |     let t = Titik { x: 5, y: 4.5 };
  |                              ^^^ expected integer, found floating-point number
```
`x: 5` sudah membuat `T = integer`, jadi `y` juga harus integer. Perbaikannya: tulis `5.0`, atau pakai dua parameter tipe.

### Dua parameter tipe: `<T, U>`
```rust
#[derive(Debug)]
struct Pasangan<T, U> {
    kiri: T,
    kanan: U,
}

fn main() {
    let nilai = Pasangan { kiri: "Komang", kanan: 95 };
    let koordinat = Pasangan { kiri: 5, kanan: 4.5 };
    let sama = Pasangan { kiri: true, kanan: false };

    println!("{:?}", nilai);
    println!("{:?}", koordinat);
    println!("{:?}", sama);
}
```
Output:
```
Pasangan { kiri: "Komang", kanan: 95 }
Pasangan { kiri: 5, kanan: 4.5 }
Pasangan { kiri: true, kanan: false }
```
`T` dan `U` **boleh** berbeda, tapi **boleh juga** sama (seperti `sama` di atas).

### Contoh nyata: wadah respon API
Tujuan akhirmu adalah membuat REST API. Di dunia nyata, struct generic sering dipakai untuk "membungkus" data. Isi bungkusnya berbeda-beda, tapi bentuk bungkusnya sama:
```rust
#[derive(Debug)]
struct Respon<T> {
    kode: u16,
    pesan: String,
    data: T,
}

#[derive(Debug)]
struct Pengguna {
    nama: String,
    umur: u32,
}

fn main() {
    let r1 = Respon {
        kode: 200,
        pesan: String::from("OK"),
        data: Pengguna {
            nama: String::from("Budi"),
            umur: 25,
        },
    };
    let r2 = Respon {
        kode: 200,
        pesan: String::from("OK"),
        data: 42,
    };

    println!("{:?}", r1);
    println!("{:?}", r2);
}
```
Output:
```
Respon { kode: 200, pesan: "OK", data: Pengguna { nama: "Budi", umur: 25 } }
Respon { kode: 200, pesan: "OK", data: 42 }
```

### 1.6 Method pada struct generic

Untuk menambah method pada `Titik<T>`, tulis `impl<T>`:
```rust
#[derive(Debug)]
struct Titik<T> {
    x: T,
    y: T,
}

impl<T> Titik<T> {
    fn baru(x: T, y: T) -> Self {
        Titik { x, y }
    }

    fn x(&self) -> &T {
        &self.x
    }
}

fn main() {
    let a = Titik::baru(3, 4);
    let b = Titik::baru(1.5, 2.5);

    println!("{:?} x = {}", a, a.x());
    println!("{:?} x = {}", b, b.x());
}
```
Output:
```
Titik { x: 3, y: 4 } x = 3
Titik { x: 1.5, y: 2.5 } x = 1.5
```

### Kenapa `<T>` ditulis dua kali?
```
impl<T> Titik<T> {
    │         │
    │         └── "untuk tipe Titik<T>..."
    └── "aku mengumumkan ada tipe kosong bernama T"
```
`impl<T>` **mengumumkan** nama `T`. Tanpa pengumuman itu, Rust mengira `T` adalah nama struct sungguhan yang belum dibuat:
```rust
struct Titik<T> {
    x: T,
    y: T,
}

impl Titik<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

fn main() {
    let t = Titik { x: 1, y: 2 };
    println!("{} {}", t.x(), t.y);
}
```
Error:
```
error[E0425]: cannot find type `T` in this scope
 --> src/main.rs:6:12
  |
6 | impl Titik<T> {
  |            ^ not found in this scope
  |
help: you might be missing a type parameter
  |
6 | impl<T> Titik<T> {
  |     +++
```

### Method khusus untuk satu tipe saja
Kadang sebuah method hanya masuk akal untuk tipe tertentu. Misalnya jarak titik ke (0, 0) memakai akar kuadrat `.sqrt()`, yang hanya ada di bilangan desimal. Kamu bisa menulis `impl` khusus untuk `Titik<f64>`:
```rust
#[derive(Debug)]
struct Titik<T> {
    x: T,
    y: T,
}

// Untuk SEMUA jenis Titik
impl<T> Titik<T> {
    fn y(&self) -> &T {
        &self.y
    }
}

// HANYA untuk Titik<f64>
impl Titik<f64> {
    fn jarak_dari_nol(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

fn main() {
    let a = Titik { x: 3.0, y: 4.0 };
    let b = Titik { x: 3, y: 4 };

    println!("y milik a = {}", a.y());
    println!("y milik b = {}", b.y());
    println!("Jarak a ke (0, 0) = {}", a.jarak_dari_nol());
}
```
Output:
```
y milik a = 4
y milik b = 4
Jarak a ke (0, 0) = 5
```
Perhatikan: `impl Titik<f64>` **tidak** memakai `<T>` setelah `impl`, karena tipenya sudah konkret (`f64`).

Kalau di akhir `main` kamu menambahkan baris yang membuat `b` (yaitu `Titik<i32>`) memanggil `jarak_dari_nol`:
```rust
    println!("Jarak b ke (0, 0) = {}", b.jarak_dari_nol());
```
Error:
```
error[E0599]: no method named `jarak_dari_nol` found for struct `Titik<{integer}>` in the current scope
  --> src/main.rs:28:42
   |
 2 | struct Titik<T> {
   | --------------- method `jarak_dari_nol` not found for this struct
...
28 |     println!("Jarak b ke (0, 0) = {}", b.jarak_dari_nol());
   |                                          ^^^^^^^^^^^^^^ method not found in `Titik<{integer}>`
   |
   = note: the method was found for `Titik<f64>`
```
Pesan `the method was found for Titik<f64>` sangat jelas: method itu ada, tapi hanya untuk `Titik<f64>`.

### Method dengan syarat
Kamu juga bisa membuat method yang hanya ada kalau `T` memenuhi syarat tertentu:
```rust
use std::fmt::Display;

struct Titik<T> {
    x: T,
    y: T,
}

impl<T: Display> Titik<T> {
    fn cetak(&self) {
        println!("({}, {})", self.x, self.y);
    }
}

impl<T: PartialOrd + Copy> Titik<T> {
    fn koordinat_terbesar(&self) -> T {
        if self.x > self.y { self.x } else { self.y }
    }
}

fn main() {
    let t = Titik { x: 7, y: 12 };
    t.cetak();
    println!("Koordinat terbesar: {}", t.koordinat_terbesar());
}
```
Output:
```
(7, 12)
Koordinat terbesar: 12
```
Dibaca: "Untuk setiap `T` yang bisa dicetak, `Titik<T>` punya method `cetak`."

### 1.7 Enum generic

Enum juga bisa generic. Bahkan dua enum paling penting di Rust adalah enum generic. Kira-kira begini definisinya di library standar:
```rust
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
```
| Enum | Arti | Dibahas di |
|---|---|---|
| `Option<T>` | Nilai bertipe `T` yang **mungkin ada** (`Some`), **mungkin tidak** (`None`) | Bagian 3 hari ini |
| `Result<T, E>` | Hasil yang **berhasil** (`Ok` berisi `T`) atau **gagal** (`Err` berisi error `E`) | Day 13 |

Kamu juga bisa membuat enum generic sendiri. Misalnya kotak hadiah yang mungkin berisi, mungkin kosong:
```rust
#[derive(Debug)]
enum Kotak<T> {
    Isi(T),
    Kosong,
}

fn buka<T: std::fmt::Debug>(kotak: Kotak<T>) {
    match kotak {
        Kotak::Isi(barang) => println!("Dapat: {:?}", barang),
        Kotak::Kosong => println!("Yah, kosong..."),
    }
}

fn main() {
    let a = Kotak::Isi("boneka");
    let b = Kotak::Isi(50_000);
    let c: Kotak<i32> = Kotak::Kosong;

    buka(a);
    buka(b);
    buka(c);
}
```
Output:
```
Dapat: "boneka"
Dapat: 50000
Yah, kosong...
```
Kalau kamu perhatikan, `Kotak<T>` ini **sama persis** dengan `Option<T>`, hanya beda nama. Jadi kamu sudah paham cara kerja `Option` bahkan sebelum mempelajarinya. 😉

`Result` juga sudah pernah kamu temui. `parse()` dari Day 5 mengembalikan `Result`:
```rust
fn main() {
    let a: Result<i32, _> = "42".parse::<i32>();
    let b = "empat dua".parse::<i32>();

    println!("{:?}", a);
    println!("{:?}", b);
}
```
Output:
```
Ok(42)
Err(ParseIntError { kind: InvalidDigit })
```
Tanda `_` di `Result<i32, _>` artinya "tipe error-nya, tebak sendiri ya, Rust". Detail `Result` ada di Day 13.

### 1.8 Kapan Rust tidak bisa menebak tipe

Biasanya Rust bisa menebak `T` dari argumen. Tapi kadang tidak ada petunjuk sama sekali:
```rust
fn main() {
    let kosong = None;
    println!("{:?}", kosong);
}
```
Error:
```
error[E0282]: type annotations needed for `Option<_>`
 --> src/main.rs:2:9
  |
2 |     let kosong = None;
  |         ^^^^^^   ---- type must be known at this point
  |
help: consider giving `kosong` an explicit type, where the type for type parameter `T` is specified
  |
2 |     let kosong: Option<T> = None;
  |               +++++++++++
```
`None` artinya "tidak ada isinya". Tidak ada isinya, jadi Rust tidak tahu `T`-nya apa. Ada dua cara memberi tahu:
```rust
fn main() {
    // Cara 1: tulis tipe variabelnya
    let a: Option<i32> = None;

    // Cara 2: turbofish ::<>
    let b = None::<i32>;

    // Turbofish juga dipakai di parse
    let c = "7".parse::<u8>();

    println!("{:?} {:?} {:?}", a, b, c);
}
```
Output:
```
None None Ok(7)
```
Tanda `::<>` dijuluki **turbofish** karena bentuknya mirip ikan yang melesat: `::<>` 🐟. Artinya "isi parameter tipe function ini dengan tipe berikut".

### 1.9 Monomorphization: generic itu gratis

Mungkin kamu bertanya: "Kalau generic bisa untuk semua tipe, apakah programnya jadi lebih lambat?" Jawabannya: **tidak**.

Saat compile, Rust melakukan **monomorphization** (dibaca: mono-mor-fi-ZE-syen). Namanya seram, tapi idenya sederhana: compiler melihat tipe apa saja yang benar-benar kamu pakai, lalu **membuatkan salinan function khusus** untuk masing-masing tipe.

```
Kode yang kamu tulis:            Yang dibuat compiler diam-diam:

fn tukar<T>(a: T, b: T)          fn tukar_i32(a: i32, b: i32)
                        ──────▶  fn tukar_str(a: &str, b: &str)
tukar(1, 2);                     fn tukar_bool(a: bool, b: bool)
tukar("kiri", "kanan");
tukar(true, false);
```
Ingat function kembar `terbesar_i32` dan `terbesar_f64` di bagian 1.1? Compiler sebenarnya membuat function kembar itu **untukmu**, secara otomatis. Kamu cukup menulis dan merawat satu versi.

| | Keterangan |
|---|---|
| Kecepatan program | **Sama cepat** dengan function biasa, karena saat program jalan semua sudah berupa function konkret |
| Harga yang dibayar | Compile sedikit lebih lama, dan file program sedikit lebih besar |
| Istilah kerennya | *Zero-cost abstraction*: kemudahan menulis kode tanpa biaya saat program jalan |

> 💡 Analogi: formulir kosong tadi **difotokopi** dan diisi **sebelum** acara dimulai. Saat acara berjalan, semua formulir sudah terisi, jadi tidak ada yang perlu menunggu.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `if a > b` dengan `T` tanpa syarat | `E0369 binary operation > cannot be applied to type T` | Tambah syarat `T: PartialOrd` |
| `let x = daftar[0];` dengan `T` tanpa `Copy` | `E0508 cannot move out of type [T], a non-copy slice` | Tambah `Copy`, atau kembalikan reference `&T` |
| `println!("{}", item)` dengan `T` tanpa syarat | `E0277 T doesn't implement std::fmt::Display` | Tambah syarat `T: Display` |
| `tukar(1, "dua")` padahal `a: T, b: T` | `E0308 mismatched types` | Samakan tipenya, atau pakai `<T, U>` |
| `Titik { x: 5, y: 4.5 }` padahal `x: T, y: T` | `E0308 expected integer, found floating-point number` | Tulis `5.0`, atau pakai dua parameter tipe |
| `impl Titik<T> {` | `E0425 cannot find type T in this scope` | Tulis `impl<T> Titik<T> {` |
| Memanggil method `impl Titik<f64>` dari `Titik<i32>` | `E0599 no method named ... found` | Pakai tipe yang cocok, atau buat method di `impl<T>` |
| `let kosong = None;` | `E0282 type annotations needed for Option<_>` | Tulis `let kosong: Option<i32> = None;` |

### ✍️ Latihan mini
1. Buat function generic `terkecil<T: PartialOrd + Copy>(daftar: &[T]) -> T`. Tes dengan `[5, 2, 9]`, `[3.3, 1.1]`, dan `['z', 'a', 'm']`.
2. Buat function generic `sama<T: PartialEq>(a: T, b: T) -> bool` yang mengembalikan `a == b`. Coba panggil dengan dua `&str` dan dua angka.
3. Buat struct generic `Kotak<T> { isi: T }` dengan method `fn lihat(&self) -> &T`. Buat `Kotak<i32>` dan `Kotak<String>`, lalu cetak isinya.
4. Tambahkan `impl Kotak<String>` dengan method `fn panjang(&self) -> usize` yang mengembalikan panjang teks. Coba panggil `panjang()` dari `Kotak<i32>` dan baca error-nya.
5. Tulis ulang latihan 1 dengan klausa `where`.
6. Sengaja hapus `+ Copy` dari latihan 1, jalankan, lalu baca error-nya sampai paham.

---

## 2. Overloadable Operators

### 🤔 Apa itu?
**Operator** adalah simbol seperti `+`, `-`, `*`, `==`, `<`. Kamu sudah memakainya sejak Day 2 untuk angka. **Overload** operator artinya mengajari operator itu cara bekerja untuk **tipe buatanmu sendiri**.

Bayangkan tombol `+` di kalkulator. Untuk angka, artinya jelas: `2 + 3 = 5`. Tapi bagaimana dengan dua titik koordinat? Atau dua jumlah uang? Rust tidak tahu, sampai kamu **mengajarinya**.

```
Tanpa overload:  let total = harga_kopi.tambah(harga_roti);
Dengan overload: let total = harga_kopi + harga_roti;
```
Versi kedua lebih enak dibaca, persis seperti menulis rumus matematika.

### 2.1 Operator sebenarnya adalah trait

Ini rahasianya: di Rust, setiap operator adalah **trait** (Day 9). Saat kamu menulis `a + b`, Rust sebenarnya memanggil method `add` milik trait `Add`:
```
a + b    ───▶   a.add(b)     (trait Add)
a - b    ───▶   a.sub(b)     (trait Sub)
a * b    ───▶   a.mul(b)     (trait Mul)
```
Trait-trait ini ada di module `std::ops` (*ops* = *operations*, operasi). Buktinya, kamu bisa memanggil `add` secara langsung:
```rust
use std::ops::Add;

fn main() {
    let a: i32 = 2;
    let b: i32 = 3;

    println!("{}", a + b);
    println!("{}", a.add(b));
}
```
Output:
```
5
5
```
Dua baris itu **sama persis** artinya. `i32` bisa dijumlahkan karena library standar sudah menulis `impl Add for i32`. Jadi supaya struct buatanmu bisa memakai `+`, kamu cukup menulis `impl Add for StructKamu`.

> 💡 Dalam kode sehari-hari, tetap tulis `a + b`. Contoh `a.add(b)` di atas hanya untuk membuktikan bahwa `+` adalah trait.

### 2.2 Menjumlahkan struct sendiri dengan Add

Coba jumlahkan dua `Titik` tanpa mengajari Rust caranya:
```rust
#[derive(Debug)]
struct Titik {
    x: i32,
    y: i32,
}

fn main() {
    let a = Titik { x: 1, y: 2 };
    let b = Titik { x: 3, y: 4 };
    let c = a + b;
    println!("{:?}", c);
}
```
Error:
```
error[E0369]: cannot add `Titik` to `Titik`
  --> src/main.rs:10:15
   |
10 |     let c = a + b;
   |             - ^ - Titik
   |             |
   |             Titik
   |
note: an implementation of `Add` might be missing for `Titik`
  --> src/main.rs:2:1
   |
 2 | struct Titik {
   | ^^^^^^^^^^^^ must implement `Add`
```
Pesannya jelas: `Titik` belum mengimplementasikan `Add`. Mari kita tulis:
```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Titik {
    x: i32,
    y: i32,
}

impl Add for Titik {
    type Output = Titik;

    fn add(self, lain: Titik) -> Titik {
        Titik {
            x: self.x + lain.x,
            y: self.y + lain.y,
        }
    }
}

fn main() {
    let a = Titik { x: 1, y: 2 };
    let b = Titik { x: 3, y: 4 };
    let c = a + b;

    println!("a     = {:?}", a);
    println!("b     = {:?}", b);
    println!("a + b = {:?}", c);
    println!("a + b + c = {:?}", a + b + c);
}
```
Output:
```
a     = Titik { x: 1, y: 2 }
b     = Titik { x: 3, y: 4 }
a + b = Titik { x: 4, y: 6 }
a + b + c = Titik { x: 8, y: 12 }
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `use std::ops::Add;` | Membawa trait `Add` ke file ini |
| `impl Add for Titik` | "Aku mengajari `Titik` cara memakai `+`" |
| `type Output = Titik;` | "Hasil dari `Titik + Titik` adalah `Titik`" |
| `fn add(self, lain: Titik) -> Titik` | Method yang dipanggil saat `+` dipakai. `self` = nilai di kiri `+`, `lain` = nilai di kanan `+` |
| Isi function | Jumlahkan `x` dengan `x`, `y` dengan `y` |

### Apa itu `type Output`?
`type Output` disebut **associated type** (tipe terkait): sebuah "kolom isian tipe" di dalam trait. Trait `Add` bertanya: "Kalau dua nilai ini dijumlahkan, **hasilnya bertipe apa**?"

Biasanya jawabannya sama dengan tipe aslinya (`Titik + Titik = Titik`), tapi tidak harus. Misalnya kamu bisa membuat `Jam + Menit = Jam`. Karena itu Rust memintamu menulisnya dengan jelas.

> 💡 Kamu juga boleh menulis `Self` sebagai pengganti `Titik` di dalam `impl`: `type Output = Self;` dan `fn add(self, lain: Self) -> Self`. Artinya sama.

### Kenapa ada `Clone, Copy` di derive?
Lihat lagi: `fn add(self, ...)` menerima `self`, **bukan** `&self`. Artinya `+` **mengambil kepemilikan** (Day 6) dari nilai di kiri dan kanan. Tanpa `Copy`, `a` dan `b` akan **pindah** dan tidak bisa dipakai lagi:
```rust
use std::ops::Add;

#[derive(Debug)]
struct Titik {
    x: i32,
    y: i32,
}

impl Add for Titik {
    type Output = Titik;

    fn add(self, lain: Titik) -> Titik {
        Titik {
            x: self.x + lain.x,
            y: self.y + lain.y,
        }
    }
}

fn main() {
    let a = Titik { x: 1, y: 2 };
    let b = Titik { x: 3, y: 4 };
    let c = a + b;
    println!("{:?}", c);
    println!("{:?}", a);
}
```
Error:
```
error[E0382]: borrow of moved value: `a`
  --> src/main.rs:25:22
   |
21 |     let a = Titik { x: 1, y: 2 };
   |         - move occurs because `a` has type `Titik`, which does not implement the `Copy` trait
22 |     let b = Titik { x: 3, y: 4 };
23 |     let c = a + b;
   |             ----- `a` moved due to usage in operator
24 |     println!("{:?}", c);
25 |     println!("{:?}", a);
   |                      ^ value borrowed here after move
```
`Titik` hanya berisi dua `i32` (tipe `Copy`), jadi aman memberinya `#[derive(Clone, Copy)]`. Dengan begitu `a + b` **menyalin** `a` dan `b`, bukan memindahkannya. Sama seperti angka biasa.

> 💡 Aturan praktis: untuk struct kecil berisi angka saja (titik, uang, warna RGB), tambahkan `#[derive(Clone, Copy)]` supaya terasa seperti angka biasa. Struct yang berisi `String` tidak bisa `Copy`.

### 2.3 Sub dan Neg

Pola yang sama berlaku untuk operator lain. Ganti nama trait dan nama method-nya saja:
```rust
use std::ops::{Neg, Sub};

#[derive(Debug, Clone, Copy)]
struct Titik {
    x: i32,
    y: i32,
}

// a - b
impl Sub for Titik {
    type Output = Titik;

    fn sub(self, lain: Titik) -> Titik {
        Titik {
            x: self.x - lain.x,
            y: self.y - lain.y,
        }
    }
}

// -a
impl Neg for Titik {
    type Output = Titik;

    fn neg(self) -> Titik {
        Titik {
            x: -self.x,
            y: -self.y,
        }
    }
}

fn main() {
    let rumah = Titik { x: 5, y: 7 };
    let sekolah = Titik { x: 2, y: 3 };

    println!("rumah - sekolah = {:?}", rumah - sekolah);
    println!("-rumah          = {:?}", -rumah);
}
```
Output:
```
rumah - sekolah = Titik { x: 3, y: 4 }
-rumah          = Titik { x: -5, y: -7 }
```
- `use std::ops::{Neg, Sub};` membawa dua trait sekaligus dengan kurung kurawal (Day 9).
- **`Sub`** (*subtract*, kurang) dipakai untuk `a - b`. Butuh dua nilai, jadi `fn sub(self, lain: Titik)`.
- **`Neg`** (*negate*, membalik tanda) dipakai untuk `-a`. Hanya butuh satu nilai, jadi `fn neg(self)` tanpa parameter lain.

### 2.4 Mul dengan tipe yang berbeda

Sekarang kita buat struct `Uang`. Mengalikan uang dengan uang tidak masuk akal (Rp 5.000 × Rp 3.000 = ?), tapi mengalikan uang dengan **jumlah barang** sangat masuk akal: 3 gelas kopi × Rp 15.000.

Trait operator punya parameter tipe untuk nilai di sebelah **kanan**. Jadi `Mul<u32>` artinya "dikali dengan `u32`":
```rust
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy)]
struct Uang {
    rupiah: u64,
}

// Uang + Uang
impl Add for Uang {
    type Output = Uang;

    fn add(self, lain: Uang) -> Uang {
        Uang {
            rupiah: self.rupiah + lain.rupiah,
        }
    }
}

// Uang * u32
impl Mul<u32> for Uang {
    type Output = Uang;

    fn mul(self, jumlah: u32) -> Uang {
        Uang {
            rupiah: self.rupiah * jumlah as u64,
        }
    }
}

fn main() {
    let kopi = Uang { rupiah: 15_000 };
    let roti = Uang { rupiah: 8_500 };

    let total = kopi * 3 + roti * 2;
    println!("Total belanja: {:?}", total);
}
```
Output:
```
Total belanja: Uang { rupiah: 62000 }
```
- `impl Mul<u32> for Uang` dibaca: "`Uang` bisa dikali dengan `u32`".
- `jumlah as u64` mengubah `u32` menjadi `u64` (Day 2), karena `rupiah` bertipe `u64`.
- Urutan operasi tetap seperti matematika: `*` dikerjakan lebih dulu daripada `+`.

> 💡 Kenapa `Add` ditulis tanpa `< >`? Karena `Add` punya nilai bawaan: `Add` sama dengan `Add<Self>`, yaitu "dijumlahkan dengan tipe yang sama". Kamu bisa melihatnya di pesan error tadi: `pub const trait Add<Rhs = Self>`. **Rhs** = *right-hand side*, sisi kanan.

### Urutan kiri dan kanan itu penting
`kopi * 3` berhasil, tapi bagaimana dengan `3 * kopi`?
```rust
use std::ops::Mul;

#[derive(Debug, Clone, Copy)]
struct Uang {
    rupiah: u64,
}

impl Mul<u32> for Uang {
    type Output = Uang;

    fn mul(self, jumlah: u32) -> Uang {
        Uang {
            rupiah: self.rupiah * jumlah as u64,
        }
    }
}

fn main() {
    let kopi = Uang { rupiah: 15_000 };
    println!("{:?}", kopi * 3);
    println!("{:?}", 3 * kopi);
}
```
Error:
```
error[E0277]: cannot multiply `{integer}` by `Uang`
  --> src/main.rs:21:24
   |
21 |     println!("{:?}", 3 * kopi);
   |                        ^ no implementation for `{integer} * Uang`
   |
   = help: the trait `Mul<Uang>` is not implemented for `{integer}`
```
`impl Mul<u32> for Uang` hanya mengajari `Uang * u32` (uang di **kiri**). Untuk `u32 * Uang` (angka di kiri), kamu harus menulis `impl` terpisah:
```rust
use std::ops::Mul;

#[derive(Debug, Clone, Copy)]
struct Uang {
    rupiah: u64,
}

impl Mul<u32> for Uang {
    type Output = Uang;

    fn mul(self, jumlah: u32) -> Uang {
        Uang {
            rupiah: self.rupiah * jumlah as u64,
        }
    }
}

// u32 * Uang
impl Mul<Uang> for u32 {
    type Output = Uang;

    fn mul(self, uang: Uang) -> Uang {
        uang * self // pakai impl di atas, tidak perlu menulis ulang
    }
}

fn main() {
    let kopi = Uang { rupiah: 15_000 };
    println!("{:?}", kopi * 3);
    println!("{:?}", 3 * kopi);
}
```
Output:
```
Uang { rupiah: 45000 }
Uang { rupiah: 45000 }
```

### 2.5 AddAssign untuk operator gabungan

Di Day 2 kamu belajar `total += 5` sebagai singkatan `total = total + 5`. Untuk struct sendiri, `+=` adalah trait **terpisah** bernama `AddAssign`. Punya `Add` saja tidak cukup:
```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Uang {
    rupiah: u64,
}

impl Add for Uang {
    type Output = Uang;

    fn add(self, lain: Uang) -> Uang {
        Uang {
            rupiah: self.rupiah + lain.rupiah,
        }
    }
}

fn main() {
    let mut total = Uang { rupiah: 0 };
    total += Uang { rupiah: 15_000 };
    println!("{:?}", total);
}
```
Error:
```
error[E0368]: binary assignment operation `+=` cannot be applied to type `Uang`
   --> src/main.rs:20:5
    |
 20 |     total += Uang { rupiah: 15_000 };
    |     -----^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |     |
    |     cannot use `+=` on type `Uang`
    |
note: an implementation of `AddAssign` might be missing for `Uang`
```
Tambahkan `impl AddAssign`:
```rust
use std::ops::AddAssign;

#[derive(Debug, Clone, Copy)]
struct Uang {
    rupiah: u64,
}

impl AddAssign for Uang {
    fn add_assign(&mut self, lain: Uang) {
        self.rupiah += lain.rupiah;
    }
}

fn main() {
    let belanjaan = [
        Uang { rupiah: 15_000 },
        Uang { rupiah: 8_500 },
        Uang { rupiah: 3_000 },
    ];

    let mut total = Uang { rupiah: 0 };
    for harga in belanjaan {
        total += harga;
    }
    println!("Total: {:?}", total);
}
```
Output:
```
Total: Uang { rupiah: 26500 }
```
Perbedaan `AddAssign` dengan `Add`:

| | `Add` (`a + b`) | `AddAssign` (`a += b`) |
|---|---|---|
| Parameter pertama | `self` (mengambil nilai) | `&mut self` (meminjam dan **mengubah**) |
| Ada `type Output`? | Ada | **Tidak ada**, karena tidak menghasilkan nilai baru |
| Mengembalikan | Nilai baru | Tidak mengembalikan apa-apa, `a` diubah langsung |

Pasangan serupa: `SubAssign` (`-=`), `MulAssign` (`*=`), `DivAssign` (`/=`).

### 2.6 Index: operator kurung siku

Kurung siku `[ ]` untuk mengambil isi array (`nilai[0]`) juga sebuah trait, namanya **`Index`**. Kamu bisa membuat struct sendiri yang isinya diambil dengan `[ ]`:
```rust
use std::ops::Index;

struct Rapor {
    matematika: u32,
    ipa: u32,
    bahasa: u32,
}

impl Index<&str> for Rapor {
    type Output = u32;

    fn index(&self, mapel: &str) -> &u32 {
        match mapel {
            "matematika" => &self.matematika,
            "ipa" => &self.ipa,
            "bahasa" => &self.bahasa,
            _ => panic!("Mata pelajaran '{}' tidak ada", mapel),
        }
    }
}

fn main() {
    let rapor_komang = Rapor {
        matematika: 90,
        ipa: 85,
        bahasa: 88,
    };

    println!("Matematika: {}", rapor_komang["matematika"]);
    println!("IPA       : {}", rapor_komang["ipa"]);
}
```
Output:
```
Matematika: 90
IPA       : 85
```
- `Index<&str>` artinya "isi di dalam `[ ]` berupa `&str`".
- `type Output = u32` artinya "yang diambil bertipe `u32`".
- `index` **wajib** mengembalikan **reference** (`&u32`), bukan `u32`. Kurung siku hanya "menunjuk" ke isi yang sudah ada.
- Sama seperti array, kalau isinya tidak ada, `[ ]` biasanya **panic**. `panic!` menghentikan program dengan pesan error.

> 💡 `Index` jarang kamu tulis sendiri. Cukup tahu bahwa `[ ]` pun hanyalah trait. Di bagian 3 kamu akan belajar `.get()`, cara mengambil isi yang tidak panic.

### 2.7 Operator untuk struct generic

Sekarang gabungkan bagian 1 dan 2: `Titik<T>` generic yang bisa dijumlahkan. Syaratnya: `T` sendiri harus bisa dijumlahkan.
```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Titik<T> {
    x: T,
    y: T,
}

impl<T: Add<Output = T>> Add for Titik<T> {
    type Output = Titik<T>;

    fn add(self, lain: Titik<T>) -> Titik<T> {
        Titik {
            x: self.x + lain.x,
            y: self.y + lain.y,
        }
    }
}

fn main() {
    let a = Titik { x: 1, y: 2 };
    let b = Titik { x: 10, y: 20 };
    let c = Titik { x: 0.5, y: 1.5 };
    let d = Titik { x: 2.0, y: 2.0 };

    println!("{:?}", a + b);
    println!("{:?}", c + d);
}
```
Output:
```
Titik { x: 11, y: 22 }
Titik { x: 2.5, y: 3.5 }
```

### Membaca `T: Add<Output = T>`
```
impl<T: Add<Output = T>> Add for Titik<T>
     │  │   │
     │  │   └── ...dan hasil penjumlahannya juga bertipe T
     │  └── T bisa dijumlahkan dengan T...
     └── untuk setiap tipe T yang...
```
Kenapa perlu `Output = T`? Karena hasil `self.x + lain.x` akan dimasukkan ke field `x` milik `Titik<T>`, yang bertipe `T`. Jadi hasil penjumlahannya harus `T` juga. Untuk `i32` dan `f64` ini selalu benar (`i32 + i32 = i32`).

Bentuk ini akan kamu pakai di Challenge.

### 2.8 Daftar operator dan trait-nya

| Operator | Trait | Method | Module |
|---|---|---|---|
| `a + b` | `Add` | `add` | `std::ops` |
| `a - b` | `Sub` | `sub` | `std::ops` |
| `a * b` | `Mul` | `mul` | `std::ops` |
| `a / b` | `Div` | `div` | `std::ops` |
| `a % b` | `Rem` | `rem` | `std::ops` |
| `-a` | `Neg` | `neg` | `std::ops` |
| `!a` | `Not` | `not` | `std::ops` |
| `a += b` | `AddAssign` | `add_assign` | `std::ops` |
| `a -= b` | `SubAssign` | `sub_assign` | `std::ops` |
| `a *= b` | `MulAssign` | `mul_assign` | `std::ops` |
| `a[i]` | `Index` | `index` | `std::ops` |
| `a[i] = x` | `IndexMut` | `index_mut` | `std::ops` |
| `a == b`, `a != b` | `PartialEq` | `eq`, `ne` | `std::cmp` (bagian 4) |
| `a < b`, `a > b`, `a <= b`, `a >= b` | `PartialOrd` | `partial_cmp` | `std::cmp` (bagian 4) |

Operator yang **tidak bisa** di-overload: `&&`, `||`, `=` (assignment biasa), dan `.` (titik untuk method).

> 💡 `PartialEq` dan `PartialOrd` sudah otomatis tersedia tanpa `use`, karena termasuk **prelude** (daftar hal yang otomatis dibawa ke setiap file Rust).

### 2.9 Kapan sebaiknya overload operator?

Overload operator itu enak, tapi bisa membuat kode **membingungkan** kalau dipakai sembarangan.

| ✅ Lakukan | ❌ Hindari |
|---|---|
| Artinya sudah jelas di dunia nyata: `Uang + Uang`, `Titik + Titik`, `Durasi + Durasi` | Artinya aneh: `Uang * Uang`, `Mahasiswa + Mahasiswa` |
| Hasilnya bisa ditebak tanpa membaca kode `impl` | `+` yang ternyata menghapus data, mencetak ke layar, atau menyimpan ke file |
| Berperilaku seperti angka: `a + b` sama dengan `b + a` | `-` yang ternyata menjumlahkan |
| Struct kecil dan `Copy` | Struct besar yang mahal disalin |

Aturan praktis: **kalau kamu ragu, pakai method biasa** dengan nama yang jelas, misalnya `uang.potong_diskon(10)`. Method dengan nama jelas tidak pernah membingungkan.

> 💡 Hati-hati overflow (Day 2). `Uang + Uang` dengan `u64` bisa overflow kalau angkanya sangat besar. Untuk uang sehari-hari, `u64` sudah lebih dari cukup: batasnya 18.446.744.073.709.551.615, sekitar 18 juta triliun rupiah.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `a + b` untuk struct tanpa `impl Add` | `E0369 cannot add Titik to Titik` | Tulis `impl Add for Titik` |
| Lupa `use std::ops::Add;` | `E0405 cannot find trait Add in this scope` | Tambahkan `use std::ops::Add;` |
| Lupa `type Output = ...;` | `E0046 not all trait items implemented, missing: Output` | Tambahkan `type Output = Titik;` |
| Memakai `a` lagi setelah `a + b` (struct tanpa `Copy`) | `E0382 borrow of moved value: a` | Tambah `#[derive(Clone, Copy)]` kalau isinya angka saja |
| `3 * kopi` padahal hanya ada `impl Mul<u32> for Uang` | `E0277 cannot multiply {integer} by Uang` | Tulis `kopi * 3`, atau tambah `impl Mul<Uang> for u32` |
| `total += x` padahal hanya ada `impl Add` | `E0368 binary assignment operation += cannot be applied` | Tambah `impl AddAssign` |
| `fn index(&self, i: usize) -> u32` | `E0053 method index has an incompatible type for trait` | Kembalikan reference: `-> &u32` |

### ✍️ Latihan mini
1. Buat struct `Durasi { menit: u32 }` dengan `#[derive(Debug, Clone, Copy)]`. Implementasikan `Add` sehingga `Durasi { menit: 30 } + Durasi { menit: 45 }` menghasilkan `Durasi { menit: 75 }`.
2. Tambahkan `Sub` untuk `Durasi`. Apa yang terjadi kalau hasilnya negatif (misalnya 10 - 30)? Coba jalankan. (Petunjuk: `u32` tidak bisa negatif.)
3. Tambahkan `Mul<u32> for Durasi`, lalu hitung durasi 4 kali latihan yang masing-masing 25 menit.
4. Tambahkan `AddAssign` untuk `Durasi`, lalu jumlahkan array `[Durasi { menit: 10 }, Durasi { menit: 20 }, Durasi { menit: 15 }]` dengan `for` dan `+=`.
5. Sengaja hapus `Clone, Copy` dari derive, lalu pakai sebuah durasi setelah menjumlahkannya. Baca error-nya.

---

## 3. Optional Values

### 🤔 Apa itu?
**Optional value** (nilai opsional) adalah nilai yang **mungkin ada, mungkin tidak**. Di dunia nyata ini sangat sering terjadi:
- Mencari nama "Wayan" di daftar absen: **mungkin ketemu**, mungkin tidak.
- Nomor telepon di formulir: **boleh diisi**, boleh dikosongkan.
- Membagi angka: hasilnya **ada**, kecuali kalau dibagi nol.
- Mengambil elemen pertama sebuah daftar: **ada**, kecuali daftarnya kosong.

Di Rust, nilai seperti ini ditulis dengan tipe **`Option<T>`**.

### 3.1 Kisah null, kesalahan satu miliar dolar

Banyak bahasa pemrograman lain (Java, JavaScript, C, PHP, dan lain-lain) memakai nilai khusus bernama **`null`** untuk "tidak ada". Masalahnya, **variabel apa pun** bisa diam-diam berisi `null`, dan bahasa itu tidak memaksamu mengeceknya.

Analoginya: kamu menerima **paket** yang di labelnya tertulis "Isi: HP". Kamu langsung membuka dan menyalakan HP-nya... ternyata kotaknya **kosong**. Tidak ada yang memperingatkanmu bahwa kotaknya *bisa* kosong.

Di program, itu berarti **crash** saat program sedang dipakai orang. Error seperti `NullPointerException` (Java) atau `Cannot read properties of null` (JavaScript) adalah salah satu bug paling sering di dunia.

Penemu `null`, **Tony Hoare**, menambahkannya ke sebuah bahasa pemrograman tahun 1965. Puluhan tahun kemudian (2009), ia meminta maaf dan menyebutnya **"my billion-dollar mistake"** (kesalahan satu miliar dolar saya), karena kerugian akibat bug `null` di seluruh dunia diperkirakan sebesar itu.

### Cara Rust: tidak ada null
Rust **tidak punya** `null`. Sebagai gantinya:
- Tipe biasa seperti `i32` atau `String` **selalu** berisi nilai. Dijamin.
- Kalau sebuah nilai **mungkin tidak ada**, tipenya harus ditulis `Option<i32>` atau `Option<String>`.
- Compiler **memaksa** kamu menangani kemungkinan "tidak ada" sebelum memakai isinya.

Kembali ke analogi paket: Rust menempelkan label **"Isi: mungkin HP, mungkin kosong. Cek dulu!"** Kamu tidak bisa membuka paket tanpa mengecek.

### 3.2 Option: Some atau None

`Option<T>` adalah enum generic yang kamu lihat di bagian 1.7:
```rust
enum Option<T> {
    None,    // tidak ada isinya
    Some(T), // ada isinya, bertipe T
}
```
`Option`, `Some`, dan `None` termasuk **prelude**, jadi bisa langsung dipakai tanpa `use` dan tanpa menulis `Option::Some`.
```rust
fn main() {
    let ada: Option<i32> = Some(5);
    let kosong: Option<i32> = None;
    let nama: Option<&str> = Some("Komang");
    let telepon: Option<String> = None;

    println!("{:?}", ada);
    println!("{:?}", kosong);
    println!("{:?}", nama);
    println!("{:?}", telepon);
}
```
Output:
```
Some(5)
None
Some("Komang")
None
```
- `Some(5)` artinya "ada, isinya `5`".
- `None` artinya "tidak ada".
- `Option<i32>` dibaca "mungkin ada `i32`".

> 💡 `Option` hanya bisa dicetak dengan `{:?}`, bukan `{}`. Kalau memakai `{}`, kamu akan mendapat error `Option<i32> doesn't implement std::fmt::Display`. Masuk akal: bagaimana menampilkan "tidak ada" sebagai teks biasa? Kamu yang harus memutuskan.

### 3.3 Option bukan isinya

Hal terpenting tentang `Option`: **`Option<i32>` bukan `i32`**. Paket berisi HP bukanlah HP. Kamu tidak bisa langsung memakainya:
```rust
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

fn main() {
    let hasil = bagi(10, 2);
    let total = hasil + 1;
    println!("{}", total);
}
```
Error:
```
error[E0369]: cannot add `{integer}` to `Option<i32>`
   --> src/main.rs:7:23
    |
  7 |     let total = hasil + 1;
    |                 ----- ^ - {integer}
    |                 |
    |                 Option<i32>
```
Inilah kekuatan `Option`: compiler **menolak** kode yang lupa mengecek kemungkinan "tidak ada". Bug `null` ditangkap **sebelum** program jalan. Bagian-bagian berikutnya membahas cara "membuka paket" dengan benar.

### 3.4 Function yang mengembalikan Option

### Membuat function sendiri
Pola paling umum: function yang **mungkin gagal** mengembalikan `Option`.
```rust
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

fn cari_index(daftar: &[&str], dicari: &str) -> Option<usize> {
    for (i, nama) in daftar.iter().enumerate() {
        if *nama == dicari {
            return Some(i);
        }
    }
    None
}

fn main() {
    println!("{:?}", bagi(10, 2));
    println!("{:?}", bagi(10, 0));

    let absen = ["Komang", "Budi", "Wayan"];
    println!("{:?}", cari_index(&absen, "Budi"));
    println!("{:?}", cari_index(&absen, "Made"));
}
```
Output:
```
Some(5)
None
Some(1)
None
```
- `bagi` mengembalikan `None` kalau pembaginya nol. Program tidak panic, pemanggil yang memutuskan harus berbuat apa.
- `cari_index` mengembalikan posisi nama (mulai dari 0), atau `None` kalau tidak ketemu.

> 💡 `daftar.iter().enumerate()` memberi pasangan **(nomor urut, isi)** untuk setiap elemen: `(0, "Komang")`, `(1, "Budi")`, dan seterusnya. Detailnya di Day 12 (Iterator). Untuk sekarang, pakai saja seperti resep.

### Method bawaan yang mengembalikan Option
Library standar Rust penuh dengan method yang mengembalikan `Option`. Kamu tidak perlu menghafal, cukup kenali polanya:
```rust
fn main() {
    let nilai = [80, 95, 70];
    let kosong: [i32; 0] = [];

    // Slice dan array
    println!("first     : {:?}", nilai.first());
    println!("last      : {:?}", nilai.last());
    println!("get(1)    : {:?}", nilai.get(1));
    println!("get(10)   : {:?}", nilai.get(10));
    println!("kosong    : {:?}", kosong.first());

    // Teks
    println!("find      : {:?}", "halo dunia".find("dunia"));
    println!("find gagal: {:?}", "halo dunia".find("rust"));

    // Mengubah teks menjadi angka
    println!("parse ok  : {:?}", "42".parse::<i32>().ok());
    println!("parse gagal: {:?}", "abc".parse::<i32>().ok());

    // Hitungan yang aman dari overflow
    let a: u8 = 250;
    println!("checked_add: {:?}", a.checked_add(5));
    println!("checked_add: {:?}", a.checked_add(10));
    let saldo: u32 = 5_000;
    println!("checked_sub: {:?}", saldo.checked_sub(8_000));
}
```
Output:
```
first     : Some(80)
last      : Some(70)
get(1)    : Some(95)
get(10)   : None
kosong    : None
find      : Some(5)
find gagal: None
parse ok  : Some(42)
parse gagal: None
checked_add: Some(255)
checked_add: None
checked_sub: None
```

| Method | Mengembalikan `None` kalau... |
|---|---|
| `.first()`, `.last()` | Slice/array kosong |
| `.get(i)` | Index `i` di luar batas. Bandingkan dengan `nilai[10]` yang **panic** |
| `.find("teks")` | Teks yang dicari tidak ada. Kalau ada, hasilnya posisi byte awalnya |
| `.parse().ok()` | Teks tidak bisa diubah menjadi angka. `.ok()` mengubah `Result` menjadi `Option` |
| `.checked_add(x)` | Hasilnya overflow (melewati batas tipe, Day 2) |
| `.checked_sub(x)` | Hasilnya kurang dari batas bawah, misalnya `u32` jadi negatif |

> 💡 Perhatikan `nilai.first()` bertipe `Option<&i32>`, bukan `Option<i32>`. Isinya **reference** ke elemen di dalam array, karena `first()` hanya meminjam, tidak menyalin.

### 3.5 Membuka Option dengan match

Cara paling dasar dan paling lengkap untuk membuka `Option` adalah `match` (Day 8):
```rust
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

fn main() {
    let pasangan = [(10, 2), (7, 0), (9, 3)];

    for (a, b) in pasangan {
        match bagi(a, b) {
            Some(hasil) => println!("{} / {} = {}", a, b, hasil),
            None => println!("{} / {} = tidak bisa dibagi nol", a, b),
        }
    }
}
```
Output:
```
10 / 2 = 5
7 / 0 = tidak bisa dibagi nol
9 / 3 = 3
```
- `Some(hasil) =>` artinya "kalau ada isinya, beri nama `hasil` pada isinya". Di dalam cabang ini, `hasil` adalah `i32` biasa, bukan `Option` lagi.
- `None =>` artinya "kalau tidak ada".

### `match` wajib lengkap
Kalau kamu lupa menangani `None`, compiler menolak:
```rust
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

fn main() {
    match bagi(10, 2) {
        Some(hasil) => println!("Hasil: {hasil}"),
    }
}
```
Error:
```
error[E0004]: non-exhaustive patterns: `None` not covered
   --> src/main.rs:6:11
    |
  6 |     match bagi(10, 2) {
    |           ^^^^^^^^^^^ pattern `None` not covered
```
Inilah yang membuat Rust aman dari bug `null`: kamu **tidak bisa lupa**.

### `match` menghasilkan nilai
Seperti `if` (Day 5), `match` adalah expression, jadi hasilnya bisa disimpan:
```rust
fn cari_index(daftar: &[&str], dicari: &str) -> Option<usize> {
    for (i, nama) in daftar.iter().enumerate() {
        if *nama == dicari {
            return Some(i);
        }
    }
    None
}

fn main() {
    let absen = ["Komang", "Budi", "Wayan"];

    for dicari in ["Wayan", "Made"] {
        let pesan = match cari_index(&absen, dicari) {
            Some(i) => format!("{} ada di nomor absen {}", dicari, i + 1),
            None => format!("{} tidak terdaftar", dicari),
        };
        println!("{}", pesan);
    }
}
```
Output:
```
Wayan ada di nomor absen 3
Made tidak terdaftar
```

### 3.6 if let dan let else

### `if let`: kalau hanya peduli satu kasus
Kadang kamu hanya peduli kalau isinya **ada**. Menulis `None => {}` terasa membuang tempat. Pakai `if let` (Day 8):
```rust
fn main() {
    let nilai = [80, 95, 70];

    if let Some(pertama) = nilai.first() {
        println!("Nilai pertama: {}", pertama);
    }

    if let Some(x) = nilai.get(10) {
        println!("Ini tidak akan dicetak: {}", x);
    } else {
        println!("Index 10 tidak ada");
    }
}
```
Output:
```
Nilai pertama: 80
Index 10 tidak ada
```
Dibaca: "**kalau** `nilai.first()` cocok dengan pola `Some(pertama)`, jalankan blok ini."

### `let else`: keluar lebih awal kalau kosong
Sering kali kamu butuh isinya untuk **sisa function**, dan kalau tidak ada, function langsung selesai. Untuk itu ada **`let else`**:
```rust
fn sapa_pertama(daftar: &[&str]) -> String {
    let Some(pertama) = daftar.first() else {
        return String::from("Daftar kosong, tidak ada yang disapa");
    };

    format!("Halo, {}! Kamu yang pertama datang.", pertama)
}

fn main() {
    println!("{}", sapa_pertama(&["Komang", "Budi"]));
    println!("{}", sapa_pertama(&[]));
}
```
Output:
```
Halo, Komang! Kamu yang pertama datang.
Daftar kosong, tidak ada yang disapa
```
Cara bacanya:
```
let Some(pertama) = daftar.first() else { return ...; };
│   │               │                     │
│   │               │                     └── kalau TIDAK cocok: jalankan ini (wajib keluar)
│   │               └── nilai yang dicek
│   └── pola yang diharapkan
└── kalau cocok: variabel `pertama` bisa dipakai sampai akhir function
```
- Blok `else` **wajib** keluar dari function (dengan `return`), keluar dari loop (`break`/`continue`), atau panic. Ia tidak boleh "jalan terus", karena `pertama` tidak punya nilai.
- Kelebihannya: tidak ada kurung kurawal bertumpuk. Kode utama tetap rata kiri dan mudah dibaca.

| Cara | Kapan dipakai |
|---|---|
| `match` | Kedua kasus sama-sama penting, atau ingin menghasilkan nilai |
| `if let` | Hanya peduli kasus `Some` (boleh ditambah `else`) |
| `let else` | Butuh isinya untuk sisa function, dan kalau `None` langsung keluar |

### 3.7 unwrap dan expect

`.unwrap()` adalah cara **paling cepat** (dan paling berbahaya) membuka `Option`:
- Kalau `Some(x)`: kembalikan `x`.
- Kalau `None`: **panic**, program langsung berhenti.

```rust
fn main() {
    let nilai = [80, 95, 70];

    let a = nilai.get(1).unwrap();
    println!("a = {}", a);

    let b = nilai.get(10).unwrap();
    println!("b = {}", b);
}
```
Output:
```
a = 95
thread 'main' (12345) panicked at src/main.rs:7:27:
called `Option::unwrap()` on a `None` value
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
Baris `b = ...` tidak pernah dicetak, karena program sudah berhenti. Angka `(12345)` adalah nomor thread yang berbeda di setiap komputer, abaikan saja.

Pesan `called Option::unwrap() on a None value` tidak menjelaskan **kenapa** nilainya kosong. Karena itu ada **`.expect("pesan")`**: sama seperti `unwrap`, tapi kamu menulis sendiri pesan panic-nya:
```rust
fn main() {
    let nilai = [80, 95, 70];
    let b = nilai.get(10).expect("index 10 harus ada di daftar nilai");
    println!("b = {}", b);
}
```
Output:
```
thread 'main' (12345) panicked at src/main.rs:3:27:
index 10 harus ada di daftar nilai
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
Kamu sudah memakai `expect` sejak Day 5 untuk `read_line` dan `parse`. Sekarang kamu tahu apa yang sebenarnya terjadi.

### Kapan boleh memakai unwrap/expect?
| ✅ Boleh | ❌ Hindari |
|---|---|
| Di **test** (`#[test]`): kalau panic, test gagal, dan itu memang yang diinginkan | Data dari **user** (input keyboard, file, internet). User bisa mengetik apa saja |
| Program coba-coba yang akan dibuang | Program yang dipakai orang lain |
| Kamu **yakin 100%** nilainya pasti ada, dan bisa menjelaskan kenapa di pesan `expect` | Hanya karena malas menulis `match` |

> 💡 Pilih `expect` daripada `unwrap`. Pesan yang jelas sangat membantu saat mencari bug. Di Day 14 (Boss Todo CLI) kamu akan ditantang menulis program **tanpa satu pun** `unwrap()`.

### 3.8 Nilai cadangan: unwrap_or dan teman-temannya

Sering kali, kalau nilainya tidak ada, kamu cukup memakai **nilai cadangan** (*default*). Tidak perlu `match`:
```rust
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

fn main() {
    // unwrap_or: kalau None, pakai nilai yang kamu tentukan
    let a = bagi(10, 2).unwrap_or(0);
    let b = bagi(10, 0).unwrap_or(0);
    println!("a = {}, b = {}", a, b);

    // unwrap_or_default: kalau None, pakai nilai bawaan tipenya
    let c = bagi(7, 0).unwrap_or_default();
    let jumlah: u32 = "abc".parse().ok().unwrap_or_default();
    println!("c = {}, jumlah = {}", c, jumlah);

    // is_some dan is_none: hanya mengecek, tidak membuka
    let absen = ["Komang", "Budi"];
    println!("Ada isinya? {}", absen.get(1).is_some());
    println!("Kosong?     {}", absen.get(5).is_none());
}
```
Output:
```
a = 5, b = 0
c = 0, jumlah = 0
Ada isinya? true
Kosong?     true
```

| Method | Kalau `Some(x)` | Kalau `None` |
|---|---|---|
| `.unwrap()` | `x` | **panic** |
| `.expect("pesan")` | `x` | **panic** dengan pesanmu |
| `.unwrap_or(cadangan)` | `x` | `cadangan` |
| `.unwrap_or_default()` | `x` | Nilai bawaan: `0` untuk angka, `""` untuk `String`, `false` untuk `bool` |
| `.is_some()` | `true` | `false` |
| `.is_none()` | `false` | `true` |

> 💡 Jangan menulis `if x.is_some() { x.unwrap() }`. Itu sama saja dengan `if let Some(isi) = x`, tapi lebih panjang dan rawan salah. `cargo clippy` akan menegurmu kalau melakukannya.

Contoh nyata: nama tampilan dengan cadangan "Tamu":
```rust
fn nama_tampilan(nama: Option<&str>) -> &str {
    nama.unwrap_or("Tamu")
}

fn main() {
    println!("Selamat datang, {}!", nama_tampilan(Some("Komang")));
    println!("Selamat datang, {}!", nama_tampilan(None));
}
```
Output:
```
Selamat datang, Komang!
Selamat datang, Tamu!
```

### 3.9 Operator tanda tanya pada Option

Bayangkan function yang membutuhkan **beberapa** nilai opsional sekaligus. Dengan `match` atau `let else`, kodenya jadi panjang:
```rust
fn jumlah_dua_pertama(daftar: &[i32]) -> Option<i32> {
    let Some(a) = daftar.first() else {
        return None;
    };
    let Some(b) = daftar.get(1) else {
        return None;
    };
    Some(a + b)
}

fn main() {
    println!("{:?}", jumlah_dua_pertama(&[3, 4, 5]));
    println!("{:?}", jumlah_dua_pertama(&[3]));
}
```
Output:
```
Some(7)
None
```
Pola "kalau `None`, langsung `return None`" sangat sering muncul, sampai Rust memberinya **singkatan**: tanda tanya `?`. Bahkan `cargo clippy` akan menegur kode di atas dengan `warning: this let...else may be rewritten with the ? operator`.
```rust
fn jumlah_dua_pertama(daftar: &[i32]) -> Option<i32> {
    let a = daftar.first()?;
    let b = daftar.get(1)?;
    Some(a + b)
}

fn main() {
    println!("{:?}", jumlah_dua_pertama(&[3, 4, 5]));
    println!("{:?}", jumlah_dua_pertama(&[3]));
}
```
Output sama persis. `?` di belakang sebuah `Option` artinya:
- Kalau `Some(x)`: ambil `x`, lanjutkan.
- Kalau `None`: **langsung keluar** dari function dengan mengembalikan `None`.

Contoh lain: menghitung total harga dari teks yang diketik user.
```rust
fn total_harga(jumlah_teks: &str, harga_satuan: u32) -> Option<u32> {
    let jumlah: u32 = jumlah_teks.trim().parse().ok()?;
    let total = jumlah.checked_mul(harga_satuan)?;
    Some(total)
}

fn main() {
    println!("{:?}", total_harga("3", 15_000));
    println!("{:?}", total_harga("tiga", 15_000));
    println!("{:?}", total_harga("999999", 15_000));
}
```
Output:
```
Some(45000)
None
None
```
Ada dua hal yang bisa gagal (teks bukan angka, atau hasilnya overflow), dan `?` menangani keduanya dalam satu karakter.

### `?` hanya boleh di function yang mengembalikan Option
`?` bisa "mengembalikan `None`" hanya kalau function-nya memang mengembalikan `Option`. Di `main` biasa (yang tidak mengembalikan apa-apa), `?` tidak bisa dipakai:
```rust
fn main() {
    let nilai = [80, 95, 70];
    let pertama = nilai.first()?;
    println!("{pertama}");
}
```
Error:
```
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:3:32
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let nilai = [80, 95, 70];
3 |     let pertama = nilai.first()?;
  |                                ^ cannot use the `?` operator in a function that returns `()`
```
Di `main`, pakai `match`, `if let`, `let else`, atau `unwrap_or`. Pemakaian `?` yang lebih luas (bersama `Result`) ada di Day 13.

### 3.10 Option di dalam struct

`Option` sangat cocok untuk field yang **boleh kosong**. Misalnya kontak di HP: nama wajib, nomor telepon dan email opsional.
```rust
struct Kontak {
    nama: String,
    telepon: Option<String>,
    umur: Option<u32>,
}

impl Kontak {
    fn info(&self) -> String {
        let telepon = match &self.telepon {
            Some(nomor) => nomor.as_str(),
            None => "-",
        };
        let umur = match self.umur {
            Some(u) => format!("{} tahun", u),
            None => String::from("tidak diisi"),
        };
        format!("{:<8}| telp: {:<14}| umur: {}", self.nama, telepon, umur)
    }

    fn bisa_ditelepon(&self) -> bool {
        self.telepon.is_some()
    }
}

fn main() {
    let komang = Kontak {
        nama: String::from("Komang"),
        telepon: Some(String::from("0812-3456-7890")),
        umur: Some(24),
    };
    let budi = Kontak {
        nama: String::from("Budi"),
        telepon: None,
        umur: None,
    };

    println!("{}", komang.info());
    println!("{}", budi.info());
    println!("Budi bisa ditelepon? {}", budi.bisa_ditelepon());
}
```
Output:
```
Komang  | telp: 0812-3456-7890| umur: 24 tahun
Budi    | telp: -             | umur: tidak diisi
Budi bisa ditelepon? false
```
> 💡 `{:<8}` artinya "rata kiri, lebar minimal 8 karakter". Formatting seperti ini dibahas lengkap di Day 11.

### Jebakan: `match self.telepon` tanpa `&`
Perhatikan `match &self.telepon` memakai `&`, sedangkan `match self.umur` tidak. Kenapa? Coba hapus `&`-nya:
```rust
struct Kontak {
    nama: String,
    telepon: Option<String>,
}

impl Kontak {
    fn info(&self) -> String {
        match self.telepon {
            Some(nomor) => format!("{} ({})", self.nama, nomor),
            None => format!("{} (tanpa telepon)", self.nama),
        }
    }
}

fn main() {
    let k = Kontak {
        nama: String::from("Komang"),
        telepon: None,
    };
    println!("{}", k.info());
}
```
Error:
```
error[E0507]: cannot move out of `self.telepon` as enum variant `Some` which is behind a shared reference
 --> src/main.rs:8:15
  |
8 |         match self.telepon {
  |               ^^^^^^^^^^^^
9 |             Some(nomor) => format!("{} ({})", self.nama, nomor),
  |                  ----- data moved here because `nomor` has type `String`, which does not implement the `Copy` trait
```
Method ini hanya **meminjam** `self` (`&self`). Tanpa `&`, pola `Some(nomor)` mencoba **memindahkan** `String` keluar dari struct pinjaman, dan itu dilarang (Day 7). Dengan `match &self.telepon`, `nomor` menjadi **reference** (`&String`), jadi aman.

`self.umur` tidak butuh `&` karena isinya `u32`, tipe `Copy` yang cukup disalin.

| Isi Option | Cara match di method `&self` |
|---|---|
| Tipe `Copy` (`u32`, `f64`, `bool`, `char`) | `match self.umur` (boleh juga dengan `&`) |
| Bukan `Copy` (`String`, struct lain) | `match &self.telepon` |

### 3.11 Mengetes function yang mengembalikan Option

`Option` bisa dibandingkan langsung dengan `assert_eq!`, jadi test-nya sangat mudah:
```rust
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

fn cari_index(daftar: &[&str], dicari: &str) -> Option<usize> {
    for (i, nama) in daftar.iter().enumerate() {
        if *nama == dicari {
            return Some(i);
        }
    }
    None
}

fn main() {
    println!("{:?}", bagi(9, 3));
    println!("{:?}", cari_index(&["a", "b"], "b"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bagi_normal() {
        assert_eq!(bagi(10, 2), Some(5));
    }

    #[test]
    fn bagi_dengan_nol() {
        assert_eq!(bagi(10, 0), None);
    }

    #[test]
    fn cari_yang_ada() {
        let absen = ["Komang", "Budi", "Wayan"];
        assert_eq!(cari_index(&absen, "Wayan"), Some(2));
    }

    #[test]
    fn cari_yang_tidak_ada() {
        let absen = ["Komang", "Budi"];
        assert!(cari_index(&absen, "Made").is_none());
    }

    #[test]
    fn cari_di_daftar_kosong() {
        assert_eq!(cari_index(&[], "Komang"), None);
    }
}
```
Output `cargo test`:
```
running 5 tests
test tests::bagi_dengan_nol ... ok
test tests::bagi_normal ... ok
test tests::cari_di_daftar_kosong ... ok
test tests::cari_yang_ada ... ok
test tests::cari_yang_tidak_ada ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```
> 💡 Urutan baris `test tests::...` bisa berbeda di komputermu, karena test dijalankan bersamaan. Itu normal.

> 💡 Selalu tes **kedua** kemungkinan: kasus yang menghasilkan `Some` **dan** kasus yang menghasilkan `None`. Kasus `None` (daftar kosong, dibagi nol, tidak ketemu) justru yang paling sering terlupa.

### 3.12 Intip besok: map dan and_then

`Option` punya banyak method lain. Dua yang paling terkenal adalah `map` dan `and_then`. Keduanya memakai **closure**, yaitu function kecil tanpa nama yang ditulis dengan `|x| ...`. Closure baru dipelajari besok (Day 11), jadi di sini hanya intip sebentar:
```rust
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

fn main() {
    // map: ubah isinya kalau ada, biarkan None kalau kosong
    println!("{:?}", bagi(10, 2).map(|hasil| hasil * 100));
    println!("{:?}", bagi(10, 0).map(|hasil| hasil * 100));

    // and_then: sambung dengan operasi lain yang juga bisa None
    println!("{:?}", bagi(100, 5).and_then(|hasil| bagi(hasil, 2)));
    println!("{:?}", bagi(100, 5).and_then(|hasil| bagi(hasil, 0)));
}
```
Output:
```
Some(500)
None
Some(10)
None
```
`|hasil| hasil * 100` dibaca "function kecil yang menerima `hasil` lalu mengembalikan `hasil * 100`". Tidak perlu dihafal sekarang. Semua yang bisa dilakukan `map` dan `and_then` juga bisa ditulis dengan `match` yang sudah kamu kuasai.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `hasil + 1` dengan `hasil: Option<i32>` | `E0369 cannot add {integer} to Option<i32>` | Buka dulu dengan `match`, `if let`, atau `unwrap_or` |
| `println!("{}", x)` dengan `x: Option<i32>` | `E0277 Option<i32> doesn't implement std::fmt::Display` | Pakai `{:?}`, atau buka dulu isinya |
| `match` tanpa cabang `None` | `E0004 non-exhaustive patterns: None not covered` | Tambah `None => ...` |
| `let x = None;` | `E0282 type annotations needed for Option<_>` | Tulis tipenya: `let x: Option<i32> = None;` |
| `return 5;` di function `-> Option<i32>` | `E0308 mismatched types: expected Option<i32>, found integer` | Bungkus: `Some(5)` |
| `?` di dalam `fn main()` | `E0277 the ? operator can only be used in a function that returns Result or Option` | Pakai `match`/`let else`, atau pindahkan ke function yang mengembalikan `Option` |
| `match self.telepon` dengan `Option<String>` di method `&self` | `E0507 cannot move out of self.telepon` | Tulis `match &self.telepon` |
| `.unwrap()` pada `None` | Panic: `called Option::unwrap() on a None value` | Pakai `match`, `unwrap_or`, atau minimal `expect` dengan pesan jelas |
| `if x.is_some() { x.unwrap() }` | clippy: `called unwrap on x after checking its variant with is_some` | Pakai `if let Some(isi) = x` |

### ✍️ Latihan mini
1. Buat function `akar_bulat(n: i32) -> Option<i32>` yang mengembalikan `None` kalau `n` negatif, dan `Some(...)` berisi akar kuadrat yang dibulatkan ke bawah kalau tidak. Petunjuk: `(n as f64).sqrt() as i32`.
2. Buat function `huruf_pertama(teks: &str) -> Option<char>`. Petunjuk: `teks.chars().next()` sudah mengembalikan `Option<char>`. Tes dengan `"Rust"` dan `""`.
3. Buat function `nilai_ke(daftar: &[u32], nomor: usize) -> u32` yang memakai `.get()` dan `unwrap_or(0)`.
4. Buat struct `Mahasiswa { nama: String, ipk: Option<f64> }` (mahasiswa baru belum punya IPK). Buat method `status(&self) -> String` yang menghasilkan `"IPK: 3.50"` atau `"Belum ada IPK"`.
5. Buat function `selisih_aman(a: u32, b: u32) -> Option<u32>` memakai `checked_sub`. Lalu buat function `sisa_setelah_dua_belanja(saldo: u32, x: u32, y: u32) -> Option<u32>` yang memakai `selisih_aman` dua kali dengan `?`.
6. Tulis minimal 4 test untuk latihan 1 dan 5 (kasus `Some` dan kasus `None`).

---

## 4. Comparing

### 🤔 Apa itu?
**Comparing** (membandingkan) adalah menjawab pertanyaan seperti "apakah dua nilai ini **sama**?" dan "mana yang **lebih besar**?". Untuk angka kamu sudah melakukannya sejak Day 3 dengan `==`, `!=`, `<`, `>`, `<=`, `>=`.

Seperti di bagian 2, operator pembanding juga **trait**. Bedanya, trait pembanding ada di module `std::cmp` (*cmp* = *compare*), dan sudah termasuk prelude sehingga tidak perlu `use`.

| Operator | Trait | Pertanyaannya |
|---|---|---|
| `==`, `!=` | `PartialEq` | "Apakah sama?" |
| `<`, `>`, `<=`, `>=` | `PartialOrd` | "Mana yang lebih besar?" |

Bagian ini menjawab: bagaimana membuat struct buatanmu bisa dibandingkan, bagaimana Rust menentukan urutannya, dan bagaimana mengurutkan sebuah daftar.

### 4.1 Sama atau tidak: PartialEq

Struct buatanmu **tidak otomatis** bisa dibandingkan dengan `==`:
```rust
struct Mahasiswa {
    nama: String,
    nim: u32,
}

fn main() {
    let a = Mahasiswa { nama: String::from("Komang"), nim: 101 };
    let b = Mahasiswa { nama: String::from("Komang"), nim: 101 };
    println!("{}", a == b);
}
```
Error:
```
error[E0369]: binary operation `==` cannot be applied to type `Mahasiswa`
 --> src/main.rs:9:22
  |
9 |     println!("{}", a == b);
  |                    - ^^ - Mahasiswa
  |                    |
  |                    Mahasiswa
  |
note: an implementation of `PartialEq` might be missing for `Mahasiswa`
 --> src/main.rs:1:1
  |
1 | struct Mahasiswa {
  | ^^^^^^^^^^^^^^^^ must implement `PartialEq`
help: consider annotating `Mahasiswa` with `#[derive(PartialEq)]`
  |
1 + #[derive(PartialEq)]
2 | struct Mahasiswa {
  |
```
Compiler bahkan memberi tahu solusinya: tambahkan `#[derive(PartialEq)]`.
```rust
#[derive(Debug, PartialEq)]
struct Mahasiswa {
    nama: String,
    nim: u32,
}

fn main() {
    let a = Mahasiswa { nama: String::from("Komang"), nim: 101 };
    let b = Mahasiswa { nama: String::from("Komang"), nim: 101 };
    let c = Mahasiswa { nama: String::from("Komang"), nim: 102 };

    println!("a == b ? {}", a == b);
    println!("a == c ? {}", a == c);
    println!("a != c ? {}", a != c);
}
```
Output:
```
a == b ? true
a == c ? false
a != c ? true
```
`derive(PartialEq)` membuat dua struct dianggap sama kalau **semua field-nya sama**. `a` dan `c` punya nama yang sama, tapi `nim` berbeda, jadi tidak sama. Operator `!=` otomatis ikut tersedia.

### `assert_eq!` butuh `PartialEq` dan `Debug`
`assert_eq!(a, b)` membandingkan dengan `==`, lalu kalau gagal, mencetak kedua nilai dengan `{:?}`. Jadi struct yang dites dengan `assert_eq!` butuh **dua** trait. Tanpa `Debug`:
```
error[E0277]: `Mahasiswa` doesn't implement `Debug`
  --> src/main.rs:10:5
   |
10 |     assert_eq!(a, b);
   |     ^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Mahasiswa`
```
Karena itu, kebiasaan yang baik: hampir selalu tulis `#[derive(Debug, PartialEq)]` untuk struct data.

### Membandingkan tipe yang berbeda
Rust tidak membandingkan tipe yang berbeda secara diam-diam:
```rust
fn main() {
    let a = 5;
    let b = 5.0;
    println!("{}", a == b);
}
```
Error:
```
error[E0277]: can't compare `{integer}` with `{float}`
 --> src/main.rs:4:22
  |
4 |     println!("{}", a == b);
  |                      ^^ no implementation for `{integer} == {float}`
```
Kamu harus menyamakan tipenya dulu, misalnya `a as f64 == b`. Ada beberapa pengecualian yang memang sudah disediakan, misalnya `String` dengan `&str`:
```rust
fn main() {
    let nama = String::from("Komang");
    println!("{}", nama == "Komang");
}
```
Output:
```
true
```

### 4.2 Lebih besar atau lebih kecil: PartialOrd

Untuk `<`, `>`, `<=`, `>=`, tambahkan `#[derive(PartialOrd)]`. `PartialOrd` **mewajibkan** `PartialEq` juga, jadi keduanya selalu ditulis bersama.

Contoh: nomor versi aplikasi seperti `1.2.0` dan `1.10.0`.
```rust
#[derive(Debug, PartialEq, PartialOrd)]
struct Versi {
    mayor: u32,
    minor: u32,
    patch: u32,
}

fn main() {
    let lama = Versi { mayor: 1, minor: 2, patch: 0 };
    let baru = Versi { mayor: 1, minor: 10, patch: 0 };

    println!("1.2.0 < 1.10.0 ? {}", lama < baru);
    println!("1.2.0 >= 1.10.0 ? {}", lama >= baru);

    // Bandingkan dengan teks biasa
    println!("\"1.2.0\" < \"1.10.0\" ? {}", "1.2.0" < "1.10.0");
}
```
Output:
```
1.2.0 < 1.10.0 ? true
1.2.0 >= 1.10.0 ? false
"1.2.0" < "1.10.0" ? false
```
Perhatikan baris terakhir! Sebagai **teks**, `"1.2.0"` dianggap lebih besar dari `"1.10.0"`, karena teks dibandingkan huruf demi huruf seperti kamus: karakter `'2'` lebih besar dari `'1'`. Dengan struct `Versi`, angka `2` dan `10` dibandingkan sebagai **angka**, jadi hasilnya benar.

### Urutan teks
Teks (`&str` dan `String`) dibandingkan seperti urutan di kamus, karakter demi karakter:
```rust
fn main() {
    println!("{}", "apel" < "jeruk");
    println!("{}", "jeruk" < "jerukbali");
    println!("{}", "Zebra" < "apel");
}
```
Output:
```
true
true
true
```
Baris terakhir mungkin mengejutkan: huruf **kapital** dianggap lebih kecil dari huruf kecil, karena di tabel karakter komputer, `'A'` sampai `'Z'` letaknya sebelum `'a'` sampai `'z'`.

### 4.3 Cara derive membandingkan

`derive(PartialOrd)` membandingkan struct **field demi field, dari atas ke bawah**, persis seperti mengurutkan kata di kamus:
1. Bandingkan field **pertama**. Kalau berbeda, selesai, itulah hasilnya.
2. Kalau sama, bandingkan field **kedua**. Dan seterusnya.

```
Versi { mayor: 1, minor: 2,  patch: 9 }
Versi { mayor: 1, minor: 10, patch: 0 }
        ───────   ─────────
        sama →    2 < 10 → SELESAI: yang pertama lebih kecil
                  (patch tidak dilihat lagi)
```
Artinya **urutan penulisan field itu penting**. Lihat dua struct ini yang isinya sama, tapi urutan field-nya berbeda:
```rust
#[derive(Debug, PartialEq, PartialOrd)]
struct PesertaA {
    nilai: u32,
    nama: String,
}

#[derive(Debug, PartialEq, PartialOrd)]
struct PesertaB {
    nama: String,
    nilai: u32,
}

fn main() {
    let komang_a = PesertaA { nilai: 70, nama: String::from("Komang") };
    let budi_a = PesertaA { nilai: 90, nama: String::from("Budi") };

    let komang_b = PesertaB { nama: String::from("Komang"), nilai: 70 };
    let budi_b = PesertaB { nama: String::from("Budi"), nilai: 90 };

    println!("A: Komang < Budi ? {}", komang_a < budi_a);
    println!("B: Komang < Budi ? {}", komang_b < budi_b);
}
```
Output:
```
A: Komang < Budi ? true
B: Komang < Budi ? false
```
- `PesertaA` membandingkan `nilai` dulu: 70 < 90, jadi Komang lebih kecil.
- `PesertaB` membandingkan `nama` dulu: `"Komang"` > `"Budi"` (K setelah B), jadi Komang lebih besar.

> 💡 Taruh field yang paling menentukan urutan di **paling atas**.

### Enum: urutan varian
Untuk enum, varian yang ditulis **lebih dulu** dianggap **lebih kecil**:
```rust
#[derive(Debug, PartialEq, PartialOrd)]
enum Ukuran {
    Kecil,
    Sedang,
    Besar,
}

#[derive(Debug, PartialEq, PartialOrd)]
enum Tiket {
    Ekonomi(u32),
    Bisnis(u32),
}

fn main() {
    println!("Kecil < Besar ? {}", Ukuran::Kecil < Ukuran::Besar);
    println!("Sedang > Besar ? {}", Ukuran::Sedang > Ukuran::Besar);

    // Varian dibandingkan dulu, baru isinya
    let mahal = Tiket::Ekonomi(5_000_000);
    let murah = Tiket::Bisnis(100);
    println!("Ekonomi(5jt) < Bisnis(100) ? {}", mahal < murah);
    println!("Ekonomi(5) < Ekonomi(9) ? {}", Tiket::Ekonomi(5) < Tiket::Ekonomi(9));
}
```
Output:
```
Kecil < Besar ? true
Sedang > Besar ? false
Ekonomi(5jt) < Bisnis(100) ? true
Ekonomi(5) < Ekonomi(9) ? true
```
`Ekonomi` ditulis sebelum `Bisnis`, jadi **semua** tiket Ekonomi dianggap lebih kecil dari **semua** tiket Bisnis, berapa pun angkanya. Isi angka baru dilihat kalau variannya sama.

### 4.4 Eq dan Ord, dan kenapa f64 hanya Partial

Kenapa namanya **Partial**Eq dan **Partial**Ord? "Partial" artinya **sebagian**: ada kemungkinan dua nilai **tidak bisa dibandingkan**. Contoh nyatanya adalah **`NaN`** (*Not a Number*, "bukan angka") di `f64`, hasil dari hitungan seperti `0.0 / 0.0` (Day 6).
```rust
fn main() {
    let a = f64::NAN;
    let b = f64::NAN;

    println!("NaN == NaN ? {}", a == b);
    println!("NaN < 1.0  ? {}", a < 1.0);
    println!("NaN > 1.0  ? {}", a > 1.0);
    println!("is_nan     ? {}", a.is_nan());
}
```
Output:
```
NaN == NaN ? false
NaN < 1.0  ? false
NaN > 1.0  ? false
is_nan     ? true
```
`NaN` bahkan **tidak sama dengan dirinya sendiri**, dan tidak lebih besar atau lebih kecil dari apa pun. Karena itu `f64` hanya bisa "sebagian" dibandingkan.

Tipe yang **selalu** bisa dibandingkan dengan pasti punya dua trait tambahan:

| Trait | Artinya | Dimiliki oleh |
|---|---|---|
| `PartialEq` | Bisa `==`, tapi mungkin ada nilai yang tidak sama dengan dirinya sendiri | Semua angka termasuk `f64`, `bool`, `char`, `String`, `&str` |
| `Eq` | `PartialEq` **plus** jaminan: setiap nilai pasti sama dengan dirinya sendiri | Semua di atas **kecuali** `f32` dan `f64` |
| `PartialOrd` | Bisa `<` dan `>`, tapi mungkin ada pasangan yang tidak bisa diurutkan | Semua angka termasuk `f64`, `char`, `String`, `&str` |
| `Ord` | `PartialOrd` **plus** jaminan: **setiap** pasangan pasti bisa diurutkan | Semua di atas **kecuali** `f32` dan `f64` |

Kenapa ini penting? Beberapa fitur **mewajibkan** `Ord`, misalnya `sort()` (bagian 4.7) dan `std::cmp::max` (bagian 4.6). Karena itu `f64` tidak bisa memakai keduanya secara langsung.

### Derive keempatnya
Untuk struct yang semua field-nya bukan `f32`/`f64`, kamu bisa derive keempatnya. `Ord` membutuhkan `Eq` dan `PartialOrd`, jadi tulis lengkap:
```rust
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Versi {
    mayor: u32,
    minor: u32,
    patch: u32,
}
```
Kalau `Eq` lupa ditulis:
```
error[E0277]: the trait bound `Versi: Eq` is not satisfied
   --> src/main.rs:2:8
    |
  1 | #[derive(Debug, PartialEq, PartialOrd, Ord)]
    |                                        --- in this derive macro expansion
  2 | struct Versi {
    |        ^^^^^ the trait `Eq` is not implemented for `Versi`
```
Kalau ada field `f64`, `Eq` tidak bisa di-derive:
```rust
#[derive(PartialEq, Eq)]
struct Produk {
    nama: String,
    harga: f64,
}
```
Error:
```
error[E0277]: the trait bound `f64: Eq` is not satisfied
   --> src/main.rs:4:5
    |
  1 | #[derive(PartialEq, Eq)]
    |                     -- in this derive macro expansion
...
  4 |     harga: f64,
    |     ^^^^^^^^^^ the trait `Eq` is not implemented for `f64`
```
> 💡 Ini salah satu alasan uang sebaiknya disimpan dalam **bilangan bulat** (misalnya `u64` rupiah, atau sen), bukan `f64`. Selain bisa `Eq` dan `Ord`, bilangan bulat juga tidak punya masalah pembulatan seperti `0.1 + 0.2` yang hasilnya `0.30000000000000004`.

### 4.5 Ordering dan cmp

Untuk tipe `Ord`, ada method **`.cmp()`** yang menjawab perbandingan dalam **satu** langkah. Hasilnya bertipe enum **`std::cmp::Ordering`** dengan tiga varian:

| Varian | Artinya |
|---|---|
| `Ordering::Less` | Nilai kiri **lebih kecil** |
| `Ordering::Equal` | Keduanya **sama** |
| `Ordering::Greater` | Nilai kiri **lebih besar** |

Sangat cocok dipadukan dengan `match`. Contoh permainan tebak angka:
```rust
use std::cmp::Ordering;

fn cek_tebakan(tebakan: u32, rahasia: u32) -> &'static str {
    match tebakan.cmp(&rahasia) {
        Ordering::Less => "Terlalu kecil!",
        Ordering::Greater => "Terlalu besar!",
        Ordering::Equal => "Benar! 🎉",
    }
}

fn main() {
    let rahasia = 42;
    for tebakan in [30, 50, 42] {
        println!("Tebak {}: {}", tebakan, cek_tebakan(tebakan, rahasia));
    }
}
```
Output:
```
Tebak 30: Terlalu kecil!
Tebak 50: Terlalu besar!
Tebak 42: Benar! 🎉
```
- `tebakan.cmp(&rahasia)`: perhatikan `&`. `cmp` meminjam nilai pembandingnya.
- `match` memaksamu menangani ketiga kemungkinan, jadi tidak ada kasus yang terlupa.
- `&'static str` artinya teks tetap yang ditulis langsung di kode (Day 13 menjelaskan `'static`). Untuk sekarang, anggap saja "teks biasa yang dikembalikan function".

> 💡 Dibandingkan `if tebakan < rahasia { } else if tebakan > rahasia { } else { }`, versi `match` lebih jelas: tiga kemungkinan, tiga cabang.

### partial_cmp untuk tipe Partial
Tipe yang hanya `PartialOrd` (seperti `f64`) punya **`.partial_cmp()`**, yang mengembalikan `Option<Ordering>`. Ya, `Option` dari bagian 3! `None` artinya "tidak bisa dibandingkan" (karena ada `NaN`):
```rust
fn main() {
    let a: f64 = 2.5;
    println!("{:?}", a.partial_cmp(&1.0));
    println!("{:?}", a.partial_cmp(&2.5));
    println!("{:?}", a.partial_cmp(&f64::NAN));
}
```
Output:
```
Some(Greater)
Some(Equal)
None
```

### 4.6 max dan min

Untuk mencari yang lebih besar atau lebih kecil dari **dua** nilai:
```rust
use std::cmp::{max, min};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Versi {
    mayor: u32,
    minor: u32,
    patch: u32,
}

fn main() {
    let a: i32 = 7;
    let b: i32 = 3;

    // Sebagai method
    println!("a.max(b) = {}", a.max(b));
    println!("a.min(b) = {}", a.min(b));

    // Sebagai function dari std::cmp
    println!("max(a, b) = {}", max(a, b));
    println!("min(a, b) = {}", min(a, b));

    // clamp: paksa nilai masuk ke rentang tertentu
    let nilai_ujian: i32 = 105;
    println!("clamp = {}", nilai_ujian.clamp(0, 100));

    // f64 punya max/min sendiri
    let suhu: f64 = 30.5;
    println!("suhu.max(32.0) = {}", suhu.max(32.0));

    // Struct dengan derive Ord juga bisa
    let v1 = Versi { mayor: 1, minor: 4, patch: 2 };
    let v2 = Versi { mayor: 1, minor: 10, patch: 0 };
    println!("Versi terbaru: {:?}", max(v1, v2));
}
```
Output:
```
a.max(b) = 7
a.min(b) = 3
max(a, b) = 7
min(a, b) = 3
clamp = 100
suhu.max(32.0) = 32
Versi terbaru: Versi { mayor: 1, minor: 10, patch: 0 }
```
| Cara | Syarat | Catatan |
|---|---|---|
| `a.max(b)`, `a.min(b)` | `Ord` | Untuk bilangan bulat, `char`, `String`, struct dengan `derive(Ord)` |
| `std::cmp::max(a, b)`, `min(a, b)` | `Ord` | Sama saja, bentuk function |
| `x.clamp(bawah, atas)` | `Ord` | Kalau di bawah rentang jadi `bawah`, kalau di atas jadi `atas` |
| `x.max(y)` untuk `f64` | Khusus `f64`/`f32` | Method terpisah milik `f64`. Kalau salah satunya `NaN`, yang dipilih yang bukan `NaN` |

> 💡 `max(v1, v2)` **mengambil kepemilikan** `v1` dan `v2` (move), lalu mengembalikan salah satunya. Untuk struct yang tidak `Copy`, setelah itu `v1` dan `v2` tidak bisa dipakai lagi. Untuk mencari yang terbesar dari **banyak** nilai, pakai function `terbesar` buatanmu dari bagian 1.

### 4.7 Mengurutkan array dengan sort

Array dan slice punya method **`.sort()`** yang mengurutkan isinya dari kecil ke besar. Syaratnya: isinya harus **`Ord`**, dan variabelnya harus **`mut`** karena isinya diubah.
```rust
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ukuran {
    Kecil,
    Sedang,
    Besar,
}

fn main() {
    let mut nilai = [70, 95, 60, 88];
    nilai.sort();
    println!("Naik : {:?}", nilai);

    nilai.reverse();
    println!("Turun: {:?}", nilai);

    let mut nama = ["Wayan", "budi", "Komang", "Ayu"];
    nama.sort();
    println!("Nama : {:?}", nama);

    let mut pesanan = [Ukuran::Besar, Ukuran::Kecil, Ukuran::Sedang, Ukuran::Kecil];
    pesanan.sort();
    println!("Ukuran: {:?}", pesanan);
}
```
Output:
```
Naik : [60, 70, 88, 95]
Turun: [95, 88, 70, 60]
Nama : ["Ayu", "Komang", "Wayan", "budi"]
Ukuran: [Kecil, Kecil, Sedang, Besar]
```
- `.reverse()` membalik urutan. Urutkan dulu, lalu balik, untuk mendapat urutan besar ke kecil.
- `"budi"` ada di paling akhir karena huruf kecil dianggap lebih besar dari huruf kapital (bagian 4.2).
- Enum diurutkan sesuai urutan varian (bagian 4.3).

Kalau lupa `mut`:
```rust
fn main() {
    let nilai = [70, 95, 60];
    nilai.sort();
    println!("{:?}", nilai);
}
```
Error:
```
error[E0596]: cannot borrow `nilai` as mutable, as it is not declared as mutable
 --> src/main.rs:3:5
  |
3 |     nilai.sort();
  |     ^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
2 |     let mut nilai = [70, 95, 60];
  |         +++
```

### Mengurutkan sebagian dengan slice
Karena `sort` adalah method milik slice, kamu bisa mengurutkan **sebagian** array saja:
```rust
fn main() {
    let mut antrian = [5, 4, 3, 2, 1];
    antrian[1..4].sort();
    println!("{:?}", antrian);
}
```
Output:
```
[5, 2, 3, 4, 1]
```
Hanya index 1 sampai 3 yang diurutkan (Day 7: `1..4` artinya 1 sampai sebelum 4).

### 4.8 Mengurutkan f64

`f64` bukan `Ord` (ingat `NaN`), jadi `sort()` menolak:
```rust
fn main() {
    let mut suhu: [f64; 4] = [30.5, 28.0, 33.2, 29.9];
    suhu.sort();
    println!("{:?}", suhu);
}
```
Error:
```
error[E0277]: the trait bound `f64: Ord` is not satisfied
   --> src/main.rs:3:10
    |
  3 |     suhu.sort();
    |          ^^^^ the trait `Ord` is not implemented for `f64`
```
Solusinya: **`sort_by`**, yaitu sort yang cara membandingkannya kamu tentukan sendiri. Cara membandingkannya ditulis sebagai **closure** (function kecil tanpa nama, Day 11). Untuk sekarang, cukup salin polanya:
```rust
fn main() {
    let mut suhu: [f64; 4] = [30.5, 28.0, 33.2, 29.9];

    suhu.sort_by(|a, b| a.total_cmp(b));
    println!("Naik : {:?}", suhu);

    suhu.sort_by(|a, b| b.total_cmp(a));
    println!("Turun: {:?}", suhu);
}
```
Output:
```
Naik : [28.0, 29.9, 30.5, 33.2]
Turun: [33.2, 30.5, 29.9, 28.0]
```
- `|a, b| a.total_cmp(b)` dibaca: "untuk setiap dua nilai `a` dan `b`, bandingkan dengan `total_cmp`".
- **`total_cmp`** adalah cara membandingkan `f64` yang selalu menghasilkan `Ordering` (bukan `Option`). `NaN` ditaruh di ujung, jadi tidak ada yang panic.
- Tukar menjadi `b.total_cmp(a)` untuk urutan **besar ke kecil**.

> 💡 Kamu mungkin menemukan pola `sort_by(|a, b| a.partial_cmp(b).unwrap())` di internet. Itu juga bekerja, **kecuali** ada `NaN`: `partial_cmp` mengembalikan `None`, lalu `unwrap()` membuat program panic. Pakai `total_cmp` supaya aman.

### 4.9 Menulis PartialEq sendiri

`derive` membandingkan **semua** field. Kadang itu bukan yang kamu mau. Misalnya struct `Uang` dengan catatan:
```rust
struct Uang {
    rupiah: u64,
    catatan: String,
}
```
Apakah `Rp 50.000 (gaji)` sama dengan `Rp 50.000 (hadiah)`? Sebagai **jumlah uang**, keduanya sama. Tapi `derive(PartialEq)` akan bilang berbeda karena `catatan`-nya berbeda.

Solusinya: tulis `impl PartialEq` sendiri. Cukup satu method, `eq`, yang mengembalikan `true` kalau dianggap sama:
```rust
struct Uang {
    rupiah: u64,
    catatan: String,
}

impl PartialEq for Uang {
    fn eq(&self, lain: &Uang) -> bool {
        self.rupiah == lain.rupiah // catatan sengaja diabaikan
    }
}

fn main() {
    let gaji = Uang { rupiah: 50_000, catatan: String::from("gaji") };
    let hadiah = Uang { rupiah: 50_000, catatan: String::from("hadiah") };
    let jajan = Uang { rupiah: 10_000, catatan: String::from("jajan") };

    println!("gaji == hadiah ? {}", gaji == hadiah);
    println!("gaji == jajan  ? {}", gaji == jajan);
    println!("gaji != jajan  ? {}", gaji != jajan);
    println!("({} dan {})", gaji.catatan, hadiah.catatan);
}
```
Output:
```
gaji == hadiah ? true
gaji == jajan  ? false
gaji != jajan  ? true
(gaji dan hadiah)
```
- `fn eq(&self, lain: &Uang) -> bool`: kedua nilai hanya **dipinjam** (`&`), tidak seperti `Add` yang mengambil kepemilikan. Membandingkan tidak perlu memiliki.
- `!=` otomatis tersedia: hasilnya kebalikan dari `eq`.

### Membandingkan dengan tipe lain
`PartialEq` juga punya parameter tipe untuk sisi kanan, sama seperti `Mul<u32>` di bagian 2.4. Jadi kamu bisa membandingkan `Uang` langsung dengan angka:
```rust
struct Uang {
    rupiah: u64,
}

impl PartialEq<u64> for Uang {
    fn eq(&self, angka: &u64) -> bool {
        self.rupiah == *angka
    }
}

fn main() {
    let dompet = Uang { rupiah: 25_000 };
    println!("Isi dompet 25.000? {}", dompet == 25_000);
    println!("Isi dompet 10.000? {}", dompet == 10_000);
}
```
Output:
```
Isi dompet 25.000? true
Isi dompet 10.000? false
```

### 4.10 Menulis PartialOrd sendiri

Dengan pola yang sama, kamu bisa menentukan sendiri arti "lebih besar". `PartialOrd` butuh satu method, **`partial_cmp`**, yang mengembalikan `Option<Ordering>`:
```rust
use std::cmp::Ordering;

struct Uang {
    rupiah: u64,
    catatan: String,
}

impl PartialEq for Uang {
    fn eq(&self, lain: &Uang) -> bool {
        self.rupiah == lain.rupiah
    }
}

impl PartialOrd for Uang {
    fn partial_cmp(&self, lain: &Uang) -> Option<Ordering> {
        self.rupiah.partial_cmp(&lain.rupiah)
    }
}

fn main() {
    let tabungan = Uang { rupiah: 120_000, catatan: String::from("tabungan") };
    let harga_sepatu = Uang { rupiah: 150_000, catatan: String::from("sepatu") };

    if tabungan >= harga_sepatu {
        println!("Bisa beli {}!", harga_sepatu.catatan);
    } else {
        println!("{} belum cukup untuk {}.", tabungan.catatan, harga_sepatu.catatan);
    }
}
```
Output:
```
tabungan belum cukup untuk sepatu.
```
- Kita **meminjam** perbandingan milik `u64`: `self.rupiah.partial_cmp(&lain.rupiah)`. Tidak perlu menulis `if` sendiri.
- Setelah `partial_cmp` ditulis, keempat operator `<`, `>`, `<=`, `>=` otomatis bisa dipakai.

### Aturan: PartialEq dan PartialOrd harus kompak
Kalau menulis sendiri, pastikan keduanya **memakai ukuran yang sama**. Kalau `==` hanya melihat `rupiah`, maka `partial_cmp` juga hanya melihat `rupiah`. Kalau tidak, bisa terjadi hal aneh: `a == b` bernilai `false`, tapi `a < b` dan `a > b` juga sama-sama `false`. Rust tidak mengecek aturan ini untukmu, jadi kamu yang harus berhati-hati.

> 💡 **Kapan derive, kapan tulis sendiri?** Derive dulu. Tulis sendiri **hanya** kalau ada field yang harus diabaikan (seperti `catatan`), atau urutannya harus beda dari urutan field.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `a == b` untuk struct tanpa derive | `E0369 binary operation == cannot be applied to type Mahasiswa` | `#[derive(PartialEq)]` |
| `assert_eq!(a, b)` untuk struct tanpa `Debug` | `E0277 Mahasiswa doesn't implement Debug` | `#[derive(Debug, PartialEq)]` |
| `5 == 5.0` | `E0277 can't compare {integer} with {float}` | Samakan tipenya: `5.0 == 5.0` atau `a as f64 == b` |
| `#[derive(PartialOrd)]` tanpa `PartialEq` | `E0277 can't compare Versi with Versi` | Tulis `#[derive(PartialEq, PartialOrd)]` |
| `#[derive(PartialEq, PartialOrd, Ord)]` tanpa `Eq` | `E0277 the trait bound Versi: Eq is not satisfied` | Tambah `Eq` |
| `#[derive(Eq)]` pada struct berisi `f64` | `E0277 the trait bound f64: Eq is not satisfied` | Hapus `Eq`/`Ord`, atau simpan angka sebagai bilangan bulat |
| `suhu.sort()` dengan `f64` | `E0277 the trait bound f64: Ord is not satisfied` | `suhu.sort_by(\|a, b\| a.total_cmp(b))` |
| `nilai.sort()` tanpa `mut` | `E0596 cannot borrow nilai as mutable` | `let mut nilai = ...` |
| `a.cmp(b)` tanpa `&` | `E0308 mismatched types: expected &i32, found i32` | `a.cmp(&b)` |
| Mengharapkan `"1.2.0" < "1.10.0"` bernilai `true` | Tidak ada error, tapi hasilnya `false` (bug!) | Simpan sebagai struct angka, bukan teks |

### ✍️ Latihan mini
1. Buat enum `Hari { Senin, Selasa, Rabu, Kamis, Jumat, Sabtu, Minggu }` dengan derive yang tepat. Cetak hasil `Hari::Senin < Hari::Jumat`. Lalu urutkan array `[Hari::Jumat, Hari::Senin, Hari::Rabu]` dengan `sort()`.
2. Buat struct `Tanggal { tahun: u32, bulan: u32, hari: u32 }` dengan derive `PartialEq, Eq, PartialOrd, Ord`. Kenapa urutan field-nya harus tahun, bulan, hari? Coba tukar urutannya dan lihat hasilnya.
3. Buat function `cek_suhu(suhu: i32) -> &'static str` yang memakai `suhu.cmp(&37)` dan `match`: kurang dari 37 "Normal", sama "Waspada", lebih "Demam".
4. Urutkan array `[3.5, -1.0, 2.25, 0.0]` dari besar ke kecil dengan `sort_by` dan `total_cmp`.
5. Buat struct `Produk { nama: String, harga: u32 }`. Tulis `impl PartialEq` dan `impl PartialOrd` sendiri yang **hanya** melihat `harga`. Tes bahwa dua produk berbeda nama dengan harga sama dianggap `==`.

---

## 5. Rangkuman

| Topik | Inti |
|---|---|
| Generic | Tulis sekali untuk banyak tipe. Tipe kosong ditulis `<T>` setelah nama function/struct/enum |
| Trait bound | Syarat untuk `T`: `T: PartialOrd + Copy`. Tanpa syarat, `T` tidak bisa apa-apa selain dipindah-pindah |
| `where` | Tempat menulis syarat yang panjang, setelah tipe return |
| `impl Trait` | Singkatan dari generic dengan trait bound (Day 9) |
| Struct/enum generic | `Titik<T>`, `Pasangan<T, U>`, `Option<T>`, `Result<T, E>` |
| `impl<T>` | Method untuk semua `Titik<T>`. `impl Titik<f64>` untuk satu tipe saja |
| Turbofish | `::<Tipe>` untuk memberi tahu tipe saat Rust tidak bisa menebak |
| Monomorphization | Compiler membuat salinan khusus per tipe. Generic tidak membuat program lebih lambat |
| Operator = trait | `+` adalah `Add`, `-` adalah `Sub`, `*` adalah `Mul`, `[ ]` adalah `Index`, di `std::ops` |
| `impl Add for Titik` | Tulis `type Output` dan `fn add(self, lain: Titik)`. Derive `Clone, Copy` untuk struct kecil |
| `Mul<u32>` | Parameter tipe trait operator menentukan tipe di sisi **kanan** |
| `AddAssign` | Trait terpisah untuk `+=`, memakai `&mut self` dan tanpa `Output` |
| Null | Rust tidak punya `null`. Nilai yang mungkin tidak ada ditulis `Option<T>` |
| `Option<T>` | `Some(nilai)` atau `None`. `Option<i32>` bukan `i32`, harus dibuka dulu |
| Membuka Option | `match`, `if let`, `let else`, `unwrap_or`, `unwrap_or_default`, `?` |
| `unwrap`/`expect` | Panic kalau `None`. Hanya untuk test atau nilai yang pasti ada. Pilih `expect` |
| `?` pada Option | Kalau `None`, langsung `return None`. Hanya di function yang mengembalikan `Option` |
| `PartialEq` / `Eq` | `==` dan `!=`. `Eq` = jaminan tambahan, tidak dimiliki `f64` |
| `PartialOrd` / `Ord` | `<`, `>`, `<=`, `>=`. `Ord` = semua pasangan pasti bisa diurutkan, tidak dimiliki `f64` |
| Derive membandingkan | Field dari atas ke bawah. Enum: varian yang ditulis lebih dulu lebih kecil |
| `cmp` dan `Ordering` | `a.cmp(&b)` menghasilkan `Less`, `Equal`, atau `Greater`. Cocok dengan `match` |
| `max`, `min`, `clamp` | Butuh `Ord`. `f64` punya `max`/`min` sendiri |
| `sort()` | Butuh `Ord` dan `mut`. Untuk `f64`: `sort_by(\|a, b\| a.total_cmp(b))` |
| Impl manual | `fn eq(&self, lain: &T) -> bool` dan `fn partial_cmp(&self, lain: &T) -> Option<Ordering>`. Harus kompak |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Kenapa `fn terbesar<T>(daftar: &[T]) -> T` dengan `if a > b` di dalamnya ditolak compiler, padahal kamu hanya memanggilnya dengan `i32`?
2. Apa beda `impl<T> Titik<T>` dan `impl Titik<f64>`?
3. Apakah program yang memakai generic lebih lambat? Jelaskan dengan kata "monomorphization".
4. Saat menulis `impl Add for Titik`, apa gunanya `type Output = Titik;`?
5. Kenapa struct `Titik` biasanya diberi `#[derive(Clone, Copy)]` sebelum diberi `impl Add`?
6. `impl Mul<u32> for Uang` sudah ditulis. Apakah `3 * uang` bisa dipakai? Kenapa?
7. Apa bedanya `Option<i32>` dan `i32`? Kenapa Rust tidak punya `null`?
8. Sebutkan 4 cara membuka `Option` tanpa bisa panic.
9. Apa yang terjadi saat `?` dipakai pada `None`? Di function seperti apa `?` boleh dipakai?
10. Kenapa `match self.telepon` error di method `&self` kalau `telepon: Option<String>`?
11. Kenapa `f64` tidak bisa `Eq` dan `Ord`? Apa akibatnya untuk `sort()`?
12. Dengan `#[derive(PartialOrd)]`, bagaimana Rust membandingkan dua struct?

<details>
<summary>Lihat jawaban</summary>

1. Karena compiler mengecek function generic untuk **semua** kemungkinan `T`, bukan hanya `i32` yang kebetulan kamu pakai. `T` tanpa syarat bisa saja tipe yang tidak bisa dibandingkan. Solusinya: tambah syarat `T: PartialOrd`.
2. `impl<T> Titik<T>` berlaku untuk **semua** jenis `Titik` (`Titik<i32>`, `Titik<f64>`, dan lain-lain). `impl Titik<f64>` hanya berlaku untuk `Titik<f64>`, jadi method di dalamnya tidak bisa dipanggil dari `Titik<i32>`.
3. Tidak. Saat compile, Rust membuat salinan function khusus untuk setiap tipe yang dipakai (monomorphization). Saat program jalan, semuanya sudah function biasa dengan tipe konkret, jadi sama cepatnya.
4. Memberi tahu tipe **hasil** dari `Titik + Titik`. Di sini hasilnya juga `Titik`, tapi secara umum boleh tipe lain.
5. Karena `fn add(self, ...)` mengambil kepemilikan. Tanpa `Copy`, `a` dan `b` pindah ke dalam `add` dan tidak bisa dipakai lagi setelah `a + b`. Dengan `Copy`, nilainya disalin seperti angka biasa.
6. Tidak. `impl Mul<u32> for Uang` hanya untuk `Uang * u32` (Uang di kiri). Untuk `3 * uang` harus menulis `impl Mul<Uang> for u32`.
7. `i32` **pasti** berisi angka. `Option<i32>` mungkin berisi angka (`Some`), mungkin tidak (`None`), dan harus dibuka dulu sebelum dipakai. Rust tidak punya `null` supaya compiler bisa memaksa programmer menangani kasus "tidak ada", sehingga bug seperti `NullPointerException` tidak mungkin terjadi.
8. Contohnya: `match`, `if let`, `let else`, `unwrap_or(...)`, `unwrap_or_default()`, dan `?` (di function yang mengembalikan `Option`).
9. Function langsung berhenti dan mengembalikan `None` ke pemanggilnya. `?` pada `Option` hanya boleh di function yang mengembalikan `Option` (atau `Result`, Day 13).
10. Karena tanpa `&`, pola `Some(nomor)` mencoba **memindahkan** `String` keluar dari `self`, padahal `self` hanya dipinjam. Solusinya: `match &self.telepon`, sehingga `nomor` menjadi reference.
11. Karena ada `NaN` yang tidak sama dengan dirinya sendiri dan tidak bisa dibandingkan dengan angka apa pun. Akibatnya `sort()` (yang butuh `Ord`) tidak bisa dipakai untuk `f64`. Pakai `sort_by(|a, b| a.total_cmp(b))`.
12. Field demi field dari atas ke bawah. Field pertama dibandingkan dulu, kalau sama baru field kedua, dan seterusnya. Untuk enum, varian yang ditulis lebih dulu dianggap lebih kecil.

</details>

---

## 6. Challenge

### 🟡 Titik & Uang
Buat program di project `D10-Generic-Option` yang menggabungkan keempat topik hari ini: generic, operator, `Option`, dan comparing.

**Bagian A: `Titik<T>` generic**
```rust
struct Titik<T> {
    x: T,
    y: T,
}
```
- Derive `Debug, Clone, Copy, PartialEq`
- Implementasikan `Add` dan `Sub` secara **generic** (bagian 2.7), sehingga bisa dipakai untuk `Titik<i32>` maupun `Titik<f64>`

**Bagian B: `Uang`**
```rust
struct Uang {
    rupiah: u64,
}
```
- Derive `Debug, Clone, Copy, PartialEq, PartialOrd`
- Implementasikan `Add` (`Uang + Uang`) dan `Mul<u32>` (`Uang * jumlah`)
- Implementasikan `Display` (Day 9) sehingga `println!("{}", uang)` mencetak format rupiah dengan **titik pemisah ribuan**, misalnya `Rp 15.000`, `Rp 1.250.000`, `Rp 500`, `Rp 0`. Pemisah ribuan **wajib ditulis sendiri**, tanpa library tambahan
- Buat function (atau method) `kurangi(saldo: Uang, harga: Uang) -> Option<Uang>` yang mengembalikan sisa saldo, atau `None` kalau saldo tidak cukup

**Bagian C: function generic `terbesar`**
```rust
fn terbesar<T: PartialOrd>(items: &[T]) -> Option<&T>
```
- Mengembalikan reference ke elemen terbesar, atau `None` kalau slice kosong
- Harus bisa dipakai untuk `&[i32]`, `&[f64]`, dan `&[Uang]`

**Contoh output:**
```
=== Titik ===
a     = Titik { x: 3, y: 4 }
b     = Titik { x: 1, y: 2 }
a + b = Titik { x: 4, y: 6 }
a - b = Titik { x: 2, y: 2 }
c + d = Titik { x: 2.0, y: 3.75 }

=== Uang ===
Kopi           : Rp 15.000
Roti           : Rp 8.500
3 x Kopi       : Rp 45.000
Total belanja  : Rp 53.500
Saldo          : Rp 100.000
Sisa saldo     : Rp 46.500
Beli laptop    : saldo tidak cukup
Kopi > Roti?   : true

=== Terbesar ===
Nilai tertinggi: 95
Suhu tertinggi : 33.2
Harga termahal : Rp 45.000
Daftar kosong  : tidak ada data
```

**Syarat:**
- Minimal **6 unit test** di dalam `#[cfg(test)] mod tests` dengan `use super::*;`, misalnya:
  - `Titik { x: 1, y: 2 } + Titik { x: 3, y: 4 }` sama dengan `Titik { x: 4, y: 6 }`
  - `Titik` versi `f64` juga bisa dijumlahkan
  - `Uang { rupiah: 15_000 } * 3` sama dengan `Uang { rupiah: 45_000 }`
  - `format!("{}", Uang { rupiah: 1_250_000 })` sama dengan `"Rp 1.250.000"`
  - `format!("{}", Uang { rupiah: 500 })` sama dengan `"Rp 500"`
  - `kurangi` dengan saldo cukup menghasilkan `Some(...)`, dengan saldo kurang menghasilkan `None`
  - `terbesar(&[3, 9, 4])` sama dengan `Some(&9)`, dan `terbesar` pada slice kosong menghasilkan `None`
- **Tidak boleh** ada `unwrap()` di luar test. Pakai `match`, `if let`, `let else`, atau `?`
- `cargo test` lulus semua
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**

**Petunjuk:**
- Untuk `Titik<T>`, salin bentuk `impl<T: Add<Output = T>> Add for Titik<T>` dari bagian 2.7. Untuk `Sub`, ganti `Add` menjadi `Sub` dan `add` menjadi `sub`.
- Untuk pemisah ribuan, ubah angka menjadi teks dengan `self.rupiah.to_string()`, lalu bangun `String` baru karakter demi karakter. Kamu butuh posisi setiap karakter, jadi pakai `.chars().enumerate()` (seperti `cari_index` di bagian 3.4). Titik disisipkan **sebelum** karakter ke-`i` kalau `i > 0` dan sisa karakter di belakangnya (termasuk dirinya sendiri) habis dibagi 3. Contoh `"1250000"` (panjang 7): titik muncul sebelum index 1 (sisa 6) dan index 4 (sisa 3).
- Clippy mungkin menyarankan `.is_multiple_of(3)` sebagai ganti `% 3 == 0`. Ikuti saja sarannya, artinya sama.
- Di dalam `impl fmt::Display`, kamu bisa membuat `String` dulu, lalu `write!(f, "Rp {}", teks)`.
- Untuk `kurangi`, pakai `checked_sub` (bagian 3.4) dan `?` (bagian 3.9). Ingat: `?` hanya boleh di function yang mengembalikan `Option`, dan `kurangi` memang mengembalikan `Option`.
- Untuk `terbesar`, mulai dengan `let mut terbesar = items.first()?;` lalu loop seperti bagian 1.3 (versi reference). Di akhir, kembalikan `Some(terbesar)`.
- `Uang` bisa dipakai di `terbesar` karena sudah derive `PartialOrd`.
- `assert_eq!(terbesar(&[3, 9, 4]), Some(&9));` perhatikan `&9`, karena isinya reference.
- Untuk test `terbesar` dengan slice kosong, Rust perlu tahu tipenya: `let kosong: [i32; 0] = [];`.

**Bonus:**
- Implementasikan `Display` untuk `Titik<T>` (dengan syarat `T: Display`) sehingga tercetak `(3, 4)`.
- Tambahkan `Neg` untuk `Titik<T>` (syaratnya `T: Neg<Output = T>`).
- Tambahkan `AddAssign` untuk `Uang`, lalu hitung total belanja dari sebuah array harga dengan `for` dan `+=`.
- Tambahkan `impl Mul<Uang> for u32` supaya `3 * kopi` juga bisa.
- Buat function generic `terkecil` dengan pola yang sama, lalu buat function `rentang<T: PartialOrd>(items: &[T]) -> Option<(&T, &T)>` yang mengembalikan pasangan (terkecil, terbesar) memakai `?`.
- Coba ganti derive `Uang` menjadi `PartialEq, Eq, PartialOrd, Ord`, lalu urutkan array harga dengan `sort()`.

---

⬅️ **Sebelumnya: [Day 09: Module, Crate & Trait](../D09-Module-Trait/README.md)**

➡️ **Selanjutnya: [Day 11: String Manipulation, Formatting & Closure](../D11-String-Closure/README.md)**
