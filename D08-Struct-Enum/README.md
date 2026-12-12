# 🦀 Day 08: Struct, Method & Enum

> **Target hari ini:** kamu bisa membuat **tipe data sendiri**: `struct` untuk mengelompokkan data yang saling berhubungan, **method** untuk memberi "kemampuan" pada data itu, dan `enum` untuk data yang bentuknya "salah satu dari beberapa pilihan". Lalu kamu belajar `match` untuk memeriksa semua pilihan itu dengan aman, dan **type alias** untuk memberi nama yang lebih jelas pada sebuah tipe.
>
> ⏱️ Perkiraan waktu: 5–6 jam. Materinya banyak, jadi boleh dipecah menjadi 2 hari: hari pertama bagian 1 dan 2 (Struct dan Method), hari kedua bagian 3 sampai 5 (Enum, Pattern Matching, Type Alias).

> 💡 Sampai kemarin, kamu hanya memakai tipe bawaan Rust: `i32`, `f64`, `bool`, `char`, `String`, `&str`, array, dan tuple. Hari ini kamu mulai **membuat tipe sendiri**. Ini titik penting: hampir semua program nyata (termasuk backend REST API yang jadi tujuanmu) dibangun dari struct dan enum.

## Daftar Isi
1. [Struct](#1-struct)
   - [1.1 Masalah: data yang saling berhubungan](#11-masalah-data-yang-saling-berhubungan)
   - [1.2 Mendefinisikan struct](#12-mendefinisikan-struct)
   - [1.3 Membuat instance](#13-membuat-instance)
   - [1.4 Mengakses field](#14-mengakses-field)
   - [1.5 Mengubah field dengan mut](#15-mengubah-field-dengan-mut)
   - [1.6 Function pembuat struct dan field init shorthand](#16-function-pembuat-struct-dan-field-init-shorthand)
   - [1.7 Struct update syntax](#17-struct-update-syntax)
   - [1.8 Mencetak struct dengan Debug](#18-mencetak-struct-dengan-debug)
   - [1.9 Tuple struct](#19-tuple-struct)
   - [1.10 Unit-like struct](#110-unit-like-struct)
   - [1.11 Field String atau str](#111-field-string-atau-str)
   - [1.12 Struct sebagai parameter function](#112-struct-sebagai-parameter-function)
   - [1.13 Struct di dalam struct](#113-struct-di-dalam-struct)
2. [Method](#2-method)
   - [2.1 Method pertama dan self](#21-method-pertama-dan-self)
   - [2.2 Method vs function biasa](#22-method-vs-function-biasa)
   - [2.3 Method yang mengubah isi](#23-method-yang-mengubah-isi)
   - [2.4 Method yang menghabiskan struct](#24-method-yang-menghabiskan-struct)
   - [2.5 Tabel jenis self](#25-tabel-jenis-self)
   - [2.6 Associated function dan constructor new](#26-associated-function-dan-constructor-new)
   - [2.7 Getter](#27-getter)
   - [2.8 Beberapa blok impl](#28-beberapa-blok-impl)
   - [2.9 Method chaining](#29-method-chaining)
   - [2.10 Testing method](#210-testing-method)
3. [Enum](#3-enum)
   - [3.1 Membuat enum](#31-membuat-enum)
   - [3.2 Kenapa tidak pakai String saja](#32-kenapa-tidak-pakai-string-saja)
   - [3.3 Method di enum](#33-method-di-enum)
   - [3.4 Membandingkan enum dengan PartialEq](#34-membandingkan-enum-dengan-partialeq)
   - [3.5 Varian yang membawa data](#35-varian-yang-membawa-data)
   - [3.6 Enum di dalam struct](#36-enum-di-dalam-struct)
   - [3.7 Enum vs struct](#37-enum-vs-struct)
   - [3.8 Option, enum bawaan Rust](#38-option-enum-bawaan-rust)
4. [Pattern Matching](#4-pattern-matching)
   - [4.1 Match pertama](#41-match-pertama)
   - [4.2 Wajib lengkap (exhaustive)](#42-wajib-lengkap-exhaustive)
   - [4.3 Match menghasilkan nilai](#43-match-menghasilkan-nilai)
   - [4.4 Banyak pola dan range](#44-banyak-pola-dan-range)
   - [4.5 Urutan arm itu penting](#45-urutan-arm-itu-penting)
   - [4.6 Guard](#46-guard)
   - [4.7 Binding dengan @](#47-binding-dengan-)
   - [4.8 Destructuring tuple](#48-destructuring-tuple)
   - [4.9 Destructuring struct](#49-destructuring-struct)
   - [4.10 Destructuring enum](#410-destructuring-enum)
   - [4.11 Match pada teks](#411-match-pada-teks)
   - [4.12 Match pada Option dan hasil parse](#412-match-pada-option-dan-hasil-parse)
   - [4.13 If let](#413-if-let)
   - [4.14 Let else](#414-let-else)
   - [4.15 Macro matches](#415-macro-matches)
   - [4.16 Match vs if else](#416-match-vs-if-else)
5. [Type Alias](#5-type-alias)
   - [5.1 Membuat type alias](#51-membuat-type-alias)
   - [5.2 Alias bukan tipe baru](#52-alias-bukan-tipe-baru)
   - [5.3 Newtype: tipe baru yang sungguhan](#53-newtype-tipe-baru-yang-sungguhan)
   - [5.4 Alias untuk tipe yang panjang](#54-alias-untuk-tipe-yang-panjang)
   - [5.5 Alias vs newtype](#55-alias-vs-newtype)
6. [Rangkuman](#6-rangkuman)
7. [Challenge](#7-challenge)

---

## 1. Struct

### 🤔 Apa itu?
**Struct** (singkatan dari *structure*, "susunan") adalah cara membuat **tipe data sendiri** yang berisi beberapa data dengan **nama** masing-masing.

Bayangkan sebuah **formulir KTP**:
```
┌─────────────────────────────┐
│  KARTU TANDA PENDUDUK       │
│  Nama   : ______________    │
│  Umur   : ______________    │
│  Kota   : ______________    │
│  Aktif  : ______________    │
└─────────────────────────────┘
```
- **Formulir kosong** (cetakannya) menentukan **kolom apa saja** yang harus diisi. Ini adalah **definisi struct**.
- **Formulir yang sudah diisi** (misalnya KTP milik Komang) adalah **instance**: satu data nyata yang dibuat dari cetakan itu.
- Setiap kolom (Nama, Umur, ...) disebut **field**. Setiap field punya **nama** dan **tipe**.

Dari satu cetakan, kamu bisa membuat banyak KTP: punya Komang, punya Budi, punya siapa saja. Bentuknya sama, isinya berbeda.

### Istilah yang akan sering muncul
| Istilah | Arti sederhana | Di analogi KTP |
|---|---|---|
| **Struct** | Tipe data buatan sendiri yang berisi beberapa field | Desain formulir KTP |
| **Field** | Satu "kolom" data di dalam struct, punya nama dan tipe | Kolom "Nama", "Umur" |
| **Instance** | Satu nilai nyata yang dibuat dari struct | KTP milik Komang |
| **Method** | Function yang "menempel" pada struct (bagian 2) | Kemampuan, misalnya "hitung umur" |

### 1.1 Masalah: data yang saling berhubungan
Di Day 3 kamu belajar **tuple** untuk mengelompokkan beberapa nilai:
```rust
let mahasiswa = ("Komang", 21, "Denpasar", true);
println!("{} tinggal di {}", mahasiswa.0, mahasiswa.2);
```
Ini jalan, tapi coba jawab cepat: `mahasiswa.3` itu apa? Umur? Status aktif? Kamu harus melihat ke atas dulu untuk tahu. Semakin banyak isinya, semakin membingungkan.

| Masalah tuple | Akibatnya |
|---|---|
| Isinya tidak punya nama, hanya nomor `.0`, `.1`, `.2` | Sulit dibaca, mudah salah nomor |
| Tidak ada "nama tipe" yang jelas | Tuple `(&str, i32)` untuk mahasiswa dan untuk produk terlihat sama |
| Menukar urutan tidak ketahuan | Kalau tidak sengaja menulis `(21, "Komang", ...)`, tipenya jadi berbeda dan error-nya membingungkan |

Struct menyelesaikan semuanya: **setiap isi punya nama**, dan **tipenya punya nama**.

### 1.2 Mendefinisikan struct
```rust
struct Mahasiswa {
    nama: String,
    umur: u32,
    kota: String,
    aktif: bool,
}
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `struct` | Kata kunci: "aku mau membuat tipe baru" |
| `Mahasiswa` | Nama tipe barunya |
| `{ ... }` | Daftar field |
| `nama: String,` | Field bernama `nama` dengan tipe `String`. Polanya `nama_field: Tipe,` |
| `,` di field terakhir | Boleh ada, dan **disarankan** (`cargo fmt` akan menambahkannya) |

Definisi struct ditulis **di luar** `fn main()`, biasanya di bagian atas file.

### Aturan nama
| Yang diberi nama | Gaya | Contoh |
|---|---|---|
| Nama struct | **PascalCase**: setiap kata diawali huruf besar, tanpa `_` | `Mahasiswa`, `PersegiPanjang`, `AkunBank` |
| Nama field | **snake_case**, sama seperti variabel | `nama`, `tahun_lahir`, `jari_jari` |

> 💡 Ingat di Day 6 ada catatan "huruf besar di awal dipakai untuk hal lain (Day 8)"? Inilah maksudnya: nama **tipe** (struct, enum) memakai PascalCase, sedangkan function dan variabel memakai snake_case. Kalau kamu menulis `struct mahasiswa`, compiler akan memberi warning `type mahasiswa should have an upper camel case name`.

### 1.3 Membuat instance
Definisi struct hanyalah cetakan. Untuk membuat data nyatanya, tulis nama struct lalu isi **semua** field-nya:
```rust
struct Mahasiswa {
    nama: String,
    umur: u32,
    kota: String,
    aktif: bool,
}

fn main() {
    let komang = Mahasiswa {
        nama: String::from("Komang"),
        umur: 21,
        kota: String::from("Denpasar"),
        aktif: true,
    };

    println!("Nama  : {}", komang.nama);
    println!("Umur  : {}", komang.umur);
    println!("Kota  : {}", komang.kota);
    println!("Aktif : {}", komang.aktif);
}
```
Output:
```
Nama  : Komang
Umur  : 21
Kota  : Denpasar
Aktif : true
```

Perhatikan bedanya dengan definisi:
| | Definisi struct | Membuat instance |
|---|---|---|
| Ditulis | `nama: String,` (nama field + **tipe**) | `nama: String::from("Komang"),` (nama field + **nilai**) |
| Letak | Di luar function | Di dalam function, biasanya dengan `let` |
| Jumlah | Sekali saja | Boleh berkali-kali |

### Urutan field boleh berbeda
Karena setiap field punya nama, urutan saat membuat instance **tidak harus sama** dengan definisinya:
```rust
struct Mahasiswa {
    nama: String,
    umur: u32,
    kota: String,
    aktif: bool,
}

fn main() {
    let komang = Mahasiswa {
        nama: String::from("Komang"),
        umur: 21,
        kota: String::from("Denpasar"),
        aktif: true,
    };

    // urutan field boleh berbeda dari definisi
    let budi = Mahasiswa {
        kota: String::from("Singaraja"),
        aktif: false,
        nama: String::from("Budi"),
        umur: 23,
    };

    println!(
        "{} ({}) dari {}, aktif: {}",
        komang.nama, komang.umur, komang.kota, komang.aktif
    );
    println!(
        "{} ({}) dari {}, aktif: {}",
        budi.nama, budi.umur, budi.kota, budi.aktif
    );

    let total_umur = komang.umur + budi.umur;
    println!("Total umur: {total_umur}");
}
```
Output:
```
Komang (21) dari Denpasar, aktif: true
Budi (23) dari Singaraja, aktif: false
Total umur: 44
```

> 💡 `println!` yang panjang dipecah menjadi beberapa baris seperti di atas. Itu hasil `cargo fmt`, bukan aturan khusus. Isinya sama saja dengan menulisnya dalam satu baris.

### Semua field wajib diisi
Rust tidak punya "kolom kosong". Kalau ada field yang lupa diisi:
```rust
struct Mahasiswa {
    nama: String,
    umur: u32,
    kota: String,
    aktif: bool,
}

fn main() {
    let komang = Mahasiswa {
        nama: String::from("Komang"),
        umur: 21,
    };
    println!("{}", komang.nama);
}
```
Compiler langsung menolak:
```
error[E0063]: missing fields `aktif` and `kota` in initializer of `Mahasiswa`
 --> src/main.rs:9:18
  |
9 |     let komang = Mahasiswa {
  |                  ^^^^^^^^^ missing `aktif` and `kota`
```
Artinya: "field `aktif` dan `kota` belum diisi". Ini bagus: tidak mungkin ada data mahasiswa yang setengah jadi.

### 1.4 Mengakses field
Untuk membaca isi field, pakai **titik**: `instance.nama_field`. Kamu sudah melihatnya di atas: `komang.nama`, `komang.umur`.

Field bisa dipakai seperti variabel biasa: dicetak, dihitung, dibandingkan.
```rust
let total_umur = komang.umur + budi.umur;
if komang.aktif {
    println!("{} masih aktif", komang.nama);
}
```

### Jebakan: field di dalam kurung kurawal `{}`
Sejak Day 6 kamu terbiasa menulis `println!("{nama}")`. Tapi ini **tidak bisa** untuk field:
```rust
struct Mahasiswa {
    nama: String,
    umur: u32,
}

fn main() {
    let komang = Mahasiswa {
        nama: String::from("Komang"),
        umur: 21,
    };
    println!("{komang.nama} berumur {}", komang.umur);
}
```
Error:
```
error: invalid format string: field access isn't supported
  --> src/main.rs:11:16
   |
11 |     println!("{komang.nama} berumur {}", komang.umur);
   |                ^^^^^^^^^^^ not supported in format string
   |
   = note: consider moving this expression to a local variable and then using the local here instead
```
Di dalam `{}` hanya boleh **nama variabel polos**. Ada dua cara memperbaikinya:
```rust
println!("{} berumur {}", komang.nama, komang.umur); // cara 1: {} kosong + argumen

let nama = &komang.nama; // cara 2: simpan ke variabel dulu
println!("{nama} berumur {}", komang.umur);
```

### Salah ketik nama field
```rust
struct Mahasiswa {
    nama: String,
    umur: u32,
}

fn main() {
    let komang = Mahasiswa {
        nama: String::from("Komang"),
        umur: 21,
    };
    println!("{}", komang.alamat);
}
```
```
error[E0609]: no field `alamat` on type `Mahasiswa`
  --> src/main.rs:11:27
   |
11 |     println!("{}", komang.alamat);
   |                           ^^^^^^ unknown field
   |
   = note: available fields are: `nama`, `umur`
```
Compiler bahkan memberi tahu field apa saja yang tersedia.

### 1.5 Mengubah field dengan mut
Seperti variabel biasa, instance struct **tidak bisa diubah** kecuali dibuat dengan `let mut`:
```rust
struct Mahasiswa {
    nama: String,
    umur: u32,
}

fn main() {
    let komang = Mahasiswa {
        nama: String::from("Komang"),
        umur: 21,
    };
    komang.umur = 22;
    println!("{} {}", komang.nama, komang.umur);
}
```
Error:
```
error[E0594]: cannot assign to `komang.umur`, as `komang` is not declared as mutable
  --> src/main.rs:11:5
   |
11 |     komang.umur = 22;
   |     ^^^^^^^^^^^^^^^^ cannot assign
   |
help: consider changing this to be mutable
   |
 7 |     let mut komang = Mahasiswa {
   |         +++
```

Perbaikannya, tambahkan `mut`:
```rust
struct Mahasiswa {
    nama: String,
    umur: u32,
    kota: String,
}

fn main() {
    let mut komang = Mahasiswa {
        nama: String::from("Komang"),
        umur: 21,
        kota: String::from("Denpasar"),
    };
    println!(
        "Sebelum: {}, {} tahun, {}",
        komang.nama, komang.umur, komang.kota
    );

    komang.umur += 1;
    komang.kota = String::from("Singaraja");
    komang.nama.push_str(" Apriana");

    println!(
        "Sesudah: {}, {} tahun, {}",
        komang.nama, komang.umur, komang.kota
    );
}
```
Output:
```
Sebelum: Komang, 21 tahun, Denpasar
Sesudah: Komang Apriana, 22 tahun, Singaraja
```

> 💡 `mut` berlaku untuk **seluruh** instance. Rust tidak mengizinkan hanya sebagian field yang `mut`. Kalau `komang` adalah `mut`, semua field-nya boleh diubah. Kalau tidak, tidak ada satu pun yang boleh diubah.

### 1.6 Function pembuat struct dan field init shorthand
Membuat instance satu per satu itu panjang. Biasanya kita membuat **function** yang mengembalikan struct:
```rust
struct Mahasiswa {
    nama: String,
    umur: u32,
    kota: String,
    aktif: bool,
}

fn buat_mahasiswa(nama: String, umur: u32) -> Mahasiswa {
    Mahasiswa {
        nama,
        umur,
        kota: String::from("Denpasar"),
        aktif: true,
    }
}

fn main() {
    let komang = buat_mahasiswa(String::from("Komang"), 21);
    let budi = buat_mahasiswa(String::from("Budi"), 23);

    println!(
        "{} ({}) dari {}, aktif: {}",
        komang.nama, komang.umur, komang.kota, komang.aktif
    );
    println!(
        "{} ({}) dari {}, aktif: {}",
        budi.nama, budi.umur, budi.kota, budi.aktif
    );
}
```
Output:
```
Komang (21) dari Denpasar, aktif: true
Budi (23) dari Denpasar, aktif: true
```

Perhatikan bagian ini:
```rust
Mahasiswa {
    nama,
    umur,
    ...
}
```
Seharusnya ditulis `nama: nama, umur: umur,`. Tapi karena **nama parameter sama persis dengan nama field**, Rust mengizinkan cara singkat: cukup tulis `nama,`. Ini disebut **field init shorthand** (singkatan saat mengisi field).

| Cara panjang | Cara singkat (shorthand) | Syarat |
|---|---|---|
| `nama: nama,` | `nama,` | Ada variabel yang namanya **sama persis** dengan field |
| `kota: String::from("Denpasar"),` | Tidak bisa disingkat | Nilainya bukan variabel bernama `kota` |

> 💡 `cargo clippy` akan menyarankan cara singkat kalau kamu menulis `nama: nama`. Jadi biasakan memakai shorthand.

Ingat juga dari Day 6: struct ditulis di baris terakhir **tanpa `;`**, karena itulah nilai yang dikembalikan function.

### 1.7 Struct update syntax
Kadang kamu ingin membuat instance baru yang **hampir sama** dengan instance lain, hanya beberapa field yang berbeda. Daripada menyalin semua field satu per satu, pakai `..`:
```rust
struct Mahasiswa {
    nama: String,
    umur: u32,
    kota: String,
    aktif: bool,
}

fn main() {
    let komang = Mahasiswa {
        nama: String::from("Komang"),
        umur: 21,
        kota: String::from("Denpasar"),
        aktif: true,
    };

    let budi = Mahasiswa {
        nama: String::from("Budi"),
        ..komang
    };

    println!(
        "{} ({}) dari {}, aktif: {}",
        budi.nama, budi.umur, budi.kota, budi.aktif
    );
}
```
Output:
```
Budi (21) dari Denpasar, aktif: true
```
`..komang` artinya: "field yang belum kamu tulis, **ambil dari `komang`**". Jadi `budi` mendapat `nama` baru, sedangkan `umur`, `kota`, dan `aktif` diambil dari `komang`. Aturannya: `..` harus ditulis **paling akhir**.

### ⚠️ Jebakan: `..` bisa memindahkan (move) field String
Ingat Day 6: `String` **berpindah pemilik** (move) saat di-assign, sedangkan angka dan `bool` **disalin** (copy). Hal yang sama terjadi di sini, **per field**:
- `umur` (`u32`) dan `aktif` (`bool`) **disalin** ke `budi`. `komang` tetap punya.
- `kota` (`String`) **dipindahkan** ke `budi`. `komang.kota` sekarang kosong.

Coba pakai `komang.kota` setelahnya:
```rust
println!("{} tinggal di {}", komang.nama, komang.kota);
```
```
error[E0382]: borrow of moved value: `komang.kota`
  --> src/main.rs:25:47
   |
16 |       let budi = Mahasiswa {
   |  ________________-
17 | |         nama: String::from("Budi"),
18 | |         ..komang
19 | |     };
   | |_____- value moved here
...
25 |       println!("{} tinggal di {}", komang.nama, komang.kota);
   |                                                 ^^^^^^^^^^^ value borrowed here after move
   |
   = note: move occurs because `komang.kota` has type `String`, which does not implement the `Copy` trait
```
Pesannya sama dengan Day 6: "`komang.kota` sudah dipindahkan di `..komang`".

Yang menarik: `komang.nama` dan `komang.umur` **masih bisa dipakai**, karena `nama` tidak diambil (`budi` punya `nama` sendiri) dan `umur` hanya disalin:
```rust
println!("{} berumur {}", komang.nama, komang.umur); // aman
```
Output:
```
Komang berumur 21
```
Yang tidak bisa adalah memakai `komang.kota`, atau memakai `komang` **secara utuh** (misalnya mengirim `komang` ke function), karena sebagian isinya sudah pindah.

Kalau kamu tetap butuh `komang` utuh, salin dulu field String-nya dengan `.clone()`:
```rust
let budi = Mahasiswa {
    nama: String::from("Budi"),
    kota: komang.kota.clone(), // salin kota-nya
    ..komang                   // sisanya (umur, aktif) disalin otomatis
};
```
Sekarang `..komang` hanya mengambil `umur` dan `aktif`, yang keduanya tipe Copy. `komang` tetap utuh.

| Field yang diambil oleh `..` | Tipe | Yang terjadi pada instance lama |
|---|---|---|
| `umur`, `aktif` | `u32`, `bool` (Copy) | Disalin. Instance lama tetap bisa memakainya |
| `kota` | `String` | Dipindah. Instance lama tidak bisa memakai field itu lagi |

### 1.8 Mencetak struct dengan Debug
Bagaimana kalau ingin mencetak seluruh struct sekaligus? Coba `{}`:
```rust
println!("{}", komang);
```
```
error[E0277]: `Mahasiswa` doesn't implement `std::fmt::Display`
  --> src/main.rs:12:20
   |
12 |     println!("{}", komang);
   |               --   ^^^^^^ `Mahasiswa` cannot be formatted with the default formatter
   |               |
   |               required by this formatting parameter
   |
help: the trait `std::fmt::Display` is not implemented for `Mahasiswa`
  --> src/main.rs:2:1
   |
 2 | struct Mahasiswa {
   | ^^^^^^^^^^^^^^^^
   = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
```
Rust tidak tahu bagaimana kamu ingin struct-mu ditampilkan "dengan cantik" untuk pengguna. Tapi compiler menyarankan `{:?}`. Coba:
```rust
println!("{:?}", komang);
```
```
error[E0277]: `Mahasiswa` doesn't implement `Debug`
  --> src/main.rs:11:22
   |
11 |     println!("{:?}", komang);
   |               ----   ^^^^^^ `Mahasiswa` cannot be formatted using `{:?}` because it doesn't implement `Debug`
   |               |
   |               required by this formatting parameter
   |
   = help: the trait `Debug` is not implemented for `Mahasiswa`
help: consider annotating `Mahasiswa` with `#[derive(Debug)]`
   |
 1 + #[derive(Debug)]
 2 | struct Mahasiswa {
   |
```
Masih error, tapi petunjuknya jelas: tambahkan `#[derive(Debug)]` di atas struct.

```rust
#[derive(Debug)]
struct Mahasiswa {
    nama: String,
    umur: u32,
    kota: String,
    aktif: bool,
}

fn main() {
    let komang = Mahasiswa {
        nama: String::from("Komang"),
        umur: 21,
        kota: String::from("Denpasar"),
        aktif: true,
    };

    println!("{:?}", komang);
    println!("{komang:?}");
    println!("{:#?}", komang);
}
```
Output:
```
Mahasiswa { nama: "Komang", umur: 21, kota: "Denpasar", aktif: true }
Mahasiswa { nama: "Komang", umur: 21, kota: "Denpasar", aktif: true }
Mahasiswa {
    nama: "Komang",
    umur: 21,
    kota: "Denpasar",
    aktif: true,
}
```

| Kode | Arti |
|---|---|
| `#[derive(Debug)]` | **Label otomatis**: "Rust, tolong buatkan sendiri cara mencetak struct ini untuk keperluan debug". Tanpa label ini, `{:?}` tidak bisa dipakai. Cara kerjanya (namanya *trait*) dibahas di Day 9 |
| `{:?}` | Cetak versi **debug**, dalam satu baris |
| `{komang:?}` | Sama dengan `{:?}`, tapi nama variabel ditulis di dalam kurung kurawal |
| `{:#?}` | Cetak versi debug yang **rapi** (*pretty print*), satu field per baris. Enak untuk struct besar |

> 💡 **Debug** artinya untuk programmer, bukan untuk pengguna aplikasi. Lihat tanda kutip di `"Komang"`: itu menunjukkan bahwa nilainya teks. Untuk tampilan ke pengguna, tetap susun sendiri dengan `println!("{} ...", komang.nama)`.

### Warning: field is never read
Kalau kamu menjalankan contoh di atas, kemungkinan muncul warning ini:
```
warning: fields `nama`, `umur`, `kota`, and `aktif` are never read
 --> src/main.rs:3:5
  |
2 | struct Mahasiswa {
  |        --------- fields in this struct
3 |     nama: String,
  |     ^^^^
...
  = note: `Mahasiswa` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
```
Artinya: "kamu membuat field-field ini, tapi tidak pernah **membacanya** (dengan `komang.nama` dan sejenisnya)". Mencetak dengan `{:?}` sengaja **tidak dihitung** sebagai membaca. Ini hanya warning, program tetap jalan. Di program nyata, field biasanya memang dibaca di suatu tempat, sehingga warning ini hilang sendiri.

> 💡 Mulai hari ini, biasakan menambahkan `#[derive(Debug)]` di atas setiap struct dan enum yang kamu buat. Sangat membantu saat mencari bug.

### 1.9 Tuple struct
Kadang nama field terasa berlebihan, misalnya untuk warna RGB atau koordinat. Untuk itu ada **tuple struct**: struct yang isinya **tanpa nama field**, seperti tuple, tapi **tipenya punya nama**.
```rust
#[derive(Debug)]
struct Warna(u8, u8, u8);

#[derive(Debug)]
struct Titik(i32, i32);

fn main() {
    let merah = Warna(255, 0, 0);
    let mut posisi = Titik(3, 4);

    println!("Merah: R={} G={} B={}", merah.0, merah.1, merah.2);

    posisi.0 += 10;
    println!("Posisi: x={} y={}", posisi.0, posisi.1);

    println!("{:?}", merah);
    println!("{:?}", posisi);

    // membongkar tuple struct (destructuring)
    let Titik(x, y) = posisi;
    println!("x = {x}, y = {y}");
}
```
Output:
```
Merah: R=255 G=0 B=0
Posisi: x=13 y=4
Warna(255, 0, 0)
Titik(13, 4)
x = 13, y = 4
```
| | Struct biasa | Tuple struct | Tuple biasa |
|---|---|---|---|
| Contoh | `struct Titik { x: i32, y: i32 }` | `struct Titik(i32, i32);` | `(i32, i32)` |
| Akses isi | `t.x`, `t.y` | `t.0`, `t.1` | `t.0`, `t.1` |
| Punya nama tipe? | ✅ | ✅ | ❌ |
| Cocok untuk | Data dengan banyak field | 1 sampai 3 isi yang maknanya sudah jelas dari nama tipenya | Data sementara, misalnya hasil function |

Perhatikan `;` di akhir definisi tuple struct. Struct biasa tidak pakai `;` karena diakhiri `}`.

### Isi sama, tipe tetap berbeda
Dua tuple struct dengan isi yang sama persis tetap dianggap **tipe yang berbeda**:
```rust
struct Titik(i32, i32);
struct Ukuran(i32, i32);

fn cetak_titik(t: Titik) {
    println!("Titik ({}, {})", t.0, t.1);
}

fn main() {
    let layar = Ukuran(1920, 1080);
    cetak_titik(layar);
}
```
```
error[E0308]: mismatched types
  --> src/main.rs:10:17
   |
10 |     cetak_titik(layar);
   |     ----------- ^^^^^ expected `Titik`, found `Ukuran`
   |     |
   |     arguments to this function are incorrect
```
Ini justru fitur: compiler mencegahmu tertukar antara "posisi" dan "ukuran", walaupun keduanya berisi dua angka. Ide ini akan dipakai lagi di bagian 5 (newtype).

### 1.10 Unit-like struct
Ada juga struct yang **tidak punya field sama sekali**:
```rust
#[derive(Debug)]
struct Kosong;

fn main() {
    let k = Kosong;
    println!("{:?}", k);
}
```
Output:
```
Kosong
```
Namanya **unit-like struct**, karena mirip `()` (unit) dari Day 6: tidak berisi apa-apa. Untuk apa struct kosong? Saat ini memang belum terasa gunanya. Nanti di Day 9 (Trait), kamu akan melihat struct kosong dipakai sebagai "penanda" yang punya kemampuan (method) tanpa perlu menyimpan data. Untuk sekarang, cukup tahu bentuknya ada.

| Jenis struct | Bentuk | Contoh |
|---|---|---|
| Struct biasa (*named fields*) | `struct A { x: i32 }` | `Mahasiswa`, `Rekening` |
| Tuple struct | `struct A(i32);` | `Warna(255, 0, 0)` |
| Unit-like struct | `struct A;` | `Kosong` |

### 1.11 Field String atau str
Kemarin (Day 7) kamu belajar bahwa `&str` itu **pinjaman** teks. Bagaimana kalau field struct memakai `&str`?
```rust
struct Mahasiswa {
    nama: &str,
    umur: u32,
}
```
```
error[E0106]: missing lifetime specifier
 --> src/main.rs:2:11
  |
2 |     nama: &str,
  |           ^ expected named lifetime parameter
  |
help: consider introducing a named lifetime parameter
  |
1 ~ struct Mahasiswa<'a> {
2 ~     nama: &'a str,
  |
```
Kenapa error? Ingat analogi Day 7: `&str` adalah **meminjam** teks milik orang lain. Kalau struct menyimpan pinjaman, Rust perlu tahu: "pinjaman ini berlaku sampai kapan? Bagaimana kalau pemilik aslinya sudah dibuang, padahal struct masih menyimpan pinjamannya?". Jawaban atas pertanyaan itu ditulis dengan **lifetime** (`'a`), materi Day 13.

Untuk sekarang, aturannya sederhana:

| Field | Artinya | Rekomendasi |
|---|---|---|
| `nama: String` | Struct **memiliki** teksnya sendiri | ✅ Pakai ini |
| `nama: &str` | Struct hanya **meminjam** teks dari tempat lain | ❌ Butuh lifetime (Day 13). Hindari dulu |

> 💡 Struct sebaiknya **memiliki** datanya. Analogi: KTP sebaiknya mencetak nama langsung di kartunya, bukan menulis "lihat nama di buku catatan Pak RT". Kalau buku catatannya hilang, KTP-nya jadi tidak berguna.

Di **parameter function**, `&str` tetap bagus dipakai (seperti Day 7). Di **field struct**, pakai `String`. Untuk mengubah `&str` menjadi `String`, pakai `.to_string()` atau `String::from(...)`.

### 1.12 Struct sebagai parameter function
Aturan ownership dari Day 6 dan borrowing dari Day 7 berlaku **persis sama** untuk struct. Struct yang berisi `String` akan **berpindah** kalau dikirim langsung ke function:
```rust
struct Mahasiswa {
    nama: String,
    umur: u32,
}

fn perkenalan(m: Mahasiswa) {
    println!("Halo, saya {}, umur {} tahun.", m.nama, m.umur);
}

fn main() {
    let komang = Mahasiswa {
        nama: String::from("Komang"),
        umur: 21,
    };

    perkenalan(komang);
    perkenalan(komang);
}
```
```
error[E0382]: use of moved value: `komang`
  --> src/main.rs:17:16
   |
11 |     let komang = Mahasiswa {
   |         ------ move occurs because `komang` has type `Mahasiswa`, which does not implement the `Copy` trait
...
16 |     perkenalan(komang);
   |                ------ value moved here
17 |     perkenalan(komang);
   |                ^^^^^^ value used here after move
   |
note: consider changing this parameter type in function `perkenalan` to borrow instead if owning the value isn't necessary
  --> src/main.rs:6:18
   |
 6 | fn perkenalan(m: Mahasiswa) {
   |    ----------    ^^^^^^^^^ this parameter takes ownership of the value
   |    |
   |    in this function
```
Compiler kembali menyarankan: "kalau tidak perlu memiliki, **pinjam** saja". Jadi pakai `&Mahasiswa` untuk melihat, dan `&mut Mahasiswa` untuk mengubah:
```rust
#[derive(Debug)]
struct Mahasiswa {
    nama: String,
    umur: u32,
}

// hanya melihat: pinjam dengan &
fn perkenalan(m: &Mahasiswa) {
    println!("Halo, saya {}, umur {} tahun.", m.nama, m.umur);
}

// mengubah: pinjam dengan &mut
fn ulang_tahun(m: &mut Mahasiswa) {
    m.umur += 1;
    println!("Selamat ulang tahun, {}! 🎂", m.nama);
}

fn main() {
    let mut komang = Mahasiswa {
        nama: String::from("Komang"),
        umur: 21,
    };

    perkenalan(&komang);
    ulang_tahun(&mut komang);
    perkenalan(&komang);

    println!("{:?}", komang); // komang masih milik main
}
```
Output:
```
Halo, saya Komang, umur 21 tahun.
Selamat ulang tahun, Komang! 🎂
Halo, saya Komang, umur 22 tahun.
Mahasiswa { nama: "Komang", umur: 22 }
```
Perhatikan: di dalam `perkenalan`, kita menulis `m.nama`, **bukan** `(*m).nama`. Saat mengakses field lewat reference, Rust otomatis "membuka" reference-nya untukmu.

| Parameter | Artinya | Pemanggil setelahnya |
|---|---|---|
| `m: Mahasiswa` | Function **mengambil** struct-nya (move) | Tidak bisa memakai struct itu lagi |
| `m: &Mahasiswa` | Function **meminjam untuk melihat** | Masih bisa memakai struct-nya |
| `m: &mut Mahasiswa` | Function **meminjam untuk mengubah** | Masih bisa memakai struct-nya, dengan isi yang sudah berubah |

### 1.13 Struct di dalam struct
Field sebuah struct boleh bertipe struct lain. Seperti formulir yang di dalamnya ada bagian "Alamat" dengan kolom-kolomnya sendiri:
```rust
#[derive(Debug)]
struct Alamat {
    jalan: String,
    kota: String,
}

#[derive(Debug)]
struct Mahasiswa {
    nama: String,
    alamat: Alamat,
}

fn main() {
    let komang = Mahasiswa {
        nama: String::from("Komang"),
        alamat: Alamat {
            jalan: String::from("Jl. Gatot Subroto 10"),
            kota: String::from("Denpasar"),
        },
    };

    println!(
        "{} tinggal di {}, {}",
        komang.nama, komang.alamat.jalan, komang.alamat.kota
    );
    println!("{:#?}", komang);
}
```
Output:
```
Komang tinggal di Jl. Gatot Subroto 10, Denpasar
Mahasiswa {
    nama: "Komang",
    alamat: Alamat {
        jalan: "Jl. Gatot Subroto 10",
        kota: "Denpasar",
    },
}
```
Titik bisa disambung: `komang.alamat.kota` artinya "field `kota` dari field `alamat` milik `komang`". Perhatikan juga: **kedua** struct perlu `#[derive(Debug)]` supaya `{:#?}` bisa mencetak semuanya.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| Ada field yang tidak diisi saat membuat instance | `E0063 missing fields ... in initializer` | Isi semua field |
| `komang.alamat` padahal tidak ada field `alamat` | `E0609 no field alamat on type Mahasiswa` | Cek ejaan. Lihat daftar di `note: available fields are` |
| `println!("{komang.nama}")` | `invalid format string: field access isn't supported` | `println!("{}", komang.nama)` |
| `komang.umur = 22;` tanpa `let mut` | `E0594 cannot assign to komang.umur, as komang is not declared as mutable` | `let mut komang = ...` |
| `println!("{:?}", komang)` tanpa derive | `E0277 Mahasiswa doesn't implement Debug` | Tambahkan `#[derive(Debug)]` di atas struct |
| `println!("{}", komang)` | `E0277 Mahasiswa doesn't implement std::fmt::Display` | Pakai `{:?}` atau cetak field-nya satu per satu |
| Memakai field String setelah `..komang` | `E0382 borrow of moved value: komang.kota` | Isi field itu sendiri, atau `.clone()` |
| Field bertipe `&str` | `E0106 missing lifetime specifier` | Pakai `String` |
| Mengirim struct ke function dua kali | `E0382 use of moved value` | Parameter `&Struct` atau `&mut Struct` |
| `struct mahasiswa { ... }` | Warning `should have an upper camel case name` | `struct Mahasiswa` |

### ✍️ Latihan mini
1. Buat struct `Buku` dengan field `judul: String`, `penulis: String`, `halaman: u32`, `tersedia: bool`. Buat 2 instance dan cetak masing-masing dengan `{:#?}`.
2. Buat function `buat_buku(judul: String, penulis: String) -> Buku` yang memakai **field init shorthand**, dengan `halaman` default `100` dan `tersedia` default `true`.
3. Buat instance `Buku` dengan `let mut`, lalu ubah `tersedia` menjadi `false` dan tambahkan `50` ke `halaman`.
4. Pakai struct update syntax untuk membuat buku kedua dari buku pertama, hanya `judul`-nya yang berbeda. Lalu coba cetak `buku1.penulis`. Error? Kenapa? Perbaiki dengan `.clone()`.
5. Buat tuple struct `Suhu(f64)`. Buat function `ke_fahrenheit(s: &Suhu) -> f64` (rumus: `s.0 * 9.0 / 5.0 + 32.0`).
6. Buat function `cetak_buku(b: &Buku)` dan `pinjam_buku(b: &mut Buku)` (mengubah `tersedia` menjadi `false`). Panggil keduanya dari `main`.

---

## 2. Method

### 🤔 Apa itu?
**Method** adalah function yang **menempel** pada sebuah tipe (struct atau enum). Method dipanggil dengan **titik** setelah nilainya: `nilai.nama_method()`.

Sebenarnya kamu sudah sering memakai method sejak Day 4:
```rust
let teks = String::from("  Halo  ");
teks.trim();          // method milik String
teks.len();           // method milik String
teks.to_uppercase();  // method milik String
```
Hari ini kamu akan **membuat method sendiri** untuk struct buatanmu.

Analogi: struct adalah **data** sebuah benda, method adalah **kemampuan** benda itu. Sebuah **HP** punya data (merek, sisa baterai, pulsa) dan punya kemampuan (menelepon, mengisi daya, mengecek pulsa). Kamu tidak menulis "fungsi_telepon(hp_saya)", kamu cukup bilang "hp_saya, telepon!", alias `hp_saya.telepon()`.

| | Function biasa (Day 6) | Method (hari ini) |
|---|---|---|
| Ditulis di | Di luar mana pun | Di dalam blok `impl NamaTipe { ... }` |
| Parameter pertama | Bebas | Selalu `self` dalam salah satu bentuknya |
| Cara memanggil | `luas(&roda)` | `roda.luas()` |
| Kelebihan | Sederhana | Kode lebih rapi, semua kemampuan sebuah tipe terkumpul di satu tempat |

### 2.1 Method pertama dan self
```rust
use std::f64::consts::PI;

struct Lingkaran {
    jari_jari: f64,
}

impl Lingkaran {
    fn luas(&self) -> f64 {
        PI * self.jari_jari * self.jari_jari
    }

    fn keliling(&self) -> f64 {
        2.0 * PI * self.jari_jari
    }
}

fn main() {
    let roda = Lingkaran { jari_jari: 7.0 };
    let koin = Lingkaran { jari_jari: 1.5 };

    println!(
        "Roda: luas {:.2}, keliling {:.2}",
        roda.luas(),
        roda.keliling()
    );
    println!(
        "Koin: luas {:.2}, keliling {:.2}",
        koin.luas(),
        koin.keliling()
    );
}
```
Output:
```
Roda: luas 153.94, keliling 43.98
Koin: luas 7.07, keliling 9.42
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `use std::f64::consts::PI;` | Mengambil konstanta `PI` (3.14159...) yang sudah disediakan Rust. Lebih tepat daripada menulis `3.14` sendiri. Kalau kamu menulis `3.14`, `cargo clippy` bahkan menganggapnya **error** |
| `impl Lingkaran { ... }` | **impl** = *implementation*. "Ini daftar kemampuan milik `Lingkaran`". Semua method ditulis di dalamnya |
| `fn luas(&self) -> f64` | Method bernama `luas`, mengembalikan `f64` |
| `&self` | "Instance yang sedang dipakai", dipinjam untuk **dilihat**. Kalau dipanggil `roda.luas()`, maka `self` adalah `roda`. Kalau `koin.luas()`, maka `self` adalah `koin` |
| `self.jari_jari` | Field `jari_jari` milik instance tersebut |
| `roda.luas()` | Memanggil method. Tidak perlu mengirim `roda` sebagai argumen, karena `roda` sudah ada di depan titik |
| `{:.2}` | Cetak dengan 2 angka di belakang koma (Day 2) |

Kata **`self`** artinya "diriku sendiri". Di dalam method, `self` adalah instance yang ada di **depan titik** saat method dipanggil. Analogi: kalau kamu menyuruh Komang "sebutkan umur**mu**", kata "mu" di sini adalah Komang. Kalau kamu menyuruh Budi hal yang sama, "mu" adalah Budi. Perintahnya sama, `self`-nya berbeda.

### Lupa menulis self
Field **tidak bisa** diakses langsung dengan namanya di dalam method. Harus lewat `self`. Contohnya pada struct `Rekening` (field `pemilik` dan `saldo`, dibahas lengkap di bagian 2.3):
```rust
impl Rekening {
    fn info(&self) -> String {
        format!("{}: Rp{}", pemilik, saldo)
    }
}
```
```
error[E0425]: cannot find value `pemilik` in this scope
 --> src/main.rs:8:29
  |
8 |         format!("{}: Rp{}", pemilik, saldo)
  |                             ^^^^^^^
  |
help: you might have meant to use the available field
  |
8 |         format!("{}: Rp{}", self.pemilik, saldo)
  |                             +++++
```
Compiler langsung menyarankan `self.pemilik`.

### 2.2 Method vs function biasa
Supaya kelihatan bedanya, ini perhitungan yang sama dengan function biasa dan dengan method:
```rust
use std::f64::consts::PI;

struct Lingkaran {
    jari_jari: f64,
}

// Cara lama: function biasa
fn luas_lingkaran(l: &Lingkaran) -> f64 {
    PI * l.jari_jari * l.jari_jari
}

// Cara baru: method
impl Lingkaran {
    fn luas(&self) -> f64 {
        PI * self.jari_jari * self.jari_jari
    }
}

fn main() {
    let roda = Lingkaran { jari_jari: 7.0 };

    println!("{:.2}", luas_lingkaran(&roda)); // function
    println!("{:.2}", roda.luas()); // method (cara yang biasa dipakai)
    println!("{:.2}", Lingkaran::luas(&roda)); // method, ditulis lengkap
}
```
Output:
```
153.94
153.94
153.94
```
Hasilnya sama. Yang menarik adalah baris ketiga: `Lingkaran::luas(&roda)`. Ini menunjukkan rahasia method: **method sebenarnya function biasa** yang parameter pertamanya `self`. Saat kamu menulis `roda.luas()`, Rust otomatis mengubahnya menjadi `Lingkaran::luas(&roda)`. Rust juga otomatis menambahkan `&` (atau `&mut`) sesuai kebutuhan method. Karena itu kamu tidak perlu menulis `(&roda).luas()`.

| Penulisan | Kapan dipakai |
|---|---|
| `roda.luas()` | Hampir selalu. Paling mudah dibaca |
| `Lingkaran::luas(&roda)` | Jarang. Berguna untuk memahami cara kerja method |

### 2.3 Method yang mengubah isi
`&self` hanya **meminjam untuk melihat**. Kalau method perlu **mengubah** field, pakai **`&mut self`**:
```rust
struct Rekening {
    pemilik: String,
    saldo: u64,
}

impl Rekening {
    fn info(&self) -> String {
        format!("{}: Rp{}", self.pemilik, self.saldo)
    }

    fn setor(&mut self, jumlah: u64) {
        self.saldo += jumlah;
    }

    fn tarik(&mut self, jumlah: u64) -> bool {
        if jumlah > self.saldo {
            return false; // saldo tidak cukup, tidak ada yang berubah
        }
        self.saldo -= jumlah;
        true
    }
}

fn main() {
    let mut rek = Rekening {
        pemilik: String::from("Komang"),
        saldo: 0,
    };
    println!("{}", rek.info());

    rek.setor(50_000);
    println!("Setelah setor: {}", rek.info());

    let berhasil = rek.tarik(20_000);
    println!("Tarik 20.000 berhasil? {berhasil} -> {}", rek.info());

    let berhasil = rek.tarik(100_000);
    println!("Tarik 100.000 berhasil? {berhasil} -> {}", rek.info());
}
```
Output:
```
Komang: Rp0
Setelah setor: Komang: Rp50000
Tarik 20.000 berhasil? true -> Komang: Rp30000
Tarik 100.000 berhasil? false -> Komang: Rp30000
```
Perhatikan:
- Method bisa punya **parameter tambahan** setelah `self`: `setor(&mut self, jumlah: u64)`. Saat dipanggil, `self` tidak ditulis: `rek.setor(50_000)`.
- `tarik` mengecek saldo dulu. Kalau tidak cukup, ia keluar lebih awal dengan `return false` (Day 6), sehingga saldo **tidak pernah** jadi negatif. Ini penting karena `u64` tidak bisa negatif. Mengurangi `30_000 - 100_000` pada `u64` akan membuat program panic (*overflow*).

### Dua error yang sering muncul
**Error 1: instance-nya tidak `mut`.** Method `&mut self` butuh instance yang boleh diubah:
```rust
let rek = Rekening {
    pemilik: String::from("Komang"),
    saldo: 0,
};
rek.setor(50_000);
```
```
error[E0596]: cannot borrow `rek` as mutable, as it is not declared as mutable
  --> src/main.rs:17:5
   |
17 |     rek.setor(50_000);
   |     ^^^ cannot borrow as mutable
   |
help: consider changing this to be mutable
   |
13 |     let mut rek = Rekening {
   |         +++
```
Ingat: `rek.setor(...)` diam-diam menjadi `Rekening::setor(&mut rek, ...)`. Meminjam `&mut` hanya boleh dari variabel `mut` (Day 7).

**Error 2: method-nya memakai `&self`, padahal mengubah field.**
```rust
fn setor(&self, jumlah: u64) {
    self.saldo += jumlah;
}
```
```
error[E0594]: cannot assign to `self.saldo`, which is behind a `&` reference
 --> src/main.rs:8:9
  |
8 |         self.saldo += jumlah;
  |         ^^^^^^^^^^^^^^^^^^^^ `self` is a `&` reference, so it cannot be written to
  |
help: consider changing this to be a mutable reference
  |
7 |     fn setor(&mut self, jumlah: u64) {
  |               +++
```
"`self` hanya pinjaman untuk melihat, jadi tidak boleh ditulisi". Ganti menjadi `&mut self`.

### 2.4 Method yang menghabiskan struct
Bentuk ketiga adalah **`self`** tanpa `&`. Artinya method **mengambil kepemilikan** instance-nya (move, Day 6). Setelah method dipanggil, instance itu **tidak bisa dipakai lagi**.

Analogi: **tiket bioskop**. Kamu boleh **melihat** tiketmu berkali-kali (`&self`). Tapi saat kamu **memakainya** untuk masuk studio, tiket itu disobek petugas dan tidak bisa dipakai lagi (`self`).
```rust
struct Tiket {
    film: String,
    kursi: String,
}

impl Tiket {
    fn lihat(&self) -> String {
        format!("Tiket {} kursi {}", self.film, self.kursi)
    }

    fn pakai(self) -> String {
        format!(
            "Tiket {} kursi {} sudah dipakai. Selamat menonton!",
            self.film, self.kursi
        )
    }
}

fn main() {
    let tiket = Tiket {
        film: String::from("Ferris Pulang Kampung"),
        kursi: String::from("C7"),
    };

    println!("{}", tiket.lihat());
    println!("{}", tiket.lihat()); // boleh berkali-kali

    let pesan = tiket.pakai(); // tiket "habis" di sini
    println!("{pesan}");
}
```
Output:
```
Tiket Ferris Pulang Kampung kursi C7
Tiket Ferris Pulang Kampung kursi C7
Tiket Ferris Pulang Kampung kursi C7 sudah dipakai. Selamat menonton!
```
Kalau tiket dipakai dua kali:
```rust
println!("{}", tiket.pakai());
println!("{}", tiket.pakai());
```
```
error[E0382]: use of moved value: `tiket`
  --> src/main.rs:19:20
   |
13 |     let tiket = Tiket {
   |         ----- move occurs because `tiket` has type `Tiket`, which does not implement the `Copy` trait
...
18 |     println!("{}", tiket.pakai());
   |                          ------- `tiket` moved due to this method call
19 |     println!("{}", tiket.pakai());
   |                    ^^^^^ value used here after move
   |
note: `Tiket::pakai` takes ownership of the receiver `self`, which moves `tiket`
  --> src/main.rs:7:14
   |
 7 |     fn pakai(self) -> String {
   |              ^^^^
```
`takes ownership of the receiver self` artinya "method ini mengambil kepemilikan `self`". Ini bukan bug, justru fitur: compiler **menjamin** tiket yang sama tidak bisa dipakai dua kali.

> 💡 Method `self` paling sering dipakai untuk **mengubah sebuah nilai menjadi nilai lain**. Contohnya di challenge nanti: `status.lanjut()` mengubah status pesanan lama menjadi status berikutnya. Status lama tidak dibutuhkan lagi.

### 2.5 Tabel jenis self
| Parameter pertama | Singkatan dari | Artinya | Instance perlu `mut`? | Setelah dipanggil | Contoh |
|---|---|---|---|---|---|
| `&self` | `self: &Self` | Pinjam untuk **melihat** | Tidak | Masih bisa dipakai | `luas`, `info`, `lihat` |
| `&mut self` | `self: &mut Self` | Pinjam untuk **mengubah** | Ya | Masih bisa dipakai, isinya berubah | `setor`, `tarik` |
| `self` | `self: Self` | **Ambil** kepemilikan | Tidak | **Tidak bisa** dipakai lagi | `pakai`, `lanjut` |
| (tidak ada `self`) | | Bukan method, tapi **associated function** (bagian berikutnya) | | | `new` |

Cara memilihnya sama dengan pertanyaan di Day 6 dan Day 7:
1. Method ini hanya perlu **melihat**? → `&self` (paling sering)
2. Method ini perlu **mengubah** isi? → `&mut self`
3. Method ini **menghabiskan** atau mengubah instance menjadi sesuatu yang lain? → `self`

### 2.6 Associated function dan constructor new
Function di dalam `impl` yang **tidak punya `self`** disebut **associated function** ("function yang terkait dengan tipe"). Karena tidak ada `self`, ia tidak butuh instance. Cara memanggilnya pakai **`::`**, bukan titik.

Kamu sudah memakainya sejak lama: **`String::from("...")`** dan **`String::new()`** adalah associated function milik `String`!

Penggunaan paling umum: **constructor**, yaitu function untuk membuat instance baru. Namanya biasanya **`new`**:
```rust
struct Rekening {
    pemilik: String,
    saldo: u64,
}

impl Rekening {
    // associated function: tidak ada self
    fn new(pemilik: &str) -> Self {
        Self {
            pemilik: pemilik.to_string(),
            saldo: 0,
        }
    }

    // associated function lain: rekening dengan saldo awal
    fn dengan_saldo(pemilik: &str, saldo: u64) -> Self {
        Self {
            pemilik: pemilik.to_string(),
            saldo,
        }
    }

    // method biasa: ada &self
    fn info(&self) -> String {
        format!("{}: Rp{}", self.pemilik, self.saldo)
    }
}

fn main() {
    let rek_komang = Rekening::new("Komang");
    let rek_budi = Rekening::dengan_saldo("Budi", 250_000);

    println!("{}", rek_komang.info());
    println!("{}", rek_budi.info());
}
```
Output:
```
Komang: Rp0
Budi: Rp250000
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `fn new(pemilik: &str) -> Self` | Associated function: tidak ada `self` di parameter |
| `Self` (huruf S besar) | **Nama lain** untuk tipe yang sedang di-`impl`. Di dalam `impl Rekening`, `Self` sama dengan `Rekening` |
| `Self { pemilik: ..., saldo: 0 }` | Sama dengan `Rekening { ... }` |
| `pemilik: &str` lalu `.to_string()` | Parameter menerima `&str` supaya mudah dipanggil (`Rekening::new("Komang")`), lalu diubah jadi `String` untuk disimpan di field (bagian 1.11) |
| `Rekening::new("Komang")` | Dipanggil dengan `::` karena tidak ada instance di depannya |

> 💡 **`self` vs `Self`**: `self` (huruf kecil) adalah **instance**-nya, seperti "Komang". `Self` (huruf besar) adalah **tipe**-nya, seperti "Mahasiswa". Memakai `Self` membuat kode tidak perlu diubah kalau suatu saat nama struct diganti.

> 💡 `new` hanyalah **kebiasaan** penamaan, bukan kata kunci khusus. Rust tidak punya constructor bawaan seperti bahasa lain. Kamu juga bebas membuat constructor lain dengan nama yang menjelaskan, seperti `dengan_saldo` di atas.

### `::` vs `.`
| | `::` | `.` |
|---|---|---|
| Dipakai untuk | Associated function (tanpa `self`) | Method (dengan `self`) |
| Ditulis setelah | Nama **tipe** | Nama **instance** |
| Contoh | `Rekening::new("Komang")`, `String::from("hai")` | `rek.info()`, `teks.len()` |

Kalau tertukar:
```rust
let rek = Rekening.new("Komang");
```
```
error[E0423]: cannot find value `Rekening` in this scope
  --> src/main.rs:16:15
   |
16 |     let rek = Rekening.new("Komang");
   |               ^^^^^^^^
   |
   = note: a struct named `Rekening` exists in another namespace
help: use the path separator to refer to an item
   |
16 -     let rek = Rekening.new("Komang");
16 +     let rek = Rekening::new("Komang");
   |
```
Dan kalau method `&self` dipanggil dengan `::` tanpa instance:
```rust
println!("{}", Rekening::info());
```
```
error[E0061]: this function takes 1 argument but 0 arguments were supplied
  --> src/main.rs:17:20
   |
17 |     println!("{}", Rekening::info());
   |                    ^^^^^^^^^^^^^^-- argument #1 of type `&Rekening` is missing
```
"Method ini butuh 1 argumen (`&Rekening`, alias `self`), tapi kamu tidak memberi apa-apa". Rekening **yang mana** yang mau ditampilkan infonya? Panggil dari instance: `rek.info()`.

### 2.7 Getter
**Getter** adalah method sederhana yang hanya **mengembalikan isi sebuah field**. Di Rust, getter biasanya diberi nama **sama dengan field-nya** (tanpa awalan `get_`):
```rust
struct Rekening {
    pemilik: String,
    saldo: u64,
}

impl Rekening {
    fn new(pemilik: &str) -> Self {
        Self {
            pemilik: pemilik.to_string(),
            saldo: 0,
        }
    }

    // getter: namanya sama dengan field-nya
    fn saldo(&self) -> u64 {
        self.saldo
    }

    fn pemilik(&self) -> &str {
        &self.pemilik
    }

    fn setor(&mut self, jumlah: u64) {
        self.saldo += jumlah;
    }
}

fn main() {
    let mut rek = Rekening::new("Komang");
    rek.setor(75_000);

    println!("Pemilik: {}", rek.pemilik()); // panggil method (ada kurung)
    println!("Saldo  : {}", rek.saldo()); // panggil method
    println!("Saldo  : {}", rek.saldo); // baca field langsung (tanpa kurung)
}
```
Output:
```
Pemilik: Komang
Saldo  : 75000
Saldo  : 75000
```
- `rek.saldo()` dengan kurung = memanggil **method**
- `rek.saldo` tanpa kurung = membaca **field**

Rust tidak bingung karena kurungnya berbeda.

Getter `pemilik` mengembalikan `&str` (pinjaman ke isi field), bukan `String`, supaya tidak perlu menyalin teksnya (ingat Day 7: `&String` otomatis bisa dipakai sebagai `&str`).

Lalu, kenapa butuh getter kalau field bisa dibaca langsung? Di satu file seperti sekarang, memang belum terasa. Di Day 9 (Module), kamu akan belajar membuat field **private** (rahasia), sehingga kode lain **tidak bisa** membaca atau mengubah field secara langsung. Misalnya, supaya `saldo` tidak bisa diubah sembarangan tanpa lewat `setor` atau `tarik`. Saat itulah getter menjadi satu-satunya "jendela" untuk melihat isi field.

### 2.8 Beberapa blok impl
Satu tipe boleh punya **lebih dari satu** blok `impl`. Hasilnya sama saja seperti semua method ditulis di satu blok:
```rust
// impl pertama: cara membuat
impl Rekening {
    fn new(pemilik: &str) -> Self {
        Self {
            pemilik: pemilik.to_string(),
            saldo: 0,
        }
    }
}

// impl kedua: transaksi
impl Rekening {
    fn setor(&mut self, jumlah: u64) {
        self.saldo += jumlah;
    }
}
```
`Rekening::new(...)` dan `rek.setor(...)` tetap bisa dipanggil seperti biasa. Untuk sekarang, cukup **satu** blok `impl` per tipe supaya rapi. Memecah blok `impl` akan berguna saat kamu belajar trait di Day 9 dan generic di Day 10.

### 2.9 Method chaining
**Method chaining** artinya memanggil beberapa method **bersambung** dalam satu baris: `a.satu().dua().tiga()`. Kamu sudah pernah melakukannya: `input.trim().parse::<f64>()`.

Supaya bisa disambung, setiap method harus **mengembalikan nilai** yang bisa dipanggili method berikutnya. Cara yang paling mudah: method menerima `self` dan mengembalikan `Self`:
```rust
struct Kopi {
    nama: String,
    ukuran: String,
    gula: u32,
    es: bool,
}

impl Kopi {
    fn new(nama: &str) -> Self {
        Self {
            nama: nama.to_string(),
            ukuran: String::from("sedang"),
            gula: 1,
            es: false,
        }
    }

    fn ukuran(mut self, ukuran: &str) -> Self {
        self.ukuran = ukuran.to_string();
        self
    }

    fn gula(mut self, sendok: u32) -> Self {
        self.gula = sendok;
        self
    }

    fn pakai_es(mut self) -> Self {
        self.es = true;
        self
    }

    fn deskripsi(&self) -> String {
        let suhu = if self.es { "dingin" } else { "panas" };
        format!(
            "{} ukuran {}, gula {} sendok, {}",
            self.nama, self.ukuran, self.gula, suhu
        )
    }
}

fn main() {
    let biasa = Kopi::new("Kopi hitam");
    let spesial = Kopi::new("Kopi susu").ukuran("besar").gula(2).pakai_es();

    println!("{}", biasa.deskripsi());
    println!("{}", spesial.deskripsi());
}
```
Output:
```
Kopi hitam ukuran sedang, gula 1 sendok, panas
Kopi susu ukuran besar, gula 2 sendok, dingin
```

Cara kerja baris `Kopi::new("Kopi susu").ukuran("besar").gula(2).pakai_es()`:
```
Kopi::new("Kopi susu")   → Kopi { susu, sedang, gula 1, panas }
   .ukuran("besar")      → Kopi { susu, besar,  gula 1, panas }
   .gula(2)              → Kopi { susu, besar,  gula 2, panas }
   .pakai_es()           → Kopi { susu, besar,  gula 2, dingin }  ← disimpan ke `spesial`
```
Seperti memesan di kedai kopi: "kopi susu, yang besar, gulanya dua, pakai es". Setiap langkah menerima kopi dari langkah sebelumnya, mengubah sedikit, lalu menyerahkannya ke langkah berikutnya.

| Kode | Arti |
|---|---|
| `mut self` | Ambil kepemilikan instance, **dan** izinkan diubah di dalam method. Sama seperti parameter `mut` biasa |
| `self` di baris terakhir | Kembalikan instance yang sudah diubah (tanpa `;`) |
| `-> Self` | Method ini mengembalikan `Kopi` |

> 💡 Pola seperti ini sering disebut **builder**. Kamu akan sering bertemu pola builder saat membuat backend nanti, misalnya untuk menyusun konfigurasi server atau request HTTP.

### 2.10 Testing method
Method dites dengan cara yang sama seperti function di Day 6:
```rust
struct Rekening {
    pemilik: String,
    saldo: u64,
}

impl Rekening {
    fn new(pemilik: &str) -> Self {
        Self {
            pemilik: pemilik.to_string(),
            saldo: 0,
        }
    }

    fn setor(&mut self, jumlah: u64) {
        self.saldo += jumlah;
    }

    fn tarik(&mut self, jumlah: u64) -> bool {
        if jumlah > self.saldo {
            return false;
        }
        self.saldo -= jumlah;
        true
    }
}

fn main() {
    let mut rek = Rekening::new("Komang");
    rek.setor(10_000);
    let berhasil = rek.tarik(3_000);
    println!("Tarik berhasil? {berhasil}");
    println!("{} punya Rp{}", rek.pemilik, rek.saldo);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rekening_baru_saldonya_nol() {
        let rek = Rekening::new("Komang");
        assert_eq!(rek.pemilik, "Komang");
        assert_eq!(rek.saldo, 0);
    }

    #[test]
    fn setor_menambah_saldo() {
        let mut rek = Rekening::new("Komang");
        rek.setor(5_000);
        rek.setor(2_000);
        assert_eq!(rek.saldo, 7_000);
    }

    #[test]
    fn tarik_gagal_kalau_saldo_kurang() {
        let mut rek = Rekening::new("Budi");
        rek.setor(1_000);
        assert!(!rek.tarik(5_000));
        assert_eq!(rek.saldo, 1_000); // saldo tidak berubah
    }

    #[test]
    fn tarik_berhasil_mengurangi_saldo() {
        let mut rek = Rekening::new("Budi");
        rek.setor(10_000);
        assert!(rek.tarik(4_000));
        assert_eq!(rek.saldo, 6_000);
    }
}
```
`cargo run`:
```
Tarik berhasil? true
Komang punya Rp7000
```
`cargo test`:
```
running 4 tests
test tests::rekening_baru_saldonya_nol ... ok
test tests::setor_menambah_saldo ... ok
test tests::tarik_berhasil_mengurangi_saldo ... ok
test tests::tarik_gagal_kalau_saldo_kurang ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```
Tips menulis test untuk method:
- Siapkan instance dengan constructor (`Rekening::new`), supaya setiap test mulai dari keadaan yang jelas.
- Untuk method `&mut self`, panggil method-nya lalu **cek field-nya** setelahnya.
- Tes juga **kasus gagal**, seperti `tarik_gagal_kalau_saldo_kurang`. Bug sering bersembunyi di kasus seperti ini.
- `assert_eq!(rek.pemilik, "Komang")` bisa membandingkan `String` dengan `&str` secara langsung.

> 💡 Kalau method `tarik` tidak dipakai di `main`, `cargo run` akan memberi warning `method tarik is never used` (sama seperti warning function di Day 6). Karena itu `main` di atas sengaja memanggil `tarik`.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `pemilik` di dalam method, bukan `self.pemilik` | `E0425 cannot find value pemilik in this scope` | Tulis `self.pemilik` |
| Memanggil method `&mut self` dari variabel tanpa `mut` | `E0596 cannot borrow rek as mutable` | `let mut rek = ...` |
| Mengubah field di method `&self` | `E0594 cannot assign to self.saldo, which is behind a & reference` | Ganti jadi `&mut self` |
| Memakai instance setelah method `self` | `E0382 use of moved value`, dengan catatan `takes ownership of the receiver self` | Pakai `&self` kalau tidak perlu menghabiskan, atau tangkap nilai kembaliannya |
| `Rekening.new("Komang")` | `E0423 cannot find value Rekening in this scope` | `Rekening::new("Komang")` |
| `Rekening::info()` tanpa instance | `E0061 this function takes 1 argument but 0 arguments were supplied` | `rek.info()` |
| Lupa `self` di baris terakhir method chaining | `E0308 mismatched types` (`expected Kopi, found ()`) | Akhiri dengan `self` tanpa `;` |
| Menulis `3.14` untuk pi | Clippy error `approximate value of f{32, 64}::consts::PI found` | `use std::f64::consts::PI;` |

### ✍️ Latihan mini
1. Buat struct `Persegi { sisi: f64 }` dengan method `luas(&self)` dan `keliling(&self)`. Panggil dengan `p.luas()` lalu dengan `Persegi::luas(&p)`. Hasilnya sama?
2. Buat struct `Counter { nilai: u32 }` dengan constructor `new() -> Self` (nilai awal 0), method `tambah(&mut self)`, `reset(&mut self)`, dan getter `nilai(&self) -> u32`. Panggil `tambah` 3 kali, cetak, lalu `reset`.
3. Coba panggil `tambah` pada `Counter` yang dibuat **tanpa** `let mut`. Baca error-nya.
4. Buat struct `Pesan { isi: String }` dengan method `kirim(self) -> String` yang mengembalikan `"Terkirim: <isi>"`. Coba panggil `kirim` dua kali, lalu baca error-nya.
5. Tambahkan method chaining ke struct `Pizza { ukuran: String, keju_ekstra: bool, topping: u32 }`: `Pizza::new()`, `.besar()`, `.keju()`, `.tambah_topping()`. Cetak hasilnya dengan `#[derive(Debug)]`.
6. Tulis minimal 3 unit test untuk `Counter` dari soal 2.

---

## 3. Enum

### 🤔 Apa itu?
**Enum** (singkatan dari *enumeration*, "daftar pilihan") adalah tipe yang nilainya **salah satu dari beberapa pilihan** yang sudah ditentukan.

Bayangkan **lampu lalu lintas**. Nyalanya hanya bisa **salah satu** dari: Merah, Kuning, atau Hijau. Tidak mungkin ungu, tidak mungkin "merah dan hijau sekaligus", dan tidak mungkin kosong.

Contoh lain di kehidupan sehari-hari:
| Hal | Pilihannya |
|---|---|
| Ukuran minuman | Kecil, Sedang, Besar |
| Arah mata angin | Utara, Timur, Selatan, Barat |
| Metode pembayaran | Tunai, QRIS, Transfer |
| Status pesanan online | Dibuat, Dibayar, Dikirim, Selesai, Dibatalkan |

Bedanya dengan struct:
- **Struct** = "punya ini **DAN** itu". Mahasiswa punya nama **dan** umur **dan** kota.
- **Enum** = "salah satu dari ini **ATAU** itu". Lampu itu Merah **atau** Kuning **atau** Hijau.

Setiap pilihan di dalam enum disebut **varian** (*variant*).

### 3.1 Membuat enum
```rust
#[derive(Debug)]
enum Lampu {
    Merah,
    Kuning,
    Hijau,
}

fn main() {
    let sekarang = Lampu::Merah;
    println!("Lampu sekarang: {:?}", sekarang);

    let semua = [Lampu::Merah, Lampu::Kuning, Lampu::Hijau];
    for lampu in semua {
        println!("- {:?}", lampu);
    }
}
```
Output:
```
Lampu sekarang: Merah
- Merah
- Kuning
- Hijau
```

| Kode | Arti |
|---|---|
| `enum Lampu { ... }` | Membuat tipe baru bernama `Lampu` |
| `Merah, Kuning, Hijau,` | Daftar varian. Nama varian juga memakai **PascalCase** |
| `Lampu::Merah` | Memilih varian `Merah` dari enum `Lampu`. Pakai `::`, seperti associated function |
| `#[derive(Debug)]` | Sama seperti struct, supaya bisa dicetak dengan `{:?}` |

> 💡 Kalau ada varian yang **tidak pernah dibuat** di programmu, compiler memberi warning `variant ... is never constructed`. Karena itu contoh di atas membuat array berisi ketiga varian.

### 3.2 Kenapa tidak pakai String saja
Bisa saja warna lampu disimpan sebagai teks `"merah"`. Tapi lihat apa yang terjadi kalau salah ketik:
```rust
fn aksi(lampu: &str) -> &str {
    if lampu == "merah" {
        "Berhenti"
    } else if lampu == "kuning" {
        "Hati-hati"
    } else if lampu == "hijau" {
        "Jalan"
    } else {
        "???"
    }
}

fn main() {
    println!("{}", aksi("merah"));
    println!("{}", aksi("merha")); // salah ketik, tapi compiler diam saja
    println!("{}", aksi("biru")); // warna yang tidak ada, compiler juga diam
}
```
Output:
```
Berhenti
???
???
```
Program jalan, tapi hasilnya salah, dan **tidak ada yang memberi tahu**. Bug seperti ini baru ketahuan saat program sudah dipakai orang.

Dengan enum, salah ketik langsung ditolak compiler:
```rust
let lampu = Lampu::Merha;
```
```
error[E0599]: no variant, associated function, or constant named `Merha` found for enum `Lampu` in the current scope
  --> src/main.rs:11:24
   |
 2 | enum Lampu {
   | ---------- variant, associated function, or constant `Merha` not found for this enum
...
11 |     let lampu = Lampu::Merha;
   |                        ^^^^^ variant, associated function, or constant not found in `Lampu`
   |
help: there is a variant with a similar name
   |
11 -     let lampu = Lampu::Merha;
11 +     let lampu = Lampu::Merah;
   |
```

| | Pakai `String` / `&str` | Pakai enum |
|---|---|---|
| Salah ketik `"merha"` | Lolos, jadi bug | Error saat compile |
| Nilai di luar pilihan (`"biru"`) | Lolos | Tidak mungkin dibuat |
| Tahu semua pilihan yang ada | Harus membaca seluruh kode | Cukup lihat definisi enum |
| Lupa menangani satu pilihan | Tidak ketahuan | Error saat compile (bagian 4.2) |

### 3.3 Method di enum
Enum juga bisa punya `impl` dan method, persis seperti struct. Untuk memeriksa varian mana yang sedang dipakai, kita butuh **`match`**. Bagian 4 akan membahas `match` sampai tuntas. Untuk sekarang, cukup baca polanya: "kalau `self` adalah varian ini, hasilnya itu".
```rust
#[derive(Debug)]
enum Lampu {
    Merah,
    Kuning,
    Hijau,
}

impl Lampu {
    fn aksi(&self) -> &str {
        match self {
            Lampu::Merah => "Berhenti",
            Lampu::Kuning => "Hati-hati",
            Lampu::Hijau => "Jalan",
        }
    }

    fn durasi_detik(&self) -> u32 {
        match self {
            Self::Merah => 30,
            Self::Kuning => 3,
            Self::Hijau => 25,
        }
    }

    fn berikutnya(&self) -> Lampu {
        match self {
            Lampu::Merah => Lampu::Hijau,
            Lampu::Hijau => Lampu::Kuning,
            Lampu::Kuning => Lampu::Merah,
        }
    }
}

fn main() {
    let mut lampu = Lampu::Merah;
    for _ in 0..4 {
        println!(
            "{:?}: {} selama {} detik",
            lampu,
            lampu.aksi(),
            lampu.durasi_detik()
        );
        lampu = lampu.berikutnya();
    }
}
```
Output:
```
Merah: Berhenti selama 30 detik
Hijau: Jalan selama 25 detik
Kuning: Hati-hati selama 3 detik
Merah: Berhenti selama 30 detik
```
Perhatikan di `durasi_detik` kita menulis `Self::Merah`. Di dalam `impl Lampu`, `Self` sama dengan `Lampu`, jadi `Self::Merah` sama dengan `Lampu::Merah`. Pilih salah satu gaya, keduanya benar.

### 3.4 Membandingkan enum dengan PartialEq
Bagaimana mengecek "apakah lampu sekarang Merah?". Coba `==`:
```rust
let a = Lampu::Merah;
println!("{}", a == Lampu::Merah);
```
```
error[E0369]: binary operation `==` cannot be applied to type `Lampu`
  --> src/main.rs:12:22
   |
12 |     println!("{}", a == Lampu::Merah);
   |                    - ^^ ------------ Lampu
   |                    |
   |                    Lampu
   |
note: an implementation of `PartialEq` might be missing for `Lampu`
...
help: consider annotating `Lampu` with `#[derive(PartialEq)]`
```
Sama seperti `Debug`, Rust tidak otomatis tahu cara membandingkan tipe buatanmu. Tambahkan label **`PartialEq`** di `derive`:
```rust
#[derive(Debug, PartialEq)]
enum Lampu {
    Merah,
    Kuning,
    Hijau,
}

fn main() {
    let a = Lampu::Merah;
    let b = Lampu::Hijau;

    println!("a == Merah? {}", a == Lampu::Merah);
    println!("a == b? {}", a == b);
    println!("b != Kuning? {}", b != Lampu::Kuning);
}
```
Output:
```
a == Merah? true
a == b? false
b != Kuning? true
```
| Label di `derive` | Memberi kemampuan |
|---|---|
| `Debug` | Dicetak dengan `{:?}` dan `{:#?}` |
| `PartialEq` | Dibandingkan dengan `==` dan `!=` |

Beberapa label ditulis dalam satu `derive`, dipisah koma. Label yang sama juga bisa dipakai untuk **struct**.

> 💡 `PartialEq` **wajib** kalau kamu ingin memakai `assert_eq!` untuk membandingkan enum atau struct di unit test. Kamu akan membutuhkannya di challenge. Kenapa namanya "Partial"? Itu urusan trait di Day 9 dan Day 10. Untuk sekarang, anggap saja `PartialEq` = "boleh pakai `==`".

### 3.5 Varian yang membawa data
Inilah kekuatan utama enum di Rust: **setiap varian bisa membawa data sendiri**, dan bentuk datanya boleh berbeda-beda.

Contoh: metode pembayaran.
- **Tunai**: tidak perlu data tambahan
- **QRIS**: perlu tahu nama aplikasinya (GoPay, OVO, ...)
- **Transfer**: perlu tahu nama bank **dan** nomor rekening

```rust
#[derive(Debug)]
enum Pembayaran {
    Tunai,
    Qris(String),
    Transfer { bank: String, rekening: String },
}

impl Pembayaran {
    fn keterangan(&self) -> String {
        match self {
            Pembayaran::Tunai => String::from("Bayar tunai di kasir"),
            Pembayaran::Qris(aplikasi) => format!("Scan QRIS pakai {aplikasi}"),
            Pembayaran::Transfer { bank, rekening } => {
                format!("Transfer ke {bank} nomor {rekening}")
            }
        }
    }
}

fn main() {
    let bayar1 = Pembayaran::Tunai;
    let bayar2 = Pembayaran::Qris(String::from("GoPay"));
    let bayar3 = Pembayaran::Transfer {
        bank: String::from("BPD Bali"),
        rekening: String::from("0123456789"),
    };

    println!("{:?}", bayar1);
    println!("{:?}", bayar2);
    println!("{:?}", bayar3);
    println!();
    println!("{}", bayar1.keterangan());
    println!("{}", bayar2.keterangan());
    println!("{}", bayar3.keterangan());
}
```
Output:
```
Tunai
Qris("GoPay")
Transfer { bank: "BPD Bali", rekening: "0123456789" }

Bayar tunai di kasir
Scan QRIS pakai GoPay
Transfer ke BPD Bali nomor 0123456789
```

Ada tiga bentuk varian, mirip dengan tiga jenis struct di bagian 1:
| Bentuk varian | Contoh definisi | Cara membuat | Mirip dengan |
|---|---|---|---|
| Tanpa data | `Tunai` | `Pembayaran::Tunai` | Unit-like struct |
| Seperti tuple | `Qris(String)` | `Pembayaran::Qris(String::from("GoPay"))` | Tuple struct |
| Seperti struct | `Transfer { bank: String, rekening: String }` | `Pembayaran::Transfer { bank: ..., rekening: ... }` | Struct biasa |

Di dalam `match`, data varian bisa **diambil** dengan memberi nama: `Pembayaran::Qris(aplikasi)` artinya "kalau ini QRIS, simpan isinya ke variabel `aplikasi`". Teknik ini disebut **destructuring**, dibahas lebih dalam di bagian 4.10.

Tanpa enum, kamu mungkin membuat struct dengan banyak field yang sering kosong (`bank` kosong kalau bayar tunai, `aplikasi` kosong kalau transfer). Dengan enum, setiap varian hanya membawa data yang **memang ia butuhkan**.

### 3.6 Enum di dalam struct
Struct dan enum sering dipakai **bersama**. Field struct boleh bertipe enum:
```rust
#[derive(Debug)]
enum Ukuran {
    Kecil,
    Sedang,
    Besar,
}

#[derive(Debug)]
struct Pesanan {
    menu: String,
    ukuran: Ukuran,
    jumlah: u32,
}

impl Ukuran {
    fn tambahan_harga(&self) -> u32 {
        match self {
            Ukuran::Kecil => 0,
            Ukuran::Sedang => 3_000,
            Ukuran::Besar => 5_000,
        }
    }
}

impl Pesanan {
    fn total(&self) -> u32 {
        let harga_dasar = 15_000;
        (harga_dasar + self.ukuran.tambahan_harga()) * self.jumlah
    }
}

fn main() {
    let daftar = [
        Pesanan {
            menu: String::from("Es teh"),
            ukuran: Ukuran::Kecil,
            jumlah: 2,
        },
        Pesanan {
            menu: String::from("Jus mangga"),
            ukuran: Ukuran::Sedang,
            jumlah: 1,
        },
        Pesanan {
            menu: String::from("Kopi susu"),
            ukuran: Ukuran::Besar,
            jumlah: 3,
        },
    ];

    for p in &daftar {
        println!(
            "{} x{} ({:?}) = Rp{}",
            p.menu,
            p.jumlah,
            p.ukuran,
            p.total()
        );
    }
}
```
Output:
```
Es teh x2 (Kecil) = Rp30000
Jus mangga x1 (Sedang) = Rp18000
Kopi susu x3 (Besar) = Rp60000
```
Perhatikan `self.ukuran.tambahan_harga()`: method `total` milik `Pesanan` memanggil method `tambahan_harga` milik `Ukuran`. Setiap tipe mengurus urusannya sendiri.

### 3.7 Enum vs struct
| | Struct | Enum |
|---|---|---|
| Logika | "Ini **DAN** itu" | "Ini **ATAU** itu" |
| Isi | **Semua** field selalu ada | Hanya **satu** varian yang aktif |
| Contoh | Mahasiswa: nama dan umur dan kota | Lampu: Merah atau Kuning atau Hijau |
| Akses data | Titik: `m.nama` | Lewat `match` / `if let` (bagian 4) |
| Membuat | `Mahasiswa { nama: ..., umur: ... }` | `Lampu::Merah`, `Pembayaran::Qris(...)` |
| Bisa punya method? | ✅ dengan `impl` | ✅ dengan `impl` |
| Pertanyaan pemandu | "Data ini **terdiri dari** apa saja?" | "Data ini **bisa berupa** apa saja?" |

### 3.8 Option, enum bawaan Rust
Banyak bahasa pemrograman punya nilai **`null`**: "tidak ada isinya". Masalahnya, `null` bisa muncul **di mana saja** tanpa peringatan, dan programmer sering lupa mengeceknya. Penemu `null` sendiri menyebutnya "kesalahan bernilai miliaran dolar".

Rust **tidak punya `null`**. Sebagai gantinya, Rust menyediakan enum bawaan bernama **`Option`**. Definisinya kira-kira seperti ini (sudah tersedia, tidak perlu kamu tulis):
```rust
enum Option<T> {
    None,    // tidak ada nilai
    Some(T), // ada nilai, isinya bertipe T
}
```
`T` artinya "tipe apa saja". `Option<i32>` = "mungkin ada `i32`, mungkin tidak". `Option<String>` = "mungkin ada `String`, mungkin tidak". Huruf `T` ini disebut **generic**, materi Day 10.

Contoh: pembagian yang **mungkin gagal** (pembagi nol):
```rust
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

fn main() {
    let hasil1 = bagi(10, 2);
    let hasil2 = bagi(10, 0);

    println!("{:?}", hasil1);
    println!("{:?}", hasil2);

    let nama: Option<&str> = Some("Komang");
    let nama_kosong: Option<&str> = None;
    println!("{:?} {:?}", nama, nama_kosong);
}
```
Output:
```
Some(5)
None
Some("Komang") None
```
Karena sangat sering dipakai, `Some` dan `None` bisa ditulis langsung **tanpa** `Option::` di depannya.

`Option<i32>` **bukan** `i32`. Kamu tidak bisa langsung menghitungnya:
```rust
let hasil = bagi(10, 2);
let tambah_satu = hasil + 1;
```
```
error[E0369]: cannot add `{integer}` to `Option<i32>`
 --> src/main.rs:7:29
  |
7 |     let tambah_satu = hasil + 1;
  |                       ----- ^ - {integer}
  |                       |
  |                       Option<i32>
```
Inilah gunanya: compiler **memaksa** kamu mengecek dulu "ada isinya atau tidak?" sebelum memakainya. Caranya dengan `match` atau `if let`, yang akan kamu pelajari di bagian 4.12 dan 4.13. Pembahasan lengkap `Option` ada di Day 10.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `Lampu::Merha` (salah ketik) | `E0599 no variant ... named Merha found for enum Lampu` | Cek ejaan. Compiler menyarankan nama yang mirip |
| `Merah` tanpa `Lampu::` | `E0425 cannot find value Merah in this scope` | Tulis `Lampu::Merah` |
| `a == Lampu::Merah` tanpa derive | `E0369 binary operation == cannot be applied to type Lampu` | `#[derive(PartialEq)]` |
| `{:?}` tanpa derive | `E0277 Lampu doesn't implement Debug` | `#[derive(Debug)]` |
| `hasil + 1` dengan `hasil: Option<i32>` | `E0369 cannot add {integer} to Option<i32>` | Keluarkan isinya dulu dengan `match` / `if let` |
| Ada varian yang tidak pernah dibuat | Warning `variant ... is never constructed` | Pakai variannya, atau hapus kalau memang tidak perlu |

### ✍️ Latihan mini
1. Buat enum `Arah { Utara, Timur, Selatan, Barat }` dengan `#[derive(Debug, PartialEq)]`. Tambahkan method `putar_kanan(&self) -> Arah` (Utara → Timur → Selatan → Barat → Utara). Mulai dari Utara, putar kanan 5 kali dan cetak setiap langkahnya.
2. Buat enum `Hari` berisi 7 hari, dengan method `is_akhir_pekan(&self) -> bool`.
3. Buat enum `Bentuk` dengan varian `Lingkaran(f64)` (jari-jari), `Persegi(f64)` (sisi), dan `PersegiPanjang { panjang: f64, lebar: f64 }`. Tambahkan method `luas(&self) -> f64`.
4. Buat struct `Karyawan { nama: String, jabatan: Jabatan }` dengan enum `Jabatan { Staf, Supervisor, Manajer }`. Tambahkan method `gaji(&self) -> u64` yang hasilnya tergantung jabatan.
5. Buat function `cari_index(angka: [i32; 5], dicari: i32) -> Option<usize>` yang mengembalikan `Some(index)` kalau ketemu, `None` kalau tidak. Cetak hasilnya dengan `{:?}`.

---

## 4. Pattern Matching

### 🤔 Apa itu?
**Pattern matching** artinya mencocokkan sebuah nilai dengan beberapa **pola** (*pattern*), lalu menjalankan kode milik pola **pertama** yang cocok. Alat utamanya adalah **`match`**.

Bayangkan **mesin sortir paket** di kantor ekspedisi. Setiap paket yang lewat diperiksa labelnya:
```
paket ──▶ [ label "Denpasar"?  ] ──ya──▶ rak A
             │ tidak
             ▼
          [ label "Singaraja"? ] ──ya──▶ rak B
             │ tidak
             ▼
          [ label lainnya       ] ──────▶ rak C (semua sisanya)
```
- Paket diperiksa dari **atas ke bawah**, berhenti di pola pertama yang cocok.
- **Tidak boleh ada paket yang tidak masuk rak mana pun**. Karena itu selalu ada rak "lainnya".

Di Day 5 kamu memakai `if else if` untuk hal seperti ini. `match` adalah cara yang lebih rapi dan lebih **aman**, terutama untuk enum.

| Istilah | Arti |
|---|---|
| **Pattern** (pola) | Bentuk yang dicocokkan, misalnya `3`, `1..=5`, `Lampu::Merah`, `Some(x)` |
| **Arm** (lengan) | Satu baris `pola => kode` di dalam `match` |
| **Exhaustive** | "Lengkap": semua kemungkinan nilai sudah ditangani |
| **Wildcard** `_` | Pola "apa saja", menangkap semua sisanya |
| **Destructuring** | Membongkar isi tuple / struct / enum ke variabel-variabel |

### 4.1 Match pertama
```rust
fn main() {
    let hari = 3;

    match hari {
        1 => println!("Senin"),
        2 => println!("Selasa"),
        3 => println!("Rabu"),
        4 => println!("Kamis"),
        5 => println!("Jumat"),
        6 => println!("Sabtu"),
        7 => println!("Minggu"),
        _ => println!("Hari tidak valid"),
    }
}
```
Output:
```
Rabu
```

| Kode | Arti |
|---|---|
| `match hari { ... }` | "Periksa nilai `hari`" |
| `1 => println!("Senin"),` | Satu **arm**: kalau `hari` cocok dengan pola `1`, jalankan kode setelah `=>`. Arm dipisah dengan koma |
| `_ => ...` | **Wildcard**: cocok dengan nilai apa saja. Biasanya ditaruh paling akhir sebagai "sisanya" |

Kalau ditulis dengan `if`, kodenya jadi `if hari == 1 { ... } else if hari == 2 { ... } else if ...`, jauh lebih panjang.

### 4.2 Wajib lengkap (exhaustive)
`match` **wajib** menangani **semua** kemungkinan nilai. Coba hapus `_`:
```rust
fn main() {
    let hari = 3;

    match hari {
        1 => println!("Senin"),
        2 => println!("Selasa"),
        3 => println!("Rabu"),
    }
}
```
```
error[E0004]: non-exhaustive patterns: `i32::MIN..=0_i32` and `4_i32..=i32::MAX` not covered
 --> src/main.rs:4:11
  |
4 |     match hari {
  |           ^^^^ patterns `i32::MIN..=0_i32` and `4_i32..=i32::MAX` not covered
  |
  = note: the matched value is of type `i32`
```
Compiler berkata: "bagaimana kalau `hari` bernilai 0 ke bawah, atau 4 ke atas? Kamu belum menanganinya". `i32` punya miliaran kemungkinan nilai, jadi untuk angka, kita hampir selalu butuh `_`.

Untuk **enum**, aturan ini menjadi sangat berguna. Misalnya kamu lupa satu warna lampu:
```rust
enum Lampu {
    Merah,
    Kuning,
    Hijau,
}

fn aksi(lampu: Lampu) -> String {
    match lampu {
        Lampu::Merah => String::from("Berhenti"),
        Lampu::Kuning => String::from("Hati-hati"),
    }
}

fn main() {
    println!("{}", aksi(Lampu::Hijau));
}
```
```
error[E0004]: non-exhaustive patterns: `Lampu::Hijau` not covered
  --> src/main.rs:8:11
   |
 8 |     match lampu {
   |           ^^^^^ pattern `Lampu::Hijau` not covered
   |
note: `Lampu` defined here
  --> src/main.rs:1:6
   |
 1 | enum Lampu {
   |      ^^^^^
...
 4 |     Hijau,
   |     ----- not covered
   = note: the matched value is of type `Lampu`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern or an explicit pattern as shown
   |
10 ~         Lampu::Kuning => String::from("Hati-hati"),
11 ~         Lampu::Hijau => todo!(),
   |
```
Compiler menunjuk **tepat** varian yang terlupa: `Lampu::Hijau`.

Bayangkan suatu hari kamu menambah varian baru, misalnya `Lampu::MerahKedip`. Compiler akan langsung menunjukkan **setiap** `match` di seluruh programmu yang belum menangani varian baru itu. Dengan `if else` dan `String`, kamu harus mencarinya sendiri satu per satu (dan pasti ada yang terlewat).

> 💡 Untuk enum, usahakan menulis **semua varian** secara eksplisit, bukan memakai `_`. Dengan begitu, saat ada varian baru, compiler bisa mengingatkanmu. Kalau memakai `_`, varian baru akan diam-diam masuk ke `_`.

### 4.3 Match menghasilkan nilai
Seperti `if` di Day 5, `match` adalah **expression**: ia menghasilkan nilai yang bisa disimpan ke variabel:
```rust
fn main() {
    let hari = 6;

    let nama = match hari {
        1 => "Senin",
        2 => "Selasa",
        3 => "Rabu",
        4 => "Kamis",
        5 => "Jumat",
        6 => "Sabtu",
        7 => "Minggu",
        _ => "???",
    };

    let jenis = match hari {
        6 | 7 => "akhir pekan",
        _ => "hari kerja",
    };

    println!("Hari ke-{hari} adalah {nama}, {jenis}.");
}
```
Output:
```
Hari ke-6 adalah Sabtu, akhir pekan.
```
Aturannya sama dengan if expression di Day 5:
1. Semua arm harus menghasilkan nilai dengan **tipe yang sama**.
2. Kalau dipakai di `let`, akhiri `match` dengan `;` setelah `}`.

Kalau tipenya berbeda:
```rust
let nama = match hari {
    1 => "Senin",
    2 => 2,
    _ => "???",
};
```
```
error[E0308]: `match` arms have incompatible types
 --> src/main.rs:6:14
  |
4 |       let nama = match hari {
  |  ________________-
5 | |         1 => "Senin",
  | |              ------- this is found to be of type `&str`
6 | |         2 => 2,
  | |              ^ expected `&str`, found integer
7 | |         _ => "???",
8 | |     };
  | |_____- `match` arms have incompatible types
```

### Arm dengan banyak baris
Kalau satu arm perlu beberapa perintah, bungkus dengan `{ }`. Nilai terakhir **tanpa `;`** menjadi hasil arm itu:
```rust
fn main() {
    for saldo in [0, 20_000, 120_000] {
        let status = match saldo {
            0 => {
                println!("(peringatan dikirim ke pemilik)");
                "Kosong"
            }
            1..=49_999 => "Menipis",
            _ => "Aman",
        };
        println!("Saldo Rp{saldo}: {status}");
    }
}
```
Output:
```
(peringatan dikirim ke pemilik)
Saldo Rp0: Kosong
Saldo Rp20000: Menipis
Saldo Rp120000: Aman
```
Arm yang memakai `{ }` tidak perlu koma setelah `}`.

### 4.4 Banyak pola dan range
| Pola | Arti | Contoh |
|---|---|---|
| `a \| b` | Cocok dengan `a` **atau** `b` | `6 \| 7 => "akhir pekan"` |
| `a..=b` | Cocok dengan **rentang** dari `a` sampai `b` (termasuk `b`) | `90..=100 => 'A'` |
| `'a'..='z'` | Rentang juga bisa untuk `char` | Huruf kecil |

```rust
fn grade(nilai: u32) -> char {
    match nilai {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        60..=69 => 'D',
        0..=59 => 'E',
        _ => '?', // lebih dari 100
    }
}

fn main() {
    for n in [95, 82, 70, 45, 120] {
        println!("Nilai {n} -> {}", grade(n));
    }

    for c in ['e', 'k', 'R', '7', '?'] {
        let jenis = match c {
            'a' | 'i' | 'u' | 'e' | 'o' => "huruf vokal",
            'a'..='z' => "huruf konsonan",
            'A'..='Z' => "huruf besar",
            '0'..='9' => "angka",
            _ => "simbol lain",
        };
        println!("'{c}' adalah {jenis}");
    }
}
```
Output:
```
Nilai 95 -> A
Nilai 82 -> B
Nilai 70 -> C
Nilai 45 -> E
Nilai 120 -> ?
'e' adalah huruf vokal
'k' adalah huruf konsonan
'R' adalah huruf besar
'7' adalah angka
'?' adalah simbol lain
```
Perhatikan: `'e'` cocok dengan **dua** pola, yaitu pola vokal dan `'a'..='z'`. Tapi karena pola vokal ditulis lebih dulu, `'e'` berhenti di sana. Ini membawa kita ke aturan berikutnya.

> 💡 Di pola `match`, range **wajib** memakai `..=` (termasuk ujungnya). Bentuk `1..5` yang biasa di `for` (Day 5) tidak dipakai untuk pola seperti ini.

### 4.5 Urutan arm itu penting
`match` memeriksa dari **atas ke bawah** dan berhenti di pola **pertama** yang cocok. Kalau `_` ditaruh di atas:
```rust
fn main() {
    let nilai = 95;

    let grade = match nilai {
        _ => 'E',
        90..=100 => 'A',
        80..=89 => 'B',
    };
    println!("{grade}");
}
```
Program tetap jalan, tapi hasilnya `E`! Compiler memberi warning:
```
warning: unreachable pattern
 --> src/main.rs:6:9
  |
5 |         _ => 'E',
  |         - matches any value
6 |         90..=100 => 'A',
  |         ^^^^^^^^ no value can reach this
```
"*Unreachable pattern*" = pola yang **tidak akan pernah tercapai**, karena `_` di atasnya sudah menangkap semuanya. Aturannya: pola yang **spesifik** di atas, pola yang **umum** (seperti `_`) di bawah.

### 4.6 Guard
**Guard** adalah syarat tambahan berupa `if` setelah pola. Arm hanya dipilih kalau polanya cocok **dan** syaratnya `true`:
```rust
fn cek_angka(n: i32) -> String {
    match n {
        0 => String::from("nol"),
        x if x < 0 => format!("{x} adalah negatif"),
        x if x % 2 == 0 => format!("{x} adalah positif genap"),
        x => format!("{x} adalah positif ganjil"),
    }
}

fn main() {
    for n in [0, -7, 10, 13] {
        println!("{}", cek_angka(n));
    }
}
```
Output:
```
nol
-7 adalah negatif
10 adalah positif genap
13 adalah positif ganjil
```
| Kode | Arti |
|---|---|
| `x if x < 0` | Pola `x` cocok dengan nilai apa saja **dan menyimpannya** ke variabel `x`. Lalu guard `if x < 0` memeriksa syaratnya |
| `x => ...` (arm terakhir) | Tanpa guard: menangkap semua sisanya, sama seperti `_`, tapi nilainya bisa dipakai lewat `x` |

### ⚠️ Jebakan: guard tidak dihitung untuk exhaustive
```rust
fn main() {
    let x = 5;
    match x {
        n if n > 0 => println!("positif"),
        n if n < 0 => println!("negatif"),
    }
}
```
Bagi kita jelas: tinggal `0` yang belum ditangani. Tapi compiler tidak bisa "membaca" isi `if`:
```
error[E0004]: non-exhaustive patterns: `i32::MIN..=i32::MAX` not covered
 --> src/main.rs:3:11
  |
3 |     match x {
  |           ^ pattern `i32::MIN..=i32::MAX` not covered
  |
  = note: the matched value is of type `i32`
  = note: match arms with guards don't count towards exhaustivity
```
`match arms with guards don't count towards exhaustivity` = "arm yang memakai guard tidak dihitung saat mengecek kelengkapan". Selalu tambahkan arm terakhir **tanpa** guard (`_ => ...` atau `n => ...`).

### 4.7 Binding dengan @
Saat memakai range seperti `13..=17`, bagaimana kalau kamu juga ingin tahu **nilai persisnya**? Pakai **`@`** (dibaca "at"): `nama @ pola` artinya "cocokkan dengan pola ini, **dan** simpan nilainya ke `nama`":
```rust
fn kategori_umur(umur: u32) -> String {
    match umur {
        0..=4 => String::from("Balita"),
        anak @ 5..=12 => format!("Anak-anak ({anak} tahun)"),
        remaja @ 13..=17 => format!("Remaja ({remaja} tahun)"),
        dewasa @ 18..=59 => format!("Dewasa ({dewasa} tahun)"),
        lansia => format!("Lansia ({lansia} tahun)"),
    }
}

fn main() {
    for umur in [3, 9, 16, 25, 70] {
        println!("{}", kategori_umur(umur));
    }
}
```
Output:
```
Balita
Anak-anak (9 tahun)
Remaja (16 tahun)
Dewasa (25 tahun)
Lansia (70 tahun)
```
Sebenarnya di contoh ini kita juga bisa langsung memakai variabel `umur`. Binding `@` jadi sangat berguna saat nilainya ada **di dalam** sesuatu, misalnya di dalam varian enum: `Pesan::Stiker(nomor @ 1..=10)`.

### 4.8 Destructuring tuple
`match` bisa memeriksa **beberapa nilai sekaligus** dengan membungkusnya dalam tuple. Contoh klasik: **FizzBuzz** (cetak "Fizz" kalau habis dibagi 3, "Buzz" kalau habis dibagi 5, "FizzBuzz" kalau habis dibagi keduanya):
```rust
fn main() {
    for n in 1..=15 {
        match (n % 3, n % 5) {
            (0, 0) => println!("FizzBuzz"),
            (0, _) => println!("Fizz"),
            (_, 0) => println!("Buzz"),
            _ => println!("{n}"),
        }
    }
}
```
Output:
```
1
2
Fizz
4
Buzz
Fizz
7
8
Fizz
Buzz
11
Fizz
13
14
FizzBuzz
```
| Pola | Arti |
|---|---|
| `(0, 0)` | Sisa bagi 3 adalah 0 **dan** sisa bagi 5 adalah 0 |
| `(0, _)` | Sisa bagi 3 adalah 0, sisa bagi 5 **apa saja** |
| `(_, 0)` | Sisa bagi 3 apa saja, sisa bagi 5 adalah 0 |

Bandingkan dengan versi `if else` dari Day 5: versi `match` menampilkan keempat kemungkinan seperti **tabel**, sehingga mudah dicek.

### 4.9 Destructuring struct
Pola juga bisa berbentuk struct. Kamu bisa mencocokkan nilai field tertentu **sekaligus** mengambil field lainnya:
```rust
struct Titik {
    x: i32,
    y: i32,
}

fn posisi(t: &Titik) -> String {
    match t {
        Titik { x: 0, y: 0 } => String::from("tepat di titik asal"),
        Titik { x: 0, y } => format!("di sumbu Y, ketinggian {y}"),
        Titik { x, y: 0 } => format!("di sumbu X, jarak {x}"),
        Titik { x, y } => format!("di ({x}, {y})"),
    }
}

fn main() {
    let titik_titik = [
        Titik { x: 0, y: 0 },
        Titik { x: 0, y: 5 },
        Titik { x: -3, y: 0 },
        Titik { x: 2, y: 7 },
    ];
    for t in &titik_titik {
        println!("{}", posisi(t));
    }

    // destructuring juga bisa dipakai di let
    let Titik { x, y } = Titik { x: 10, y: 20 };
    println!("x = {x}, y = {y}");
}
```
Output:
```
tepat di titik asal
di sumbu Y, ketinggian 5
di sumbu X, jarak -3
di (2, 7)
x = 10, y = 20
```
| Pola | Arti |
|---|---|
| `Titik { x: 0, y: 0 }` | `x` harus 0 **dan** `y` harus 0 |
| `Titik { x: 0, y }` | `x` harus 0, nilai `y` disimpan ke variabel `y` |
| `Titik { x, y }` | Ambil keduanya ke variabel `x` dan `y` (shorthand, seperti bagian 1.6) |

### Mengabaikan sisa field dengan ..
Kalau struct punya banyak field dan kamu hanya peduli beberapa, tulis `..` untuk "abaikan sisanya":
```rust
struct Pengguna {
    nama: String,
    umur: u32,
    kota: String,
    admin: bool,
}

fn perkenalkan(p: &Pengguna) {
    match p {
        Pengguna {
            admin: true, nama, ..
        } => println!("{nama} adalah admin"),
        Pengguna {
            nama, umur, kota, ..
        } => println!("{nama}, {umur} tahun, dari {kota}"),
    }
}

fn main() {
    let budi = Pengguna {
        nama: String::from("Budi"),
        umur: 23,
        kota: String::from("Singaraja"),
        admin: true,
    };
    let komang = Pengguna {
        nama: String::from("Komang"),
        umur: 21,
        kota: String::from("Denpasar"),
        admin: false,
    };

    perkenalkan(&budi);
    perkenalkan(&komang);
}
```
Output:
```
Budi adalah admin
Komang, 21 tahun, dari Denpasar
```
Penulisan pola yang terpecah beberapa baris (`Pengguna {` lalu `admin: true, nama, ..` lalu `}`) adalah hasil `cargo fmt`. Artinya sama dengan `Pengguna { admin: true, nama, .. }` dalam satu baris.

### 4.10 Destructuring enum
Ini pemakaian `match` yang paling sering: mengambil data dari varian enum.
```rust
enum Pesan {
    Teks(String),
    Stiker(u32),
    Lokasi { lat: f64, lon: f64 },
    Dihapus,
}

fn tampilkan(p: &Pesan) -> String {
    match p {
        Pesan::Teks(isi) => format!("💬 {isi}"),
        Pesan::Stiker(1..=10) => String::from("🐱 (stiker gratis)"),
        Pesan::Stiker(nomor) => format!("⭐ stiker premium #{nomor}"),
        Pesan::Lokasi { lat, lon } => format!("📍 lokasi {lat}, {lon}"),
        Pesan::Dihapus => String::from("🚫 pesan ini telah dihapus"),
    }
}

fn main() {
    let obrolan = [
        Pesan::Teks(String::from("Halo Budi!")),
        Pesan::Stiker(3),
        Pesan::Stiker(42),
        Pesan::Lokasi {
            lat: -8.65,
            lon: 115.21,
        },
        Pesan::Dihapus,
    ];
    for p in &obrolan {
        println!("{}", tampilkan(p));
    }
}
```
Output:
```
💬 Halo Budi!
🐱 (stiker gratis)
⭐ stiker premium #42
📍 lokasi -8.65, 115.21
🚫 pesan ini telah dihapus
```
| Pola | Arti |
|---|---|
| `Pesan::Teks(isi)` | Kalau varian `Teks`, simpan isinya ke `isi` |
| `Pesan::Stiker(1..=10)` | Kalau varian `Stiker` **dan** nomornya 1 sampai 10. Pola bisa **bersarang** |
| `Pesan::Stiker(nomor)` | Varian `Stiker` lainnya, simpan nomornya |
| `Pesan::Lokasi { lat, lon }` | Varian seperti struct: ambil field-nya |
| `Pesan::Dihapus` | Varian tanpa data |

Kalau kamu tidak butuh datanya, pakai `_` untuk varian tuple, atau `..` untuk varian struct:
```rust
Pesan::Teks(_) => "ada teks",
Pesan::Lokasi { .. } => "ada lokasi",
```

> 💡 Karena `p` adalah `&Pesan` (pinjaman), variabel `isi` di `Pesan::Teks(isi)` otomatis menjadi `&String` (ikut meminjam), bukan mengambil String-nya. Jadi `obrolan` tetap utuh setelah dicetak. Rust mengatur ini otomatis untukmu.

### 4.11 Match pada teks
`match` bisa mencocokkan `&str`. Sangat cocok untuk membuat menu perintah:
```rust
fn jalankan(perintah: &str) -> String {
    match perintah {
        "halo" | "hai" => String::from("Halo juga! 👋"),
        "jam" => String::from("Sekarang jam belajar Rust."),
        "keluar" => String::from("Sampai jumpa!"),
        lain => format!("Perintah '{lain}' tidak dikenal."),
    }
}

fn main() {
    let dari_user = String::from("jam"); // anggap ini hasil read_line yang sudah di-trim

    println!("{}", jalankan("hai"));
    println!("{}", jalankan(&dari_user));
    println!("{}", jalankan("terbang"));

    // match langsung pada String: pakai .as_str()
    match dari_user.as_str() {
        "jam" => println!("(user bertanya jam)"),
        _ => println!("(perintah lain)"),
    }
}
```
Output:
```
Halo juga! 👋
Sekarang jam belajar Rust.
Perintah 'terbang' tidak dikenal.
(user bertanya jam)
```
Kalau kamu mencocokkan `String` langsung dengan teks:
```rust
let perintah = String::from("jam");
match perintah {
    "jam" => println!("Sekarang jam belajar Rust."),
    _ => println!("Tidak dikenal"),
}
```
```
error[E0308]: mismatched types
 --> src/main.rs:5:9
  |
4 |     match perintah {
  |           -------- this expression has type `String`
5 |         "jam" => println!("Sekarang jam belajar Rust."),
  |         ^^^^^ expected `String`, found `&str`
  |
help: consider converting the `String` to a `&str` using `.as_str()`
  |
4 |     match perintah.as_str() {
  |                   +++++++++
```
Pola teks `"jam"` bertipe `&str`, sedangkan `perintah` bertipe `String`. Ubah dulu dengan **`.as_str()`** (artinya "pinjamkan isinya sebagai `&str`").

### 4.12 Match pada Option dan hasil parse
Ingat `Option` di bagian 3.8? Cara membuka isinya adalah dengan `match`:
```rust
fn bagi(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

fn tampilkan_hasil(a: i32, b: i32) {
    match bagi(a, b) {
        Some(hasil) => println!("{a} / {b} = {hasil}"),
        None => println!("{a} / {b} tidak bisa: pembagi nol"),
    }
}

fn main() {
    tampilkan_hasil(10, 2);
    tampilkan_hasil(7, 0);
}
```
Output:
```
10 / 2 = 5
7 / 0 tidak bisa: pembagi nol
```
Karena `match` wajib lengkap, kamu **tidak mungkin lupa** menangani kasus `None`. Inilah alasan Rust tidak butuh `null`.

### Meminta ulang input dengan sopan
Di Day 5, kalau user mengetik huruf saat diminta angka, program langsung berhenti karena `.expect(...)`. Waktu itu dijanjikan cara yang lebih sopan. Inilah caranya.

`.parse()` sebenarnya mengembalikan enum bawaan lain bernama **`Result`**, yang punya dua varian: **`Ok(nilai)`** kalau berhasil, dan **`Err(error)`** kalau gagal. Mirip `Option`, tapi kalau gagal ia membawa keterangan error-nya. Detail `Result` ada di Day 13. Untuk sekarang, cukup tahu bahwa kita bisa memakai `match` padanya:
```rust
use std::io;

fn main() {
    let umur: u32 = loop {
        println!("Berapa umurmu?");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("gagal membaca input");

        match input.trim().parse::<u32>() {
            Ok(angka) => break angka,
            Err(_) => println!("'{}' bukan angka, coba lagi.", input.trim()),
        }
    };

    println!("Oke, umurmu {umur} tahun.");
}
```
Contoh jalannya (yang diketik user: `dua puluh`, `-5`, `21`):
```
Berapa umurmu?
dua puluh
'dua puluh' bukan angka, coba lagi.
Berapa umurmu?
-5
'-5' bukan angka, coba lagi.
Berapa umurmu?
21
Oke, umurmu 21 tahun.
```
| Kode | Arti |
|---|---|
| `let umur: u32 = loop { ... };` | Loop yang menghasilkan nilai lewat `break nilai` (Day 5) |
| `Ok(angka) => break angka,` | Berhasil: keluar dari loop sambil membawa angkanya |
| `Err(_) => println!(...)` | Gagal: cetak pesan, lalu loop mengulang dan bertanya lagi. `_` artinya "detail error-nya tidak kita pakai" |

`-5` juga ditolak karena `u32` tidak bisa negatif.

### 4.13 If let
Kadang kamu hanya peduli **satu** pola dan ingin mengabaikan sisanya. Dengan `match`, kamu tetap harus menulis `_ => ()`:
```rust
match pesan {
    Pesan::Stiker(nomor) => println!("match  : stiker #{nomor}"),
    _ => (),
}
```
`()` artinya "tidak melakukan apa-apa". Ini jalan, tapi `cargo clippy` akan menyarankan cara yang lebih ringkas:
```
warning: you seem to be trying to use `match` for destructuring a single pattern. Consider using `if let`
  --> src/main.rs:12:5
   |
12 | /     match pesan {
13 | |         Pesan::Stiker(nomor) => println!("match  : stiker #{nomor}"),
14 | |         _ => (),
15 | |     }
   | |_____^ help: try: `if let Pesan::Stiker(nomor) = pesan { println!("match  : stiker #{nomor}") }`
```
Cara ringkasnya adalah **`if let`**: "**kalau** nilai ini cocok dengan pola ini, jalankan blok ini":
```rust
enum Pesan {
    Teks(String),
    Stiker(u32),
}

fn main() {
    let pesan = Pesan::Stiker(7);
    let hasil = Some(42);
    let kosong: Option<i32> = None;

    if let Pesan::Stiker(nomor) = pesan {
        println!("if let: stiker #{nomor}");
    }

    if let Some(angka) = hasil {
        println!("Dapat angka {angka}");
    }

    if let Some(angka) = kosong {
        println!("Dapat angka {angka}");
    } else {
        println!("Tidak ada angka");
    }

    let teks = Pesan::Teks(String::from("halo"));
    if let Pesan::Teks(isi) = &teks {
        println!("Isi pesan: {isi}");
    }
}
```
Output:
```
if let: stiker #7
Dapat angka 42
Tidak ada angka
Isi pesan: halo
```
| Bentuk | Arti |
|---|---|
| `if let POLA = nilai { ... }` | Jalankan blok kalau cocok. Kalau tidak cocok, lewati |
| `if let POLA = nilai { ... } else { ... }` | Kalau tidak cocok, jalankan `else` |

> 💡 Perhatikan: di `if let`, yang dipakai adalah **satu** `=`, bukan `==`. Bacanya: "kalau `nilai` bisa dibongkar menjadi `POLA`".

| | `match` | `if let` |
|---|---|---|
| Jumlah pola | Banyak | Satu (plus `else` opsional) |
| Wajib lengkap? | ✅ Ya | ❌ Tidak |
| Cocok untuk | Menangani semua kemungkinan | "Aku hanya peduli kasus ini" |

### 4.14 Let else
**`let else`** adalah kebalikan dari `if let`: "bongkar nilai ini, dan **kalau gagal**, keluar dari sini". Bagian `else` **wajib** keluar, misalnya dengan `return`, `break`, atau `continue`.
```rust
fn harga_setelah_diskon(teks_harga: &str) -> u32 {
    let Ok(harga) = teks_harga.trim().parse::<u32>() else {
        println!("'{teks_harga}' bukan harga yang valid, dianggap 0");
        return 0;
    };

    // di sini harga pasti sudah berupa angka u32
    harga - harga / 10
}

fn main() {
    println!("{}", harga_setelah_diskon("50000"));
    println!("{}", harga_setelah_diskon("gratis"));
}
```
Output:
```
45000
'gratis' bukan harga yang valid, dianggap 0
0
```
Kelebihannya: setelah baris `let ... else`, variabel `harga` bisa langsung dipakai di sisa function **tanpa** menjorok ke dalam blok `if`. Ini mirip pola *early return* di Day 6: tangani kasus gagal di awal, lalu sisa function fokus ke kasus berhasil.

### 4.15 Macro matches
Kadang kamu hanya ingin jawaban **`true` atau `false`**: "apakah nilai ini cocok dengan pola ini?". Untuk itu ada macro **`matches!`**:
```rust
#[derive(Debug)]
enum Status {
    Menunggu,
    Diproses,
    Selesai,
    Dibatalkan,
}

fn is_vokal(c: char) -> bool {
    matches!(c, 'a' | 'i' | 'u' | 'e' | 'o')
}

fn sudah_final(s: &Status) -> bool {
    matches!(s, Status::Selesai | Status::Dibatalkan)
}

fn main() {
    println!("'a' vokal? {}", is_vokal('a'));
    println!("'k' vokal? {}", is_vokal('k'));

    let n = 15;
    println!("{n} di antara 10 dan 20? {}", matches!(n, 10..=20));

    let semua = [
        Status::Menunggu,
        Status::Diproses,
        Status::Selesai,
        Status::Dibatalkan,
    ];
    for s in &semua {
        println!("{:?} sudah final? {}", s, sudah_final(s));
    }
}
```
Output:
```
'a' vokal? true
'k' vokal? false
15 di antara 10 dan 20? true
Menunggu sudah final? false
Diproses sudah final? false
Selesai sudah final? true
Dibatalkan sudah final? true
```
`matches!(nilai, POLA)` sama dengan menulis:
```rust
match nilai {
    POLA => true,
    _ => false,
}
```
Tapi jauh lebih ringkas. Perhatikan juga: `matches!` **tidak butuh** `PartialEq`, karena ia mencocokkan pola, bukan membandingkan dengan `==`.

### 4.16 Match vs if else
| Situasi | Pilih | Alasan |
|---|---|---|
| Memeriksa varian **enum** | `match` | Wajib lengkap, compiler mengingatkan kalau ada yang terlupa |
| Satu nilai dibandingkan dengan **banyak** kemungkinan (angka, char, teks) | `match` | Lebih rapi seperti tabel, bisa pakai `\|` dan range |
| Kondisi yang melibatkan **beberapa variabel berbeda** dan perbandingan rumit | `if else` | Misalnya `if umur >= 17 && punya_sim` |
| Kondisi `bool` sederhana | `if else` | `if aktif { ... }` lebih jelas daripada `match aktif { true => ..., false => ... }` |
| Hanya peduli **satu** pola | `if let` | Tidak perlu menulis `_ => ()` |
| Bongkar nilai, kalau gagal langsung keluar | `let else` | Kode berikutnya tidak perlu menjorok |
| Hanya butuh jawaban `true`/`false` | `matches!` | Satu baris |

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| Ada varian enum atau rentang angka yang belum ditangani | `E0004 non-exhaustive patterns: ... not covered` | Tambahkan arm untuk varian itu, atau `_` untuk angka |
| Semua arm memakai guard | `E0004`, dengan catatan `match arms with guards don't count towards exhaustivity` | Tambahkan arm terakhir tanpa guard |
| Arm menghasilkan tipe berbeda | `E0308 match arms have incompatible types` | Samakan tipenya (misalnya semua `String`) |
| `_` ditaruh di atas | Warning `unreachable pattern` | Pindahkan `_` ke paling bawah |
| `match` pada `String` dengan pola `"teks"` | `E0308 expected String, found &str` | `match teks.as_str()` |
| `if let Some(x) == nilai` | `expected =, found ==` | `if let Some(x) = nilai` (satu `=`) |
| `match` dengan satu arm + `_ => ()` | Clippy `single_match` | Pakai `if let` |
| `let else` yang blok `else`-nya tidak keluar | `E0308 else clause of let...else does not diverge` | Akhiri blok `else` dengan `return`, `break`, atau `continue` |

### ✍️ Latihan mini
1. Buat function `nama_bulan(n: u32) -> String` dengan `match` (1 = "Januari", ..., 12 = "Desember", lainnya "Tidak valid").
2. Di dalam `main`, buat variabel `bulan`, lalu dengan `match` dan `|`, cetak "Musim hujan" untuk bulan 10 sampai 3 dan "Musim kemarau" untuk bulan 4 sampai 9. Petunjuk: `10..=12 | 1..=3`.
3. Buat function `cek_suhu(c: i32)` yang memakai guard: di bawah 0 "Beku", 0 sampai 25 "Sejuk", di atas 25 "Panas". Pastikan tidak ada error E0004.
4. Buat enum `Perintah { Maju(u32), Mundur(u32), Belok { arah: String }, Berhenti }`. Buat function yang menerima `&Perintah` dan mengembalikan `String` deskripsinya. Pakai binding `@` untuk mencetak "Maju jauh" kalau langkahnya `11..=100`.
5. Ubah FizzBuzz di bagian 4.8 supaya angka yang habis dibagi 7 mencetak "Bazz". Petunjuk: tuple berisi tiga nilai.
6. Buat program menu yang membaca perintah dari user dalam loop (`"tambah"`, `"kurang"`, `"keluar"`) dengan `match perintah.as_str()`. Perintah tidak dikenal menampilkan pesan, bukan berhenti.
7. Pakai `if let` untuk mencetak isi `bagi(20, 4)` hanya kalau hasilnya `Some`.

---

## 5. Type Alias

### 🤔 Apa itu?
**Type alias** adalah **nama lain** untuk tipe yang sudah ada. Ditulis dengan kata kunci `type`.

Analogi: **nama panggilan**. Komang Apriana dipanggil "Mang" oleh teman-temannya. "Mang" dan "Komang Apriana" adalah **orang yang sama**, hanya namanya berbeda. Kalau "Mang" berbuat sesuatu, Komang Apriana-lah yang berbuat.

Begitu juga `type Rupiah = u64;`: `Rupiah` dan `u64` adalah **tipe yang sama persis**. `Rupiah` hanya nama panggilan yang membuat kode lebih mudah dibaca.

### 5.1 Membuat type alias
```rust
type Rupiah = u64;

fn total_belanja(harga: Rupiah, jumlah: u64) -> Rupiah {
    harga * jumlah
}

fn kembalian(bayar: Rupiah, total: Rupiah) -> Rupiah {
    bayar - total
}

fn main() {
    let harga_nasi: Rupiah = 15_000;
    let total = total_belanja(harga_nasi, 3);
    let sisa = kembalian(50_000, total);

    println!("Total    : Rp{total}");
    println!("Kembalian: Rp{sisa}");

    let biasa: u64 = 1_000;
    let campur = total + biasa; // Rupiah dan u64 bisa dicampur, karena sama persis
    println!("Campur   : Rp{campur}");
}
```
Output:
```
Total    : Rp45000
Kembalian: Rp5000
Campur   : Rp46000
```

| Kode | Arti |
|---|---|
| `type Rupiah = u64;` | "Mulai sekarang, `Rupiah` adalah nama lain untuk `u64`". Ditulis di luar function, nama memakai PascalCase |
| `harga: Rupiah` | Sama persis dengan `harga: u64`, tapi pembaca langsung tahu ini **uang** |

Bandingkan dua tanda tangan function ini:
```rust
fn kembalian(bayar: u64, total: u64) -> u64
fn kembalian(bayar: Rupiah, total: Rupiah) -> Rupiah
```
Versi kedua langsung bercerita: "masukkan uang, keluar uang". Inilah kegunaan utama type alias: **membuat kode lebih mudah dibaca**. Kalau suatu saat kamu ingin mengganti tipe uang (misalnya ke `u128`), cukup ubah **satu baris** `type Rupiah = u128;`.

### 5.2 Alias bukan tipe baru
Hati-hati: karena alias hanyalah nama panggilan, **compiler tidak melindungimu** dari salah campur:
```rust
type Rupiah = u64;
type Gram = u64;

fn main() {
    let harga: Rupiah = 15_000;
    let berat: Gram = 250;

    let aneh = harga + berat; // menjumlahkan uang dengan berat?!
    println!("Hasil yang tidak masuk akal: {aneh}");
}
```
Output:
```
Hasil yang tidak masuk akal: 15250
```
Tidak ada error, tidak ada warning. Bagi compiler, `Rupiah` dan `Gram` sama-sama `u64`, jadi boleh dijumlahkan. Padahal menjumlahkan uang dengan berat jelas tidak masuk akal.

### 5.3 Newtype: tipe baru yang sungguhan
Kalau kamu ingin compiler **benar-benar menjaga** supaya uang tidak tercampur dengan berat, bungkus angkanya dengan **tuple struct** berisi satu field (bagian 1.9). Pola ini disebut **newtype** ("tipe baru"):
```rust
struct Rupiah(u64);
struct Gram(u64);

fn cetak_harga(harga: Rupiah) {
    println!("Harga: Rp{}", harga.0);
}

fn main() {
    let harga = Rupiah(15_000);
    let berat = Gram(250);

    cetak_harga(harga); // benar
    cetak_harga(berat); // salah: ini berat, bukan uang
}
```
```
error[E0308]: mismatched types
  --> src/main.rs:13:17
   |
13 |     cetak_harga(berat); // salah: ini berat, bukan uang
   |     ----------- ^^^^^ expected `Rupiah`, found `Gram`
   |     |
   |     arguments to this function are incorrect
```
Sekarang salah campur ketahuan **sebelum** program jalan. Menjumlahkan `harga + berat` juga ditolak (`E0369 cannot add Gram to Rupiah`).

Harganya: newtype tidak otomatis bisa dijumlahkan, dicetak, atau dibandingkan. Kamu harus membuat method-nya sendiri:
```rust
struct Rupiah(u64);

impl Rupiah {
    fn tambah(&self, lain: &Rupiah) -> Rupiah {
        Rupiah(self.0 + lain.0)
    }

    fn tampil(&self) -> String {
        format!("Rp{}", self.0)
    }
}

fn main() {
    let nasi = Rupiah(15_000);
    let teh = Rupiah(5_000);

    let total = nasi.tambah(&teh);
    println!("Total: {}", total.tampil());
}
```
Output:
```
Total: Rp20000
```
> 💡 Di Day 10 (Overloadable Operators) kamu akan belajar cara supaya newtype bisa langsung memakai `+`, seperti `nasi + teh`.

### 5.4 Alias untuk tipe yang panjang
Kegunaan kedua type alias: **menyingkat tipe yang panjang** dan sering ditulis ulang.
```rust
type Koordinat = (f64, f64);
type Papan = [[char; 3]; 3];

fn jarak(a: Koordinat, b: Koordinat) -> f64 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    (dx * dx + dy * dy).sqrt()
}

fn cetak_papan(papan: &Papan) {
    for baris in papan {
        for kotak in baris {
            print!("{kotak} ");
        }
        println!();
    }
}

fn main() {
    let rumah: Koordinat = (0.0, 0.0);
    let sekolah: Koordinat = (3.0, 4.0);
    println!("Jarak rumah ke sekolah: {} km", jarak(rumah, sekolah));

    let papan: Papan = [['X', 'O', '.'], ['.', 'X', 'O'], ['.', '.', 'X']];
    cetak_papan(&papan);
}
```
Output:
```
Jarak rumah ke sekolah: 5 km
X O . 
. X O 
. . X 
```
Tanpa alias, kamu harus menulis `[[char; 3]; 3]` setiap kali (papan tic-tac-toe 3x3, array di dalam array dari Day 3). Dengan alias, cukup `Papan`. Nanti di Day 12 dan Day 13 kamu akan bertemu tipe yang jauh lebih panjang, dan alias akan sangat membantu.

### 5.5 Alias vs newtype
| | Type alias | Newtype |
|---|---|---|
| Cara menulis | `type Rupiah = u64;` | `struct Rupiah(u64);` |
| Tipe baru? | ❌ Hanya nama lain | ✅ Tipe yang benar-benar berbeda |
| Membuat nilai | `let h: Rupiah = 15_000;` | `let h = Rupiah(15_000);` |
| Membaca angkanya | Langsung `h` | `h.0` |
| Bisa dicampur dengan `u64` / alias lain? | ✅ Bisa (kadang jadi bug) | ❌ Ditolak compiler |
| Bisa langsung `+`, `==`, `{}`? | ✅ Semua kemampuan `u64` ikut | ❌ Harus dibuat sendiri |
| Cocok untuk | Memperjelas maksud, menyingkat tipe panjang | Mencegah tertukar antara nilai yang mirip |

### ⚠️ Kesalahan umum
| Masalah | Penyebab | Perbaikan |
|---|---|---|
| Mengira alias mencegah salah campur | Alias hanya nama lain, `Rupiah` dan `Gram` tetap `u64` | Pakai newtype kalau butuh perlindungan |
| `type rupiah = u64;` | Warning `type rupiah should have an upper camel case name` | `type Rupiah = u64;` |
| `type Rupiah = u64` tanpa `;` | `expected ;, found keyword fn` | Akhiri dengan `;` |
| `let h: Rupiah = Rupiah(15_000);` padahal `Rupiah` alias | `E0423 cannot find function, tuple struct or tuple variant Rupiah in this scope` | Untuk alias tulis `15_000` saja. Kurung hanya untuk newtype |
| Newtype dijumlahkan langsung `a + b` | `E0369 cannot add Rupiah to Rupiah` | Buat method sendiri, misalnya `a.tambah(&b)`, atau pakai `a.0 + b.0` |

### ✍️ Latihan mini
1. Buat `type Detik = u64;` dan function `ke_menit(d: Detik) -> Detik`. Tes dengan `assert_eq!(ke_menit(180), 3);`.
2. Buat `type Rupiah = u64;` dan `type Gram = u64;`. Tulis kode yang **salah** menjumlahkan keduanya, jalankan, dan perhatikan bahwa compiler diam saja.
3. Ubah soal 2 menjadi newtype `struct Rupiah(u64);` dan `struct Gram(u64);`. Coba jumlahkan lagi dan baca error-nya.
4. Buat `type Warna = (u8, u8, u8);` dan function `campur(a: Warna, b: Warna) -> Warna` yang mengembalikan rata-rata setiap komponennya.

---

## 6. Rangkuman

| Topik | Inti |
|---|---|
| Struct | Tipe buatan sendiri dengan field bernama: `struct Mahasiswa { nama: String, umur: u32 }`. Nama tipe PascalCase |
| Instance | `Mahasiswa { nama: ..., umur: ... }`. Semua field wajib diisi, urutan bebas |
| Akses dan ubah | `m.nama`. Mengubah butuh `let mut` untuk **seluruh** instance |
| Field init shorthand | `Mahasiswa { nama, umur }` kalau nama variabel sama dengan nama field |
| Struct update | `Mahasiswa { nama: ..., ..lain }`. Field String ikut **pindah** dari `lain` |
| Debug | `#[derive(Debug)]` lalu `{:?}` (satu baris) atau `{:#?}` (rapi) |
| Tuple struct | `struct Warna(u8, u8, u8);`, akses `.0`. Isi sama tapi nama beda = tipe beda |
| Unit-like struct | `struct Kosong;`, tanpa field. Berguna di Day 9 |
| Field teks | Pakai `String`. `&str` di field butuh lifetime (Day 13) |
| Struct di function | Sama dengan ownership biasa: `T` (ambil), `&T` (lihat), `&mut T` (ubah) |
| Method | Function di dalam `impl Tipe { ... }`, parameter pertama `&self` / `&mut self` / `self` |
| Associated function | Di dalam `impl` tanpa `self`, dipanggil dengan `::`. Constructor biasanya `new` |
| `Self` | Nama lain tipe yang sedang di-`impl` |
| Method chaining | Method `mut self` yang mengembalikan `Self`: `Kopi::new("..").gula(2).pakai_es()` |
| Enum | "Salah satu dari": `enum Lampu { Merah, Kuning, Hijau }`. Varian bisa tanpa data, seperti tuple, atau seperti struct |
| `PartialEq` | `#[derive(PartialEq)]` supaya bisa `==`, dan dibutuhkan `assert_eq!` |
| `Option` | Enum bawaan pengganti `null`: `Some(nilai)` atau `None` |
| `match` | Cocokkan nilai dengan pola dari atas ke bawah. Wajib lengkap (E0004). Menghasilkan nilai |
| Pola | Literal, `_`, `a \| b`, `1..=5`, guard `if`, binding `x @ 1..=5`, destructuring tuple/struct/enum, `..` |
| `if let` / `let else` | Satu pola saja / bongkar atau keluar |
| `matches!` | Cek pola, hasilnya `bool` |
| Type alias | `type Rupiah = u64;`: nama lain, bukan tipe baru, tidak melindungi dari salah campur |
| Newtype | `struct Rupiah(u64);`: tipe baru sungguhan, dijaga compiler |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Apa beda **definisi struct** dan **instance**? Jelaskan dengan analogi formulir.
2. Kenapa `komang.umur = 22;` error kalau `komang` dibuat dengan `let komang = ...`? Bisakah hanya field `umur` yang dibuat `mut`?
3. Setelah `let budi = Mahasiswa { nama: ..., ..komang };`, field mana dari `komang` yang masih bisa dipakai, dan kenapa?
4. Kenapa field struct sebaiknya `String`, bukan `&str`?
5. Apa beda `&self`, `&mut self`, dan `self`? Berikan contoh method untuk masing-masing.
6. Apa beda `Rekening::new("Komang")` dan `rek.info()`? Kenapa yang satu pakai `::` dan yang lain pakai `.`?
7. Kapan kamu memilih enum dibanding struct?
8. Kenapa `match` pada enum sebaiknya menulis semua varian, bukan memakai `_`?
9. Apa hasil `match 'e' { 'a' | 'i' | 'u' | 'e' | 'o' => 1, 'a'..='z' => 2, _ => 3 }`, dan kenapa?
10. Kenapa `type Rupiah = u64; type Gram = u64;` tidak mencegah `harga + berat`? Bagaimana cara mencegahnya?

<details>
<summary>Lihat jawaban</summary>

1. Definisi struct adalah **cetakan** (formulir kosong) yang menentukan field apa saja beserta tipenya. Instance adalah **data nyata** yang dibuat dari cetakan itu (formulir yang sudah diisi, misalnya KTP Komang). Satu definisi bisa dipakai untuk banyak instance.
2. Karena variabel di Rust tidak bisa diubah kecuali memakai `mut`, dan aturan ini berlaku untuk **seluruh** instance. Rust tidak mengizinkan hanya sebagian field yang `mut`. Perbaikannya: `let mut komang = ...`.
3. Yang masih bisa dipakai: `komang.nama` (tidak diambil, karena `budi` punya `nama` sendiri) dan field bertipe Copy seperti `umur` dan `aktif` (disalin). Yang tidak bisa: field `String` yang diambil oleh `..komang`, seperti `kota`, karena kepemilikannya sudah **pindah** ke `budi`. `komang` juga tidak bisa dipakai secara utuh.
4. Karena `&str` adalah pinjaman. Struct yang menyimpan pinjaman butuh **lifetime** supaya Rust bisa memastikan pemilik aslinya masih ada (Day 13). Dengan `String`, struct **memiliki** datanya sendiri dan tidak bergantung pada siapa pun.
5. `&self` meminjam untuk melihat (contoh: `luas`, `info`). `&mut self` meminjam untuk mengubah, dan instance harus `mut` (contoh: `setor`, `tarik`). `self` mengambil kepemilikan, sehingga instance tidak bisa dipakai lagi setelahnya (contoh: `pakai` pada tiket, `lanjut` pada status pesanan).
6. `Rekening::new` adalah **associated function** (tidak punya `self`), jadi dipanggil dari nama **tipe** dengan `::`. `rek.info()` adalah **method** (punya `&self`), jadi dipanggil dari **instance** dengan titik, dan `rek` otomatis menjadi `self`.
7. Saat datanya berupa "salah satu dari beberapa pilihan" (ATAU), misalnya status, ukuran, metode pembayaran. Struct dipakai saat datanya "terdiri dari beberapa bagian sekaligus" (DAN).
8. Supaya saat ada varian baru ditambahkan, compiler langsung menunjukkan setiap `match` yang belum menanganinya (error E0004). Kalau memakai `_`, varian baru akan diam-diam masuk ke `_` dan bug-nya tidak ketahuan.
9. Hasilnya `1`. `'e'` cocok dengan dua pola, tapi `match` memeriksa dari atas ke bawah dan berhenti di pola **pertama** yang cocok, yaitu pola vokal.
10. Karena type alias hanyalah **nama lain**: bagi compiler, `Rupiah` dan `Gram` sama-sama `u64`. Untuk mencegahnya, pakai **newtype**: `struct Rupiah(u64);` dan `struct Gram(u64);`, sehingga keduanya menjadi tipe yang benar-benar berbeda.

</details>

---

## 7. Challenge

### 🟡 Persegi Panjang & Status Pesanan
Buat program di project `D08-Struct-Enum` yang terdiri dari dua bagian: sebuah **struct dengan method**, dan sebuah **enum dengan `match`**.

### Bagian A: `PersegiPanjang`
```rust
#[derive(Debug)]
struct PersegiPanjang {
    lebar: u32,
    tinggi: u32,
}
```
Buat di dalam `impl PersegiPanjang`:
| Nama | Jenis | Tugas |
|---|---|---|
| `persegi(sisi: u32) -> Self` | Associated function | Membuat persegi panjang yang lebar dan tingginya sama |
| `luas(&self) -> u32` | Method | `lebar * tinggi` |
| `keliling(&self) -> u32` | Method | `2 * (lebar + tinggi)` |
| `bisa_menampung(&self, lain: &PersegiPanjang) -> bool` | Method | `true` kalau `lain` muat di dalam `self` (lebar **dan** tinggi `self` lebih besar atau sama dengan milik `lain`) |

Di `main`, cetak minimal satu persegi panjang dengan `{:?}` dan satu dengan `{:#?}`.

### Bagian B: `StatusPesanan`
Status sebuah pesanan online di toko yang menjual satu produk: paket belajar Rust seharga Rp150.000.
```rust
type Rupiah = u64;

const HARGA_PAKET: Rupiah = 150_000;
const RESI: &str = "JNT-2026-0001";

enum StatusPesanan {
    Dibuat,
    Dibayar { jumlah: Rupiah },
    Dikirim(String), // isinya nomor resi
    Selesai,
    Dibatalkan { alasan: String },
}
```
Buat di dalam `impl StatusPesanan`:

**1. `deskripsi(&self) -> String`** dengan `match`, hasilnya:
| Status | Deskripsi |
|---|---|
| `Dibuat` | `Pesanan dibuat, menunggu pembayaran` |
| `Dibayar { jumlah: 150000 }` | `Sudah dibayar Rp150000` |
| `Dikirim("JNT-2026-0001")` | `Sedang dikirim, nomor resi JNT-2026-0001` |
| `Selesai` | `Pesanan selesai. Terima kasih!` |
| `Dibatalkan { alasan: "stok habis" }` | `Dibatalkan: stok habis` |

**2. `lanjut(self) -> StatusPesanan`** yang memindahkan pesanan ke langkah berikutnya:
| Status sekarang | Status berikutnya |
|---|---|
| `Dibuat` | `Dibayar { jumlah: HARGA_PAKET }` |
| `Dibayar { .. }` | `Dikirim(RESI.to_string())` |
| `Dikirim(..)` | `Selesai` |
| `Selesai` | Tetap `Selesai` |
| `Dibatalkan { .. }` | Tetap `Dibatalkan` dengan alasan yang sama |

### Contoh output
```
=== Persegi Panjang ===
PersegiPanjang { lebar: 120, tinggi: 60 }
PersegiPanjang {
    lebar: 80,
    tinggi: 80,
}
Luas meja     : 7200
Keliling meja : 360
Luas ubin     : 6400
Meja bisa menampung buku? true
Meja bisa menampung ubin? false

=== Status Pesanan ===
1. Pesanan dibuat, menunggu pembayaran
2. Sudah dibayar Rp150000
3. Sedang dikirim, nomor resi JNT-2026-0001
4. Pesanan selesai. Terima kasih!
5. Pesanan selesai. Terima kasih!
Dibatalkan: stok habis
Setelah lanjut: Dibatalkan { alasan: "stok habis" }
```
(Di contoh ini: meja 120 x 60, buku 20 x 30, dan ubin dibuat dengan `PersegiPanjang::persegi(80)`. Ubin tidak muat di meja karena tingginya 80, lebih dari 60.)

### Syarat
- `type Rupiah = u64;` dipakai (minimal di varian `Dibayar` dan konstanta harga)
- `deskripsi` dan `lanjut` **wajib** memakai `match`, dan tidak boleh ada error E0004
- Bagian status di `main` memakai loop: mulai dari `StatusPesanan::Dibuat`, cetak deskripsinya, lalu `status = status.lanjut();`, sebanyak 5 kali
- Minimal **6 unit test** di dalam `#[cfg(test)] mod tests`, misalnya:
  - `luas` dan `keliling` dari persegi panjang 5 x 3 adalah `15` dan `16`
  - `PersegiPanjang::persegi(4)` punya lebar dan tinggi `4`
  - Persegi panjang besar bisa menampung yang kecil, tapi tidak sebaliknya
  - Persegi panjang 10 x 2 **tidak** bisa menampung 3 x 5 (satu sisinya kebesaran)
  - `deskripsi` dari setiap status sesuai tabel
  - `Dibuat` setelah `lanjut()` tiga kali menjadi `Selesai`
  - `Dibatalkan` setelah `lanjut()` tetap `Dibatalkan`
- `cargo test` lulus semua
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**

### Petunjuk
- Supaya bisa membandingkan status dengan `assert_eq!`, enum perlu `#[derive(Debug, PartialEq)]` (bagian 3.4).
- Di `lanjut`, kamu tidak butuh isi `Dibayar` dan `Dikirim`. Abaikan dengan `Dibayar { .. }` dan `Dikirim(_)` (bagian 4.10).
- Untuk dua status terakhir (`Selesai` dan `Dibatalkan`) yang "tetap seperti semula", ingat bahwa pola variabel polos menangkap **apa saja** sekaligus menyimpannya. Arm seperti `lainnya => lainnya` mengembalikan status itu apa adanya. Karena `lanjut` menerima `self` (bukan `&self`), mengembalikannya tidak perlu `.clone()`.
- Untuk mengecek "masih `Dibatalkan`" di test tanpa peduli alasannya, `matches!(status, StatusPesanan::Dibatalkan { .. })` sangat praktis (bagian 4.15).
- `deskripsi` mengembalikan `String`. Untuk teks tetap pakai `String::from(...)`, untuk teks dengan data pakai `format!(...)`.

### Bonus
- Tambahkan method `batalkan(self, alasan: &str) -> StatusPesanan` yang hanya bisa membatalkan pesanan yang masih `Dibuat` atau `Dibayar`. Status lain dikembalikan apa adanya. Lengkapi dengan test.
- Tambahkan method `bisa_dibatalkan(&self) -> bool` memakai `matches!`.
- Tambahkan method `is_persegi(&self) -> bool` di `PersegiPanjang`.
- Ganti `type Rupiah = u64;` menjadi newtype `struct Rupiah(u64);`. Apa saja yang perlu diubah supaya program kembali jalan? Tulis jawabanmu sebagai komentar.

---

⬅️ **Sebelumnya: [Day 07: References, Borrowing & Slice](../D07-Borrowing-Slice/README.md)**

➡️ **Selanjutnya: [Day 09: Module, Crate & Trait](../D09-Module-Trait/README.md)**
