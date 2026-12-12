# 🦀 Day 07: References, Borrowing & Slice

> **Target hari ini:** kamu bisa **meminjamkan** data ke function tanpa memindahkan kepemilikannya (`&` dan `&mut`), paham aturan borrowing yang dijaga compiler, lalu bisa mengambil **sebagian** isi array atau teks dengan **slice**. Di akhir hari, kamu menaklukkan **Boss Minggu 1: Tebak Angka** 🎲.
>
> ⏱️ Perkiraan waktu: 5–6 jam. Ini hari yang **berat** 🔴, plus ada challenge besar. Sangat disarankan dipecah menjadi 2 hari: hari pertama bagian 1 (References dan Borrowing), hari kedua bagian 2, 3, dan challenge.

> 💡 Hari ini adalah "pasangan" dari Day 6. Kemarin kamu belajar siapa yang **memiliki** data. Hari ini kamu belajar cara **meminjam** data tanpa memilikinya. Kalau bagian ownership kemarin masih terasa samar, baca ulang bagian 2.4 (Move) dan 3.4 (Pola "kembalikan lagi") di Day 6 sebelum mulai.

## Daftar Isi
1. [References dan Borrowing](#1-references-dan-borrowing)
   - [1.1 Mengingat masalah kemarin](#11-mengingat-masalah-kemarin)
   - [1.2 Membuat reference](#12-membuat-reference)
   - [1.3 Mengirim reference ke function](#13-mengirim-reference-ke-function)
   - [1.4 Reference biasa hanya untuk melihat](#14-reference-biasa-hanya-untuk-melihat)
   - [1.5 Mutable reference](#15-mutable-reference)
   - [1.6 Aturan borrowing](#16-aturan-borrowing)
   - [1.7 Pinjaman berakhir saat terakhir dipakai](#17-pinjaman-berakhir-saat-terakhir-dipakai)
   - [1.8 Dangling reference](#18-dangling-reference)
   - [1.9 Method otomatis meminjam](#19-method-otomatis-meminjam)
   - [1.10 Dereference dengan tanda bintang](#110-dereference-dengan-tanda-bintang)
   - [1.11 Memiliki vs meminjam vs meminjam untuk mengubah](#111-memiliki-vs-meminjam-vs-meminjam-untuk-mengubah)
2. [Slice](#2-slice)
   - [2.1 Membuat slice dari array](#21-membuat-slice-dari-array)
   - [2.2 Bentuk-bentuk range](#22-bentuk-bentuk-range)
   - [2.3 Tipe slice](#23-tipe-slice)
   - [2.4 Function yang menerima slice](#24-function-yang-menerima-slice)
   - [2.5 Membaca isi slice dengan for](#25-membaca-isi-slice-dengan-for)
   - [2.6 Mutable slice](#26-mutable-slice)
   - [2.7 Method slice yang berguna](#27-method-slice-yang-berguna)
   - [2.8 Slice di luar batas](#28-slice-di-luar-batas)
3. [String Slice](#3-string-slice)
   - [3.1 Memotong String](#31-memotong-string)
   - [3.2 Ternyata str adalah string slice](#32-ternyata-str-adalah-string-slice)
   - [3.3 Contoh klasik: kata pertama](#33-contoh-klasik-kata-pertama)
   - [3.4 Kenapa slice lebih aman](#34-kenapa-slice-lebih-aman)
   - [3.5 Jebakan UTF-8: index byte](#35-jebakan-utf-8-index-byte)
   - [3.6 Cara aman memotong teks](#36-cara-aman-memotong-teks)
   - [3.7 Parameter str lebih baik daripada String](#37-parameter-str-lebih-baik-daripada-string)
   - [3.8 Mengembalikan teks tetap dari function](#38-mengembalikan-teks-tetap-dari-function)
   - [3.9 Peta tipe hari ini](#39-peta-tipe-hari-ini)
4. [Rangkuman](#4-rangkuman)
5. [Challenge](#5-challenge)

---

## 1. References dan Borrowing

### 🤔 Apa itu?
**Borrowing** artinya **meminjam**. Alat untuk meminjam disebut **reference** (rujukan), dan ditulis dengan tanda **`&`**.

Bayangkan Komang punya buku resep kesayangan. Budi ingin membaca satu resep.
- **Move** (Day 6): Komang **memberikan** bukunya ke Budi. Sekarang buku itu milik Budi, Komang tidak punya lagi.
- **Clone** (Day 6): Komang **memfotokopi** seluruh buku untuk Budi. Bisa, tapi boros kertas.
- **Borrow** (hari ini): Komang **meminjamkan** bukunya. Budi membaca, lalu mengembalikannya. Buku tetap milik Komang.

Itulah yang dilakukan `&`: "aku pinjamkan datanya, tapi kepemilikannya tetap di aku".

### Istilah baru hari ini
| Istilah | Arti sederhana |
|---|---|
| **Reference** | "Tanda pinjam" yang menunjuk ke sebuah data tanpa memilikinya. Ditulis `&nama` |
| **Borrowing** | Kegiatan membuat reference, yaitu meminjam data |
| **Immutable reference** (`&`) | Pinjaman untuk **melihat saja**. Isi data tidak boleh diubah |
| **Mutable reference** (`&mut`) | Pinjaman untuk **mengubah** isi data |
| **Dereference** (`*`) | "Buka" reference untuk sampai ke nilai aslinya |
| **Dangling reference** | Reference yang menunjuk ke data yang sudah dibuang. Rust **melarang** ini |
| **Slice** | Reference ke **sebagian** isi array atau teks (bagian 2 dan 3) |
| **Borrow checker** | Bagian dari compiler Rust yang memeriksa semua aturan pinjam-meminjam |

> 💡 Kamu sebenarnya sudah memakai `&` beberapa kali: `&str` (Day 4), `nilai.contains(&95)` (Day 3), dan `read_line(&mut input)` (Day 5). Hari ini semuanya akan masuk akal.

### 1.1 Mengingat masalah kemarin
Di Day 6 bagian 3.4, kita membuat function yang hanya ingin **menghitung panjang** sebuah String. Karena mengirim `String` berarti **move**, kita terpaksa mengembalikan String-nya lagi dalam tuple:
```rust
fn hitung_panjang(teks: String) -> (String, usize) {
    let panjang = teks.len();
    (teks, panjang) // kembalikan teks-nya juga, supaya bisa dipakai lagi
}
```
Repot sekali. Sekarang lihat versi dengan **borrowing**:
```rust
fn hitung_panjang(teks: &String) -> usize {
    teks.len()
}

fn main() {
    let kalimat = String::from("Belajar Rust di Bali");
    let panjang = hitung_panjang(&kalimat);
    println!("'{kalimat}' panjangnya {panjang} huruf");
}
```
Output:
```
'Belajar Rust di Bali' panjangnya 20 huruf
```
Hanya **dua** perubahan kecil:
| Tempat | Sebelum (Day 6) | Sesudah (hari ini) | Artinya |
|---|---|---|---|
| Tipe parameter | `teks: String` | `teks: &String` | "Function ini hanya **meminjam** String, tidak memilikinya" |
| Saat memanggil | `hitung_panjang(kalimat)` | `hitung_panjang(&kalimat)` | "Aku **pinjamkan** `kalimat`, bukan aku serahkan" |

Tidak ada tuple, tidak ada "tangkap kembali", dan `kalimat` tetap bisa dipakai sesudahnya karena kepemilikannya **tidak pernah pindah**.

> 💡 Kalau kamu menjalankan `cargo clippy` pada contoh ini, clippy menyarankan `&str` sebagai ganti `&String`. Itu bukan error. Alasannya dibahas di bagian 3.7. Untuk bagian 1, kita pakai `&String` dulu supaya lebih mudah dipahami.

### 1.2 Membuat reference
Reference tidak hanya untuk function. Kamu bisa membuatnya di mana saja dengan `&`:
```rust
fn main() {
    let nama = String::from("Komang");
    let pinjam = &nama;

    println!("nama   = {nama}");
    println!("pinjam = {pinjam}");
    println!("Panjang lewat pinjaman: {}", pinjam.len());
}
```
Output:
```
nama   = Komang
pinjam = Komang
Panjang lewat pinjaman: 6
```
`let pinjam = &nama;` dibaca: "`pinjam` adalah reference ke `nama`". Tipe `pinjam` adalah `&String` (dibaca "reference ke String").

### Seperti apa di memori?
Ingat analogi Day 6: `nama` memegang **kunci** rumah di heap. Reference **tidak** memegang kunci. Reference hanya **mencatat alamat** tempat `nama` berada. Seperti menulis alamat rumah teman di kertas: kamu tahu cara ke sana, bisa berkunjung, tapi rumah itu tetap bukan milikmu.
```
   STACK                                        HEAP
   pinjam: [ ptr ] ──┐
                     ▼
   nama:   [ ptr | len 6 | cap 6 ] ─────▶ | K | o | m | a | n | g |
```
- `nama` adalah **pemilik**. Saat `nama` keluar dari scope, rumah di heap dibongkar (drop).
- `pinjam` hanya **menunjuk** ke `nama`. Saat `pinjam` keluar dari scope, **tidak ada** yang dibongkar, karena ia memang bukan pemilik.

Karena reference bukan pemilik, membuat reference **tidak** memindahkan apa pun. Itulah kenapa `nama` masih bisa dicetak di baris berikutnya.

### 1.3 Mengirim reference ke function
Ingat tiga function merepotkan dari Day 6 bagian 3.4? Dengan borrowing, semuanya jadi pendek dan jujur. Function yang hanya **melihat** cukup **meminjam**:
```rust
fn hitung_panjang(teks: &String) -> usize {
    teks.len()
}

fn hitung_spasi(teks: &String) -> usize {
    teks.matches(' ').count()
}

fn ada_kata_rust(teks: &String) -> bool {
    teks.contains("Rust")
}

fn main() {
    let kalimat = String::from("Belajar Rust di Bali");
    let panjang = hitung_panjang(&kalimat);
    let spasi = hitung_spasi(&kalimat);
    let ada_rust = ada_kata_rust(&kalimat);
    println!("{kalimat}");
    println!("Panjang: {panjang}, spasi: {spasi}, ada kata Rust: {ada_rust}");
}
```
Output:
```
Belajar Rust di Bali
Panjang: 20, spasi: 3, ada kata Rust: true
```
Bandingkan dengan versi Day 6: tidak ada lagi `let (kalimat, panjang) = ...`. Setiap function mengembalikan **hanya** yang memang ingin dikembalikan.

Contoh loop dari Day 6 bagian 3.5 juga tidak butuh `.clone()` lagi:
```rust
fn cetak(teks: &String) {
    println!("{teks}");
}

fn main() {
    let pesan = String::from("halo");
    for _ in 0..3 {
        cetak(&pesan); // pinjamkan, jangan serahkan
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
Tiga kali dipinjam, tiga kali dikembalikan. Tidak ada rumah baru yang dibangun di heap, jadi jauh lebih hemat daripada `.clone()`.

### Apa yang terjadi langkah demi langkah?
```
1. let pesan = String::from("halo");   pesan 🔑 ──▶ 🏠 "halo"
2. cetak(&pesan);                      teks 📝 (alamat pesan) dipinjamkan ke cetak
3. cetak selesai, sampai di }          teks keluar dari scope → hanya catatan alamatnya yang hilang
                                       🏠 TIDAK dibongkar, karena teks bukan pemilik
4. println!("{pesan}");                pesan masih pemilik → aman ✅
```

### ⚠️ Lupa menulis `&` saat memanggil
Kalau parameternya `&String` tapi kamu mengirim `String`, tipenya tidak cocok:
```rust
fn cetak(teks: &String) {
    println!("{teks}");
}

fn main() {
    let pesan = String::from("halo");
    cetak(pesan);
}
```
```
error[E0308]: mismatched types
 --> src/main.rs:7:11
  |
7 |     cetak(pesan);
  |     ----- ^^^^^ expected `&String`, found `String`
  |     |
  |     arguments to this function are incorrect
  |
note: function defined here
 --> src/main.rs:1:4
  |
1 | fn cetak(teks: &String) {
  |    ^^^^^ -------------
help: consider borrowing here
  |
7 |     cetak(&pesan);
  |           +
```
`expected &String, found String` artinya "aku minta **pinjaman**, tapi kamu memberi **barangnya**". Bagian `help` langsung memberi jawabannya: tambahkan `&`.

> 💡 Rust sengaja membuatmu menulis `&` di **dua** tempat (di parameter dan saat memanggil). Dengan begitu, siapa pun yang membaca `cetak(&pesan)` langsung tahu: "oh, `pesan` hanya dipinjamkan, masih bisa dipakai sesudahnya".

### 1.4 Reference biasa hanya untuk melihat
Bagaimana kalau function yang meminjam mencoba **mengubah** isinya?
```rust
fn tambah_gelar(nama: &String) {
    nama.push_str(", S.Kom.");
}

fn main() {
    let nama = String::from("Komang Apriana");
    tambah_gelar(&nama);
    println!("{nama}");
}
```
```
error[E0596]: cannot borrow `*nama` as mutable, as it is behind a `&` reference
 --> src/main.rs:2:5
  |
2 |     nama.push_str(", S.Kom.");
  |     ^^^^ `nama` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn tambah_gelar(nama: &mut String) {
  |                        +++
```
| Bagian error | Artinya |
|---|---|
| `cannot borrow *nama as mutable` | "Tidak bisa meminjam isi `nama` untuk **diubah**" |
| `as it is behind a & reference` | "Karena `nama` hanya pinjaman **biasa** (`&`)" |
| `help: consider changing this to be a mutable reference` | "Kalau memang ingin mengubah, jadikan pinjamannya `&mut`" |

Kembali ke analogi buku: Budi meminjam buku resep untuk **dibaca**. Budi tidak boleh mencoret-coret buku itu. Reference biasa (`&`) disebut juga **immutable reference** (pinjaman tidak bisa mengubah), sama seperti variabel tanpa `mut` di Day 2.

### 1.5 Mutable reference
Kalau function **memang perlu mengubah** data milik orang lain, pakai **`&mut`** (*mutable reference*):
```rust
fn tambah_gelar(nama: &mut String) {
    nama.push_str(", S.Kom.");
}

fn main() {
    let mut nama = String::from("Komang Apriana");
    tambah_gelar(&mut nama);
    println!("{nama}");
}
```
Output:
```
Komang Apriana, S.Kom.
```
Bandingkan dengan versi Day 6 bagian 3.3:
| | Day 6 (move lalu kembalikan) | Day 7 (`&mut`) |
|---|---|---|
| Definisi | `fn tambah_gelar(mut nama: String) -> String` | `fn tambah_gelar(nama: &mut String)` |
| Memanggil | `let nama = tambah_gelar(nama);` | `tambah_gelar(&mut nama);` |
| Kepemilikan | Pindah ke function, lalu dikembalikan | Tidak pernah pindah |

Ada **tiga** tempat yang wajib ditulis:
1. `let mut nama`: variabelnya sendiri harus `mut`. Kamu tidak bisa meminjamkan "izin mengubah" kalau kamu sendiri tidak punya izin itu.
2. `nama: &mut String` di parameter: "function ini meminjam untuk mengubah".
3. `&mut nama` saat memanggil: "aku izinkan function ini mengubah `nama`".

> 💡 Sekarang `read_line(&mut input)` dari Day 5 masuk akal: `read_line` meminjam `input` untuk **mengubah** isinya (mengisi ketikan user ke dalamnya). Itu juga sebabnya `input` harus `let mut`.

### ⚠️ Lupa `mut` di variabel
```rust
fn tambah_gelar(nama: &mut String) {
    nama.push_str(", S.Kom.");
}

fn main() {
    let nama = String::from("Komang Apriana");
    tambah_gelar(&mut nama);
    println!("{nama}");
}
```
```
error[E0596]: cannot borrow `nama` as mutable, as it is not declared as mutable
 --> src/main.rs:7:18
  |
7 |     tambah_gelar(&mut nama);
  |                  ^^^^^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
6 |     let mut nama = String::from("Komang Apriana");
  |         +++
```
`as it is not declared as mutable` artinya "variabel `nama` tidak dibuat dengan `mut`". Perbaikannya sesuai `help`: `let mut nama`.

### ⚠️ Lupa `mut` saat memanggil
```rust
fn tambah_gelar(nama: &mut String) {
    nama.push_str(", S.Kom.");
}

fn main() {
    let mut nama = String::from("Komang Apriana");
    tambah_gelar(&nama);
    println!("{nama}");
}
```
```
error[E0308]: mismatched types
 --> src/main.rs:7:18
  |
7 |     tambah_gelar(&nama);
  |     ------------ ^^^^^ types differ in mutability
  |     |
  |     arguments to this function are incorrect
  |
  = note: expected mutable reference `&mut String`
                     found reference `&String`
note: function defined here
 --> src/main.rs:1:4
  |
1 | fn tambah_gelar(nama: &mut String) {
  |    ^^^^^^^^^^^^ -----------------
```
`types differ in mutability` artinya "jenis pinjamannya berbeda": function minta `&mut String`, kamu memberi `&String`. Perbaikannya: `tambah_gelar(&mut nama);`.

### 1.6 Aturan borrowing
Sekarang bagian terpenting hari ini. Rust punya **dua aturan** pinjam-meminjam yang selalu diperiksa compiler (bagian compiler ini disebut **borrow checker**):

> **Aturan 1:** Pada satu waktu, kamu boleh punya **banyak** reference biasa (`&`) **ATAU** **satu** mutable reference (`&mut`). Tidak boleh dua-duanya sekaligus.
>
> **Aturan 2:** Reference harus **selalu valid**. Reference tidak boleh hidup lebih lama daripada data yang dipinjamnya (bagian 1.8).

### Analogi: buku tulis di kelas
Bayangkan Komang punya satu buku catatan.
- **Banyak pembaca boleh sekaligus.** Budi, Ayu, dan Made boleh membaca buku itu bersamaan. Membaca tidak mengubah apa-apa, jadi aman.
- **Penulis harus sendirian.** Kalau Budi sedang **menulis** di buku itu, tidak boleh ada orang lain yang ikut menulis (tulisannya bisa saling menimpa) dan tidak boleh ada yang membaca (bisa membaca kalimat yang baru setengah ditulis).

| Situasi | Boleh? | Kenapa |
|---|---|---|
| Banyak `&` sekaligus | ✅ | Semua hanya membaca, tidak ada yang bisa rusak |
| Satu `&mut` saja | ✅ | Hanya satu penulis, tidak ada yang terganggu |
| Dua `&mut` sekaligus | ❌ E0499 | Dua penulis bisa saling menimpa |
| `&` dan `&mut` sekaligus | ❌ E0502 | Pembaca bisa melihat data yang sedang berubah |

### ✅ Banyak reference biasa: boleh
```rust
fn main() {
    let teks = String::from("halo");
    let a = &teks;
    let b = &teks;
    let c = &teks;
    println!("{a}, {b}, {c}, dan pemiliknya: {teks}");
}
```
Output:
```
halo, halo, halo, dan pemiliknya: halo
```

### ❌ Dua `&mut` sekaligus: E0499
```rust
fn main() {
    let mut teks = String::from("halo");
    let a = &mut teks;
    let b = &mut teks;
    a.push_str(" dunia");
    b.push_str("!");
    println!("{teks}");
}
```
```
error[E0499]: cannot borrow `teks` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let a = &mut teks;
  |             --------- first mutable borrow occurs here
4 |     let b = &mut teks;
  |             ^^^^^^^^^ second mutable borrow occurs here
5 |     a.push_str(" dunia");
  |     - first borrow later used here
```
| Bagian error | Artinya |
|---|---|
| `cannot borrow teks as mutable more than once at a time` | "Tidak boleh meminjam `teks` untuk diubah **lebih dari sekali** dalam waktu yang sama" |
| `first mutable borrow occurs here` | Pinjaman `&mut` pertama dibuat di sini (`a`) |
| `second mutable borrow occurs here` | Pinjaman `&mut` kedua dibuat di sini (`b`), padahal `a` masih aktif |
| `first borrow later used here` | Buktinya: `a` masih dipakai di baris 5. Jadi kedua pinjaman benar-benar aktif bersamaan |

### ❌ `&` dan `&mut` sekaligus: E0502
```rust
fn main() {
    let mut teks = String::from("halo");
    let baca = &teks;
    let tulis = &mut teks;
    tulis.push_str(" dunia");
    println!("{baca}");
}
```
```
error[E0502]: cannot borrow `teks` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:17
  |
3 |     let baca = &teks;
  |                ----- immutable borrow occurs here
4 |     let tulis = &mut teks;
  |                 ^^^^^^^^^ mutable borrow occurs here
5 |     tulis.push_str(" dunia");
6 |     println!("{baca}");
  |                ---- immutable borrow later used here
```
Artinya: "Tidak bisa meminjam `teks` untuk diubah, karena `teks` **sedang dipinjam untuk dibaca** (oleh `baca`), dan `baca` masih dipakai di baris 6".

Kenapa ini berbahaya? `baca` mengira isinya `"halo"`. Kalau `tulis` boleh mengubahnya diam-diam, `baca` akan "terkejut". Pada kasus yang lebih rumit (misalnya String yang pindah ke rumah baru yang lebih besar di heap saat ditambah), `baca` bisa menunjuk ke rumah lama yang sudah dibongkar. Rust mencegah semua itu **sebelum** program dijalankan.

### ❌ Memakai pemilik saat ada `&mut` aktif: juga E0502
Pemiliknya sendiri pun tidak boleh membaca, selama ada pinjaman `&mut` yang masih aktif:
```rust
fn main() {
    let mut skor = String::from("10");
    let ubah = &mut skor;
    println!("{skor}");
    ubah.push('0');
}
```
```
error[E0502]: cannot borrow `skor` as immutable because it is also borrowed as mutable
 --> src/main.rs:4:16
  |
3 |     let ubah = &mut skor;
  |                --------- mutable borrow occurs here
4 |     println!("{skor}");
  |                ^^^^ immutable borrow occurs here
5 |     ubah.push('0');
  |     ---- mutable borrow later used here
```
Perhatikan: `println!` juga **meminjam** (`immutable borrow occurs here`). Komang sudah meminjamkan bukunya ke Budi untuk ditulisi. Selama Budi masih menulis, Komang pun harus menunggu.

### 1.7 Pinjaman berakhir saat terakhir dipakai
Setelah melihat error-error di atas, mungkin kamu khawatir: "berarti setelah membuat `&`, aku tidak bisa membuat `&mut` sampai akhir scope?" Tidak. Pinjaman **berakhir di tempat terakhir ia dipakai**, bukan di `}`.
```rust
fn main() {
    let mut teks = String::from("halo");

    let baca1 = &teks;
    let baca2 = &teks;
    println!("{baca1} dan {baca2}"); // terakhir kali baca1 dan baca2 dipakai

    let tulis = &mut teks; // boleh, karena pinjaman baca sudah selesai
    tulis.push_str(" dunia");

    println!("{teks}");
}
```
Output:
```
halo dan halo
halo dunia
```
Kenapa ini lolos, padahal di contoh E0502 tidak? Bedanya ada di **urutan**:
```
Baris                          baca1/baca2      tulis
let baca1 = &teks;             ● mulai
let baca2 = &teks;             │
println!("{baca1} {baca2}");   ● selesai (terakhir dipakai)
let tulis = &mut teks;                          ● mulai
tulis.push_str(" dunia");                       ● selesai
println!("{teks}");            (tidak ada pinjaman aktif, pemilik bebas memakai)
```
Masa aktif pinjaman baca dan pinjaman tulis **tidak bertumpuk**, jadi tidak ada aturan yang dilanggar. Di contoh E0502, `println!("{baca}")` ada **setelah** `tulis` dibuat, jadi masa aktifnya bertumpuk.

> 💡 Fitur "pinjaman berakhir di pemakaian terakhir" ini punya nama resmi: **NLL** (*Non-Lexical Lifetimes*). Kamu tidak perlu menghafal namanya. Cukup ingat: **yang penting bukan di mana reference dibuat, tapi sampai kapan ia masih dipakai.**

### Cara membaca error borrowing
Hampir semua error borrowing punya tiga penanda yang sama. Cari ketiganya:
1. **Di mana pinjaman pertama dibuat** (`first ... borrow occurs here` atau `immutable borrow occurs here`)
2. **Di mana pinjaman kedua yang bentrok dibuat** (yang ditandai `^^^^`)
3. **Di mana pinjaman pertama masih dipakai** (`later used here`)

Untuk memperbaikinya, biasanya cukup **ubah urutannya**: selesaikan dulu semua pemakaian pinjaman pertama, baru buat pinjaman kedua.

### 1.8 Dangling reference
**Dangling reference** adalah reference yang menunjuk ke data yang **sudah dibuang**. Seperti menyimpan alamat rumah yang sudah dibongkar: kamu datang ke alamat itu, dan rumahnya sudah tidak ada. Di bahasa seperti C, ini sumber bug yang sangat berbahaya. Di Rust, ini **tidak bisa terjadi**, karena compiler menolaknya.

Contoh: function yang membuat String lalu mengembalikan **reference**-nya:
```rust
fn buat_salam() -> &String {
    let salam = String::from("Halo!");
    &salam
}

fn main() {
    let s = buat_salam();
    println!("{s}");
}
```
```
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:20
  |
1 | fn buat_salam() -> &String {
  |                    ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
  |
1 | fn buat_salam() -> &'static String {
  |                     +++++++
help: instead, you are more likely to want to return an owned value
  |
1 - fn buat_salam() -> &String {
1 + fn buat_salam() -> String {
  |
```
Pesannya menyebut **lifetime** (masa hidup sebuah reference). Detail lifetime ada di Day 13. Untuk sekarang, fokus ke kalimat ini:

> `this function's return type contains a borrowed value, but there is no value for it to be borrowed from`
>
> "Function ini mengembalikan **pinjaman**, tapi **tidak ada** data yang bisa dipinjam."

Kenapa tidak ada? Lihat yang terjadi kalau Rust mengizinkannya:
```
1. buat_salam() membuat salam 🔑 ──▶ 🏠 "Halo!"
2. &salam dikembalikan (alamat 🏠)
3. buat_salam selesai, sampai di } → salam keluar dari scope → 🏠 dibongkar!
4. s di main memegang alamat 🏠 yang sudah tidak ada → dangling reference 💥
```
Perbaikannya ada di `help` yang terakhir: kembalikan **String-nya** (kepemilikan), bukan pinjamannya. Kepemilikan pindah ke pemanggil, jadi rumahnya tidak dibongkar (persis seperti Day 6 bagian 3.3).
```rust
fn buat_salam() -> String {
    String::from("Halo!")
}

fn main() {
    let s = buat_salam();
    println!("{s}");
}
```
Output:
```
Halo!
```

> 💡 Aturan praktis: function yang **membuat** data baru di dalamnya harus mengembalikan data itu sebagai **pemilik** (`String`), bukan sebagai pinjaman (`&String`). Function hanya boleh mengembalikan pinjaman dari data yang **dipinjamkan kepadanya** (contohnya di bagian 3.3), atau dari teks tetap yang hidup selamanya (bagian 3.8).

Abaikan saran `'static` yang pertama di error itu. Compiler sendiri bilang saran itu `uncommon` (jarang dipakai) untuk kasus seperti ini.

### 1.9 Method otomatis meminjam
Di Day 6, kamu memakai `nama.len()` dan `nama.to_uppercase()` tanpa `&`, dan `nama` tidak pindah. Kenapa? Karena saat memanggil **method** (function yang dipanggil dengan titik, seperti `.len()`), Rust **otomatis** membuat reference untukmu.
```rust
fn main() {
    let mut kota = String::from("Denpasar");

    println!("{}", kota.len()); // Rust otomatis meminjam: &kota
    println!("{}", String::len(&kota)); // ini yang sebenarnya terjadi

    kota.push_str(", Bali"); // Rust otomatis meminjam: &mut kota
    println!("{kota}");
}
```
Output:
```
8
8
Denpasar, Bali
```
| Kamu menulis | Yang sebenarnya terjadi | Jenis pinjaman |
|---|---|---|
| `kota.len()` | `String::len(&kota)` | `&` (hanya melihat) |
| `kota.contains("Bali")` | `String` dipinjam dengan `&` | `&` (hanya melihat) |
| `kota.push_str(", Bali")` | `String::push_str(&mut kota, ", Bali")` | `&mut` (mengubah) |
| `kota.clear()` | `String` dipinjam dengan `&mut` | `&mut` (mengubah) |

Karena `push_str` butuh `&mut`, variabelnya tetap harus `mut`:
```rust
fn main() {
    let kota = String::from("Denpasar");
    kota.push_str(", Bali");
    println!("{kota}");
}
```
```
error[E0596]: cannot borrow `kota` as mutable, as it is not declared as mutable
 --> src/main.rs:3:5
  |
3 |     kota.push_str(", Bali");
  |     ^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
2 |     let mut kota = String::from("Denpasar");
  |         +++
```
Kode error-nya sama dengan "lupa `mut` di variabel" di bagian 1.5: E0596. Sekarang kamu tahu kenapa namanya `cannot borrow`: `push_str` diam-diam **meminjam** `kota` dengan `&mut`.

> 💡 `println!` juga otomatis meminjam. Itulah kenapa `println!("{nama}")` tidak pernah memindahkan `nama`.

### 1.10 Dereference dengan tanda bintang
Sejauh ini kita meminjam `String`. Bagaimana kalau ingin function yang **mengubah angka** milik pemanggil?

Ingat dari Day 6: angka dikirim sebagai **salinan** (Copy). Mengubah salinan tidak mengubah aslinya:
```rust
fn tambah_satu_salah(mut angka: i32) {
    angka += 1;
}

fn tambah_satu(angka: &mut i32) {
    *angka += 1;
}

fn main() {
    let mut a = 10;
    tambah_satu_salah(a);
    println!("setelah tambah_satu_salah: {a}");

    tambah_satu(&mut a);
    println!("setelah tambah_satu: {a}");
}
```
Output:
```
setelah tambah_satu_salah: 10
setelah tambah_satu: 11
```
(Compiler juga memberi warning `value assigned to angka is never read` untuk `tambah_satu_salah`. Itu petunjuk bahwa perubahannya memang tidak ke mana-mana.)

Perhatikan **`*angka`** di `tambah_satu`. Tanda `*` disebut **dereference** (dibaca "deref"): artinya "pergi ke alamat yang ditunjuk, lalu pakai **nilai** yang ada di sana".

Analogi: `angka` adalah **kertas berisi alamat** rumah. `angka += 1` sama dengan mencoba menambahkan 1 ke **kertasnya**, yang tidak masuk akal. `*angka += 1` artinya "datangi alamat itu, lalu tambahkan 1 ke **isi rumahnya**".
```
angka: [ alamat ] ──▶ a: [ 10 ]
*angka += 1        →  a: [ 11 ]
```

Contoh lain, termasuk `&mut` yang dibuat dengan `let`:
```rust
fn tambah_satu(angka: &mut i32) {
    *angka += 1;
}

fn main() {
    let mut skor = 10;
    tambah_satu(&mut skor);
    tambah_satu(&mut skor);
    println!("skor = {skor}");

    let mut nyawa = 3;
    let r = &mut nyawa;
    *r -= 1;
    println!("nyawa = {nyawa}");
}
```
Output:
```
skor = 12
nyawa = 2
```

### ⚠️ Lupa `*`
```rust
fn tambah_satu(angka: &mut i32) {
    angka += 1;
}

fn main() {
    let mut skor = 10;
    tambah_satu(&mut skor);
    println!("skor = {skor}");
}
```
```
error[E0368]: binary assignment operation `+=` cannot be applied to type `&mut i32`
 --> src/main.rs:2:5
  |
2 |     angka += 1;
  |     -----^^^^^
  |     |
  |     cannot use `+=` on type `&mut i32`
  |
help: `+=` can be used on `i32` if you dereference the left-hand side
  |
2 |     *angka += 1;
  |     +
```
Artinya: "`+=` tidak bisa dipakai pada **reference** (`&mut i32`). Tapi bisa dipakai pada `i32`, kalau kamu men-*dereference* sisi kirinya". Jawabannya ada di `help`: tambahkan `*`.

### Kapan `*` wajib, kapan tidak?
Rust cukup pintar di banyak tempat, jadi kamu tidak selalu perlu menulis `*`:
```rust
fn main() {
    let x = 5;
    let r = &x;

    println!("r = {r}"); // println! otomatis menampilkan isinya
    println!("*r + 1 = {}", *r + 1);

    if *r == 5 {
        println!("r menunjuk ke angka 5");
    }
}
```
Output:
```
r = 5
*r + 1 = 6
r menunjuk ke angka 5
```
Tapi kalau `*` dihapus dari `if *r == 5`:
```rust
fn main() {
    let x = 5;
    let r = &x;
    if r == 5 {
        println!("r menunjuk ke angka 5");
    }
}
```
```
error[E0277]: can't compare `&{integer}` with `{integer}`
 --> src/main.rs:4:10
  |
4 |     if r == 5 {
  |          ^^ no implementation for `&{integer} == {integer}`
  |
  = help: the trait `PartialEq<{integer}>` is not implemented for `&{integer}`
help: consider dereferencing here
  |
4 |     if *r == 5 {
  |        +
```
`can't compare &{integer} with {integer}` artinya "tidak bisa membandingkan **reference ke angka** dengan **angka**". Membandingkan kertas alamat dengan angka tidak masuk akal, jadi bukalah dulu kertasnya dengan `*`.

| Situasi | Perlu `*`? |
|---|---|
| Mencetak dengan `println!` | Tidak, otomatis |
| Memanggil method (`.len()`, `.push_str()`) | Tidak, otomatis |
| Mengubah angka lewat `&mut` (`*x += 1`, `*x = 0`) | **Ya** |
| Membandingkan reference dengan nilai biasa (`*r == 5`) | **Ya** |

> 💡 Tidak perlu menghafal tabel ini. Kalau lupa `*`, compiler hampir selalu memberi `help: consider dereferencing`. Ikuti saja sarannya.

### 1.11 Memiliki vs meminjam vs meminjam untuk mengubah
Ini tabel paling penting dari bagian 1. Setiap kali membuat function, tanyakan: **"Apa yang perlu dilakukan function ini terhadap datanya?"**

| | Memiliki | Meminjam | Meminjam untuk mengubah |
|---|---|---|---|
| Tipe parameter | `String` | `&String` (lebih baik `&str`, bagian 3.7) | `&mut String` |
| Cara memanggil | `f(nama)` | `f(&nama)` | `f(&mut nama)` |
| Variabel asli harus `mut`? | Tidak | Tidak | **Ya** |
| Bisa membaca? | ✅ | ✅ | ✅ |
| Bisa mengubah? | ✅ (kalau parameternya `mut`) | ❌ | ✅ |
| Variabel asli masih bisa dipakai sesudahnya? | ❌ (sudah pindah) | ✅ | ✅ |
| Berapa banyak sekaligus? | Hanya satu pemilik | Banyak | Hanya satu |
| Analogi | Memberikan buku | Meminjamkan buku untuk dibaca | Meminjamkan buku untuk ditulisi |
| Contoh | Menyimpan data ke daftar (Day 12) | Mencetak, menghitung panjang | Menambah gelar, mengisi input |

Urutan pilihan yang disarankan:
1. Cukup **melihat**? → `&` (paling sering)
2. Perlu **mengubah** milik pemanggil? → `&mut`
3. Perlu **memiliki** (menyimpan atau memakai habis)? → tanpa `&`

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `cetak(pesan)` padahal parameternya `&String` | `E0308 expected &String, found String` | Tambahkan `&`: `cetak(&pesan)` |
| Mengubah data lewat `&String` | `E0596 cannot borrow *nama as mutable, as it is behind a & reference` | Ganti parameternya menjadi `&mut String` |
| `&mut nama` padahal `let nama` tanpa `mut` | `E0596 cannot borrow nama as mutable, as it is not declared as mutable` | `let mut nama` |
| `tambah_gelar(&nama)` padahal parameternya `&mut String` | `E0308 types differ in mutability` | `tambah_gelar(&mut nama)` |
| Dua `&mut` aktif bersamaan | `E0499 cannot borrow ... as mutable more than once at a time` | Selesaikan pemakaian yang pertama dulu, baru buat yang kedua |
| `&` masih dipakai setelah `&mut` dibuat | `E0502 cannot borrow ... as mutable because it is also borrowed as immutable` | Pindahkan pemakaian `&` ke sebelum `&mut` dibuat |
| Mengembalikan `&String` dari String yang dibuat di dalam function | `E0106 missing lifetime specifier` | Kembalikan `String` (pemiliknya), bukan `&String` |
| `angka += 1` pada `&mut i32` | `E0368 binary assignment operation += cannot be applied to type &mut i32` | `*angka += 1` |
| `r == 5` padahal `r` adalah `&i32` | `E0277 can't compare &{integer} with {integer}` | `*r == 5` |

### ✍️ Latihan mini
1. Buat function `sapa(nama: &String)` yang mencetak `Halo, <nama>!`. Panggil function itu **tiga kali** dengan variabel yang sama, lalu cetak variabelnya sekali lagi di akhir. Pastikan tidak ada `.clone()`.
2. Buat function `jumlah_huruf_a(teks: &String) -> usize` (petunjuk: `teks.matches('a').count()`). Bandingkan dengan latihan nomor 3 di Day 6. Mana yang lebih enak dipakai?
3. Buat function `tambah_seru(teks: &mut String)` yang menambahkan `"!"` di akhir teks. Panggil dua kali, lalu cetak hasilnya (harusnya ada `!!`).
4. Buat function `reset(skor: &mut i32)` yang mengubah skor menjadi `0`. Petunjuk: `*skor = 0;`.
5. Tulis kode yang **sengaja** menghasilkan E0499, lalu perbaiki dengan **mengubah urutan** baris saja, tanpa menghapus baris apa pun.
6. Untuk setiap function berikut, pilih tipe parameter yang tepat (`String`, `&String`, atau `&mut String`): (a) mencetak alamat, (b) mengubah teks menjadi huruf besar di tempat yang sama, (c) menghitung jumlah kata, (d) mengosongkan teks dengan `.clear()`.

---

## 2. Slice

### 🤔 Apa itu?
**Slice** (irisan) adalah reference ke **sebagian** isi sebuah kumpulan data, misalnya beberapa elemen di tengah array. Slice tidak menyalin datanya. Slice hanya "menunjuk" ke potongan yang kamu mau.

Analogi: kamu punya buku 200 halaman dan ingin temanmu membaca **halaman 20 sampai 25** saja. Kamu tidak perlu merobek halaman-halaman itu atau memfotokopinya. Cukup bilang: "baca bukuku, mulai halaman 20, sebanyak 6 halaman". Itulah slice: **alamat awal + panjangnya**.

Karena slice adalah reference, semua aturan borrowing dari bagian 1 juga berlaku untuk slice.

### 2.1 Membuat slice dari array
```rust
fn main() {
    let angka = [10, 20, 30, 40, 50];
    let tengah = &angka[1..4];

    println!("angka  = {angka:?}");
    println!("tengah = {tengah:?}");
    println!("panjang tengah = {}", tengah.len());
    println!("tengah[0] = {}", tengah[0]);
}
```
Output:
```
angka  = [10, 20, 30, 40, 50]
tengah = [20, 30, 40]
panjang tengah = 3
tengah[0] = 20
```
`&angka[1..4]` dibaca: "pinjam isi `angka` mulai **index 1** sampai **sebelum index 4**". Ingat range `1..4` dari Day 5: angka akhirnya **tidak** ikut.
```
index:       0    1    2    3    4
angka:    [ 10 | 20 | 30 | 40 | 50 ]
                └────────────┘
               tengah = &angka[1..4]

tengah[0] = 20   tengah[1] = 30   tengah[2] = 40
```
Perhatikan: index di dalam slice **mulai dari 0 lagi**. `tengah[0]` adalah `20`, bukan `10`.

### Seperti apa di memori?
Slice menyimpan **dua** hal: alamat elemen pertama yang dipinjam, dan **panjangnya**.
```
   tengah: [ ptr | len 3 ]
              │
              ▼
   angka:  [ 10 | 20 | 30 | 40 | 50 ]
```
Karena slice tahu panjangnya sendiri, `tengah.len()` bisa langsung menjawab `3`.

### 2.2 Bentuk-bentuk range
```rust
fn main() {
    let huruf = ['a', 'b', 'c', 'd', 'e', 'f'];

    println!("[1..4]  = {:?}", &huruf[1..4]);
    println!("[1..=4] = {:?}", &huruf[1..=4]);
    println!("[..3]   = {:?}", &huruf[..3]);
    println!("[3..]   = {:?}", &huruf[3..]);
    println!("[..]    = {:?}", &huruf[..]);
    println!("[2..2]  = {:?}", &huruf[2..2]);
}
```
Output:
```
[1..4]  = ['b', 'c', 'd']
[1..=4] = ['b', 'c', 'd', 'e']
[..3]   = ['a', 'b', 'c']
[3..]   = ['d', 'e', 'f']
[..]    = ['a', 'b', 'c', 'd', 'e', 'f']
[2..2]  = []
```
| Range | Arti | Untuk `['a','b','c','d','e','f']` |
|---|---|---|
| `a..b` | Dari index `a` sampai **sebelum** `b` | `[1..4]` = b, c, d |
| `a..=b` | Dari index `a` sampai **dengan** `b` | `[1..=4]` = b, c, d, e |
| `..b` | Dari **awal** sampai sebelum `b` | `[..3]` = a, b, c (3 elemen pertama) |
| `a..` | Dari `a` sampai **akhir** | `[3..]` = d, e, f |
| `..` | **Semuanya** | `[..]` = a sampai f |
| `a..a` | Kosong (mulai dan akhir sama) | `[2..2]` = tidak ada |

> 💡 Cara cepat mengingat: `[..3]` = "**3 elemen pertama**", `[3..]` = "**buang 3 elemen pertama**". Panjang slice `[a..b]` selalu `b - a`.

### 2.3 Tipe slice
Array punya tipe `[i32; 5]`: tipe elemen **dan** jumlahnya. Slice punya tipe **`&[i32]`**: hanya tipe elemennya, **tanpa** jumlah.
| Tipe | Dibaca | Jumlah elemen | Contoh |
|---|---|---|---|
| `[i32; 5]` | "array 5 buah i32" | Tetap, tertulis di tipenya | `[10, 20, 30, 40, 50]` |
| `&[i32]` | "slice i32" | Bebas, disimpan di dalam slice (`len`) | `&angka[1..4]` |
| `&mut [i32]` | "mutable slice i32" | Bebas | `&mut angka[..2]` |

Karena jumlahnya tidak ada di tipe, **satu** tipe `&[i32]` bisa menunjuk ke potongan sepanjang apa pun. Inilah yang membuat slice sangat berguna untuk function.

### ⚠️ Lupa `&` saat membuat slice
```rust
fn main() {
    let angka = [10, 20, 30];
    let potong = angka[0..2];
    println!("{potong:?}");
}
```
```
error[E0277]: the size for values of type `[{integer}]` cannot be known at compilation time
 --> src/main.rs:3:9
  |
3 |     let potong = angka[0..2];
  |         ^^^^^^ doesn't have a size known at compile-time
  |
  = help: the trait `Sized` is not implemented for `[{integer}]`
  = note: all local variables must have a statically known size
help: consider borrowing here
  |
3 |     let potong = &angka[0..2];
  |                  +
...
```
Error ini terlihat menyeramkan, tapi artinya sederhana: "aku tidak tahu ukuran potongan ini saat compile, jadi tidak bisa menyimpannya langsung di variabel". Potongan selalu harus **dipinjam**. Ikuti `help`: tambahkan `&`.

### 2.4 Function yang menerima slice
Di Day 6 kamu belum bisa membuat function yang menerima array dengan **panjang bebas**. Perhatikan masalahnya:
```rust
fn jumlah_tiga(data: [i32; 3]) -> i32 {
    data[0] + data[1] + data[2]
}

fn main() {
    let nilai_budi = [60, 75, 90, 85, 100];
    println!("{}", jumlah_tiga(nilai_budi));
}
```
```
error[E0308]: mismatched types
 --> src/main.rs:7:32
  |
7 |     println!("{}", jumlah_tiga(nilai_budi));
  |                    ----------- ^^^^^^^^^^ expected an array with a size of 3, found one with a size of 5
  |                    |
  |                    arguments to this function are incorrect
  |
note: function defined here
 --> src/main.rs:1:4
  |
1 | fn jumlah_tiga(data: [i32; 3]) -> i32 {
  |    ^^^^^^^^^^^ --------------
```
`expected an array with a size of 3, found one with a size of 5`: function ini **hanya** mau array berisi tepat 3 angka. Array 5 angka ditolak. Kita harus membuat function baru untuk setiap panjang? Tentu tidak. Pakai **slice**:
```rust
fn jumlah(data: &[i32]) -> i32 {
    let mut total = 0;
    for n in data {
        total += n;
    }
    total
}

fn rata_rata(data: &[i32]) -> f64 {
    jumlah(data) as f64 / data.len() as f64
}

fn main() {
    let nilai_komang = [80, 95, 70];
    let nilai_budi = [60, 75, 90, 85, 100];

    println!("Total Komang: {}", jumlah(&nilai_komang));
    println!("Total Budi  : {}", jumlah(&nilai_budi));
    println!("Rata-rata Budi: {:.1}", rata_rata(&nilai_budi));
    println!("Total 2 nilai pertama Budi: {}", jumlah(&nilai_budi[..2]));
}
```
Output:
```
Total Komang: 245
Total Budi  : 410
Rata-rata Budi: 82.0
Total 2 nilai pertama Budi: 135
```
Perhatikan tiga hal:
1. **Satu** function `jumlah` bisa dipakai untuk array 3 elemen, array 5 elemen, **dan** potongan 2 elemen.
2. `jumlah(&nilai_komang)`: menulis `&` di depan array langsung menghasilkan slice dari **seluruh** array. Sama saja dengan `&nilai_komang[..]`.
3. `rata_rata` memanggil `jumlah(data)` **tanpa** `&`, karena `data` sudah berupa slice (sudah pinjaman). Pinjaman boleh dipinjamkan lagi.

> 💡 Ini aturan yang sangat berguna: **kalau function hanya membaca sekumpulan data, jadikan parameternya slice** (`&[T]`), bukan array (`[T; N]`). Function-mu jadi bisa dipakai untuk data sepanjang apa pun. Nanti di Day 12, slice juga bisa dibuat dari `Vec` (daftar yang bisa bertambah panjang), dan function yang sama tetap bisa dipakai.

### 2.5 Membaca isi slice dengan for
`for n in data` (dengan `data` bertipe `&[i32]`) memberikan **reference** ke setiap elemen, satu per satu. Jadi tipe `n` adalah `&i32`, bukan `i32`. Kenapa? Karena slice hanya pinjaman, jadi elemennya pun hanya bisa dipinjam.

Untuk `total += n`, Rust cukup pintar menambahkan `&i32` ke `i32`. Tapi untuk **membandingkan** dan **menyimpan**, kamu perlu `*`:
```rust
fn terbesar(data: &[i32]) -> i32 {
    let mut maks = data[0];
    for n in data {
        if *n > maks {
            maks = *n;
        }
    }
    maks
}

fn main() {
    let suhu = [29, 31, 33, 30, 28];
    println!("Suhu tertinggi: {}", terbesar(&suhu));
    println!("Tertinggi 2 hari pertama: {}", terbesar(&suhu[..2]));
}
```
Output:
```
Suhu tertinggi: 33
Tertinggi 2 hari pertama: 31
```
Kalau `*` lupa ditulis:
```rust
fn terbesar(data: &[i32]) -> i32 {
    let mut maks = data[0];
    for n in data {
        if n > maks {
            maks = n;
        }
    }
    maks
}

fn main() {
    let suhu = [29, 31, 33, 30, 28];
    println!("{}", terbesar(&suhu));
}
```
```
error[E0308]: mismatched types
 --> src/main.rs:4:16
  |
4 |         if n > maks {
  |                ^^^^ expected `&i32`, found `i32`
  |
help: consider dereferencing the borrow
  |
4 |         if *n > maks {
  |            +

error[E0308]: mismatched types
 --> src/main.rs:5:20
  |
2 |     let mut maks = data[0];
  |                    ------- expected due to this value
...
5 |             maks = n;
  |                    ^ expected `i32`, found `&i32`
  |
help: consider dereferencing the borrow
  |
5 |             maks = *n;
  |                    +
```
Dua error, dua `help`, dan keduanya menyarankan hal yang sama: **dereference** dengan `*`. `maks` adalah `i32` (angka), sedangkan `n` adalah `&i32` (pinjaman angka). Buka dulu pinjamannya, baru bandingkan atau simpan.

> ⚠️ `terbesar` di atas akan **panic** kalau diberi slice kosong, karena `data[0]` tidak ada. Untuk sekarang, pastikan slice-nya tidak kosong. Cara yang lebih aman (memakai `Option`) dibahas di Day 10.

### 2.6 Mutable slice
Kalau function perlu **mengubah** isi array milik pemanggil, pakai **`&mut [i32]`**:
```rust
fn gandakan(data: &mut [i32]) {
    for n in data {
        *n *= 2;
    }
}

fn main() {
    let mut nilai = [1, 2, 3, 4, 5];

    gandakan(&mut nilai[..2]); // hanya 2 elemen pertama
    println!("{nilai:?}");

    gandakan(&mut nilai); // seluruh array
    println!("{nilai:?}");
}
```
Output:
```
[2, 4, 3, 4, 5]
[4, 8, 6, 8, 10]
```
Di sini `for n in data` memberikan `&mut i32` untuk setiap elemen, jadi `*n *= 2` mengubah elemen aslinya di dalam array `nilai`. Polanya persis seperti `*angka += 1` di bagian 1.10.

Contoh yang lebih nyata, menambah nilai bonus tapi maksimal 100:
```rust
fn tambah_bonus(nilai: &mut [u32], bonus: u32) {
    for n in nilai {
        *n += bonus;
        if *n > 100 {
            *n = 100;
        }
    }
}

fn main() {
    let mut nilai_kelas = [70, 85, 96, 60];
    println!("Sebelum: {nilai_kelas:?}");
    tambah_bonus(&mut nilai_kelas, 5);
    println!("Sesudah: {nilai_kelas:?}");
}
```
Output:
```
Sebelum: [70, 85, 96, 60]
Sesudah: [75, 90, 100, 65]
```
Aturan yang sama dengan bagian 1.5: array-nya harus `let mut`, dan saat memanggil harus `&mut`.

### 2.7 Method slice yang berguna
Method array yang kamu pelajari di Day 3 sebenarnya adalah method **slice**. Array otomatis dipinjam sebagai slice saat method-nya dipanggil (ingat bagian 1.9).
```rust
fn main() {
    let mut nilai = [70, 95, 60, 85, 100];

    println!("Ada 95? {}", nilai.contains(&95));
    println!("Kosong? {}", nilai[..0].is_empty());

    nilai.sort();
    println!("Urut naik : {nilai:?}");

    nilai.reverse();
    println!("Urut turun: {nilai:?}");

    let tiga_terbaik = &nilai[..3];
    println!("3 terbaik : {tiga_terbaik:?}");
}
```
Output:
```
Ada 95? true
Kosong? true
Urut naik : [60, 70, 85, 95, 100]
Urut turun: [100, 95, 85, 70, 60]
3 terbaik : [100, 95, 85]
```
| Method | Fungsi | Jenis pinjaman |
|---|---|---|
| `.len()` | Jumlah elemen | `&` |
| `.is_empty()` | Apakah kosong? | `&` |
| `.contains(&x)` | Apakah ada elemen `x`? (sekarang kamu tahu kenapa ada `&`: nilainya dipinjam untuk dicek) | `&` |
| `.sort()` | Mengurutkan dari kecil ke besar | `&mut` (array harus `let mut`) |
| `.reverse()` | Membalik urutan | `&mut` (array harus `let mut`) |

### 2.8 Slice di luar batas
Bagaimana kalau range-nya melewati ujung array?
```rust
fn main() {
    let angka = [10, 20, 30, 40, 50];
    let akhir = 10;
    let potong = &angka[2..akhir];
    println!("{potong:?}");
}
```
Output:
```
thread 'main' (12345) panicked at src/main.rs:4:24:
range end index 10 out of range for slice of length 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
(Angka dalam kurung `(12345)` adalah nomor thread. Angkanya berbeda di komputermu.)

`range end index 10 out of range for slice of length 5` artinya "akhir range (10) melewati panjang data (5)". Program **berhenti** (panic), sama seperti `index out of bounds` di Day 3. Rust tidak pernah membiarkanmu membaca memori di luar array.

Kesalahan lain: awal range lebih besar dari akhirnya.
```
let mulai = 4;
let akhir = 2;
let potong = &angka[mulai..akhir];
```
Panic dengan pesan:
```
slice index starts at 4 but ends at 2
```

> 💡 Kalau batasnya kamu tulis langsung sebagai angka (misalnya `&angka[2..10]`), `cargo clippy` sudah menangkapnya **sebelum** program jalan, dengan pesan `error: range is out of bounds`. Tapi kalau batasnya berasal dari variabel atau input user, kesalahannya baru ketahuan saat program jalan. Jadi selalu pastikan `akhir <= data.len()` dan `mulai <= akhir`.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / gejala | Perbaikan |
|---|---|---|
| `let potong = angka[0..2];` | `E0277 the size for values of type [{integer}] cannot be known at compilation time` | Tambahkan `&`: `&angka[0..2]` |
| `fn f(data: [i32; 3])` dipanggil dengan array 5 elemen | `E0308 expected an array with a size of 3, found one with a size of 5` | Jadikan parameternya slice: `fn f(data: &[i32])` |
| `if n > maks` di dalam `for n in data` | `E0308 expected &i32, found i32` | `if *n > maks` |
| Mengira `&angka[1..4]` berisi 4 elemen | Hasilnya hanya 3 elemen | `1..4` tidak termasuk 4. Pakai `1..=4` kalau ingin ikut |
| Mengira `tengah[0]` sama dengan `angka[0]` | Hasil tidak sesuai harapan | Index slice mulai dari 0 lagi |
| `&angka[2..akhir]` dengan `akhir` lebih dari panjang | Panic `range end index ... out of range for slice of length ...` | Cek dulu `akhir <= angka.len()` |
| `nilai.sort()` pada `let nilai` | `E0596 cannot borrow nilai as mutable` | `let mut nilai` |

### ✍️ Latihan mini
1. Dari `let hari = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];`, buat slice `hari_kerja` (5 hari pertama) dan `akhir_pekan` (2 hari terakhir). Cetak keduanya dengan `{:?}`.
2. Buat function `terkecil(data: &[i32]) -> i32`. Tes dengan array 3 elemen, array 6 elemen, dan potongan `&data[2..]`.
3. Buat function `hitung_lulus(nilai: &[u32], batas: u32) -> usize` yang menghitung berapa nilai yang `>=` batas.
4. Buat function `nolkan(data: &mut [i32])` yang mengubah semua elemen menjadi `0`. Panggil hanya untuk **separuh terakhir** array 6 elemen, lalu cetak array-nya.
5. Tulis tes untuk `jumlah` dan `terbesar` di dalam `#[cfg(test)] mod tests`, termasuk satu tes yang memakai potongan array.
6. Sengaja buat panic `range end index ... out of range` dengan range yang batasnya dari variabel. Baca pesannya, lalu perbaiki.

---

## 3. String Slice

### 🤔 Apa itu?
**String slice** adalah slice untuk **teks**: reference ke sebagian (atau seluruh) isi sebuah teks. Tipenya adalah **`&str`**, tipe yang sudah kamu pakai sejak Day 4.

Ya, `&str` yang selama ini kamu anggap "satu nama tipe" sebenarnya adalah **reference** (`&`) ke potongan teks (`str`). Bagian ini akan menjelaskan kenapa.

### 3.1 Memotong String
Cara memotongnya sama persis dengan slice array:
```rust
fn main() {
    let kalimat = String::from("Halo Komang");

    let sapaan = &kalimat[0..4];
    let nama = &kalimat[5..];

    println!("sapaan = {sapaan}");
    println!("nama   = {nama}");
    println!("kalimat utuh masih ada: {kalimat}");
}
```
Output:
```
sapaan = Halo
nama   = Komang
kalimat utuh masih ada: Halo Komang
```
```
index byte:   0   1   2   3   4   5   6   7   8   9   10
kalimat:    [ H | a | l | o |   | K | o | m | a | n | g ]
              └─────────────┘   └───────────────────────┘
              &kalimat[0..4]         &kalimat[5..]
                 "Halo"                "Komang"
```
`sapaan` dan `nama` tidak menyalin huruf apa pun. Keduanya hanya **menunjuk** ke bagian dari isi `kalimat` di heap:
```
   sapaan: [ ptr | len 4 ] ──┐
   nama:   [ ptr | len 6 ] ──┼─────────────┐
                             ▼             ▼
   kalimat (heap):         | H a l o _ K o m a n g |
```
Perhatikan kata **index byte** di gambar. Angka di dalam `[..]` untuk teks adalah posisi **byte**, bukan posisi huruf. Untuk huruf biasa (A sampai Z) tidak ada bedanya, karena 1 huruf = 1 byte. Tapi untuk huruf beraksen dan emoji, ada jebakan besar (bagian 3.5).

### 3.2 Ternyata str adalah string slice
Tipe dari `&kalimat[0..4]` adalah **`&str`**. Jadi:
- `str` = "sepotong teks" (ukurannya tidak diketahui saat compile, mirip `[i32]`)
- `&str` = **reference ke sepotong teks** (alamat + panjang), mirip `&[i32]`

Bagaimana dengan string literal seperti `"Rust itu seru"`? Ingat Day 4: teks itu **dicetak permanen** di dalam file program. Variabel yang menampungnya hanya **menunjuk** ke sana. Jadi string literal juga sebuah slice: slice ke teks yang tersimpan di dalam program itu sendiri.
```rust
fn main() {
    let bahasa: &str = "Rust itu seru";
    let potong: &str = &bahasa[0..4];
    let akhir = &bahasa[9..];
    println!("{potong} | {akhir}");
}
```
Output:
```
Rust | seru
```
Slice dari slice juga boleh, hasilnya tetap `&str`.

| Tipe | Isinya | Pemilik datanya |
|---|---|---|
| `String` | Teks di heap yang bisa diubah dan ditambah | `String` itu sendiri |
| `&String` | Reference ke sebuah `String` | Orang lain (variabel `String`-nya) |
| `&str` dari `&s[..]` | Reference ke sebagian isi sebuah `String` | Variabel `String`-nya |
| `&str` dari `"..."` | Reference ke teks yang tercetak di dalam program | Program itu sendiri, hidup selama program berjalan |

> 💡 Sekarang jelas kenapa di Day 6 `&str` termasuk tipe `Copy`: `&str` hanya **alamat + panjang**. Menyalin alamat itu murah dan aman, karena tidak ada yang menyalin isi teksnya.

### Mengubah `String` menjadi `&str`
Ada beberapa cara mendapatkan `&str` dari sebuah `String`, dan semuanya sama-sama meminjam:
```rust
fn sapa(nama: &str) {
    println!("Halo, {nama}!");
}

fn main() {
    let komang = String::from("Komang Apriana");

    sapa("Budi"); // string literal (&str)
    sapa(&komang); // &String otomatis menjadi &str
    sapa(komang.as_str()); // cara eksplisit
    sapa(&komang[..6]); // potongan String
}
```
Output:
```
Halo, Budi!
Halo, Komang Apriana!
Halo, Komang Apriana!
Halo, Komang!
```
Baris `sapa(&komang)` menarik: `&komang` bertipe `&String`, tapi function meminta `&str`. Rust **otomatis** mengubah `&String` menjadi `&str` (fitur ini disebut *deref coercion*, tidak perlu dihafal). Ini aman karena `&str` dari seluruh String sama saja dengan `&komang[..]`.

### ⚠️ Lupa `&` saat memotong teks
Sama seperti array, potongan teks tanpa `&` tidak bisa disimpan. Satu lagi yang sering dicoba pemula: mengambil satu huruf dengan index angka.
```rust
fn main() {
    let kata = String::from("halo");
    let huruf = kata[0];
    println!("{huruf}");
}
```
```
error[E0277]: the type `str` cannot be indexed by `{integer}`
   --> src/main.rs:3:22
    |
  3 |     let huruf = kata[0];
    |                      ^ string indices are ranges of `usize`
    |
    = help: the trait `SliceIndex<str>` is not implemented for `{integer}`
    = note: you can use `.chars().nth()` or `.bytes().nth()`
...
```
`string indices are ranges of usize`: teks hanya bisa dipotong dengan **range** (`[0..1]`), tidak dengan satu angka (`[0]`). Alasannya ada di bagian 3.5: satu huruf belum tentu satu byte. Kalau ingin karakter pertama, pakai `.chars()` (bagian 3.6).

### 3.3 Contoh klasik: kata pertama
Ini contoh yang ada di hampir semua buku Rust: function yang mengembalikan **kata pertama** dari sebuah kalimat.
```rust
fn kata_pertama(teks: &str) -> &str {
    for (posisi, huruf) in teks.char_indices() {
        if huruf == ' ' {
            return &teks[..posisi];
        }
    }
    teks
}

fn main() {
    let kalimat = String::from("Belajar Rust di Bali");
    let kata = kata_pertama(&kalimat);
    println!("Kata pertama: {kata}");

    println!("Kata pertama: {}", kata_pertama("Selamat pagi"));
    println!("Kata pertama: {}", kata_pertama("Halo"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kalimat_biasa() {
        assert_eq!(kata_pertama("halo dunia"), "halo");
    }

    #[test]
    fn satu_kata() {
        assert_eq!(kata_pertama("Rust"), "Rust");
    }

    #[test]
    fn teks_kosong() {
        assert_eq!(kata_pertama(""), "");
    }

    #[test]
    fn dengan_huruf_beraksen() {
        assert_eq!(kata_pertama("Kafé enak"), "Kafé");
    }
}
```
Output `cargo run`:
```
Kata pertama: Belajar
Kata pertama: Selamat
Kata pertama: Halo
```
Output `cargo test`:
```
running 4 tests
test tests::kalimat_biasa ... ok
test tests::teks_kosong ... ok
test tests::dengan_huruf_beraksen ... ok
test tests::satu_kata ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```
(Urutan baris `test tests::...` bisa berbeda setiap kali dijalankan, karena test dijalankan bersamaan. Itu normal.)

### Membedah kodenya
| Kode | Arti |
|---|---|
| `fn kata_pertama(teks: &str) -> &str` | Meminjam teks, lalu mengembalikan **pinjaman** ke sebagian teks itu |
| `teks.char_indices()` | Menghasilkan pasangan (posisi byte, karakter) untuk setiap karakter, satu per satu |
| `for (posisi, huruf) in ...` | Setiap pasangan langsung dibongkar menjadi dua variabel, seperti membongkar tuple di Day 3 |
| `if huruf == ' '` | Kalau ketemu spasi... |
| `return &teks[..posisi];` | ...kembalikan potongan dari awal sampai **sebelum** spasi itu (early return, Day 6) |
| `teks` (baris terakhir) | Kalau tidak ada spasi sama sekali, seluruh teks adalah satu kata |

Contoh isi `char_indices()` untuk `"Kafé"`:
```
posisi byte 0: K
posisi byte 1: a
posisi byte 2: f
posisi byte 3: é
```
Kenapa memakai `char_indices` dan bukan menghitung posisi sendiri dengan `+= 1`? Karena `char_indices` memberikan posisi **byte** yang benar, bahkan untuk huruf beraksen. Itu sebabnya tes `dengan_huruf_beraksen` lulus.

### Bolehkah function mengembalikan `&str`?
Di bagian 1.8, mengembalikan reference ditolak (E0106). Kenapa `kata_pertama` boleh? Karena yang dikembalikan adalah potongan dari `teks`, yaitu data yang **dipinjamkan kepada** function ini. Datanya hidup **di luar** function (di `main`), jadi tidak dibongkar saat function selesai.

Rust bisa menebak hal ini sendiri karena aturannya sederhana: kalau ada **tepat satu** parameter reference, maka reference yang dikembalikan pasti meminjam dari parameter itu. Kalau parameternya lebih dari satu reference, Rust butuh bantuan tambahan bernama **lifetime**, yang dibahas di Day 13.

### 3.4 Kenapa slice lebih aman
Mungkin kamu berpikir: "kenapa tidak mengembalikan **posisi** spasinya saja (sebuah angka `usize`), lalu memotong sendiri nanti?" Masalahnya, angka itu tidak "terikat" dengan teksnya. Kalau teksnya diubah atau dikosongkan, angkanya tetap ada dan sudah tidak berarti apa-apa. Bug seperti ini sulit dicari.

Slice **terikat** dengan teksnya, karena slice adalah **pinjaman**. Selama slice masih dipakai, teks aslinya **tidak boleh diubah**:
```rust
fn kata_pertama(teks: &str) -> &str {
    for (posisi, huruf) in teks.char_indices() {
        if huruf == ' ' {
            return &teks[..posisi];
        }
    }
    teks
}

fn main() {
    let mut kalimat = String::from("halo dunia");
    let kata = kata_pertama(&kalimat);
    kalimat.clear();
    println!("Kata pertama: {kata}");
}
```
```
error[E0502]: cannot borrow `kalimat` as mutable because it is also borrowed as immutable
  --> src/main.rs:13:5
   |
12 |     let kata = kata_pertama(&kalimat);
   |                             -------- immutable borrow occurs here
13 |     kalimat.clear();
   |     ^^^^^^^^^^^^^^^ mutable borrow occurs here
14 |     println!("Kata pertama: {kata}");
   |                              ---- immutable borrow later used here
```
Error ini adalah teman lama dari bagian 1.6 (E0502):
1. `kata` meminjam `kalimat` (pinjaman baca)
2. `kalimat.clear()` butuh pinjaman **tulis** (`&mut`, ingat bagian 1.9)
3. `kata` masih dipakai sesudahnya

Kalau Rust mengizinkannya, `kata` akan menunjuk ke teks yang sudah dikosongkan. Rust menangkap bug ini **saat compile**. Perbaikannya: pakai `kata` dulu, baru kosongkan `kalimat`.

Hal yang sama berlaku untuk menambah isi teks:
```rust
fn main() {
    let mut nama = String::from("Komang");
    let depan = &nama[..3];
    nama.push_str(" Apriana");
    println!("{depan}");
}
```
```
error[E0502]: cannot borrow `nama` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let depan = &nama[..3];
  |                  ---- immutable borrow occurs here
4 |     nama.push_str(" Apriana");
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{depan}");
  |                ----- immutable borrow later used here
```
Kenapa menambah teks pun berbahaya? Saat `push_str` menambah isi dan ruangannya tidak cukup, String bisa **pindah ke rumah baru yang lebih besar** di heap, dan rumah lamanya dibongkar. `depan` masih menunjuk ke rumah lama. Inilah persis jenis bug yang dicegah borrow checker.

### 3.5 Jebakan UTF-8: index byte
Ingat jebakan di Day 4: `len()` menghitung **byte**, bukan huruf, karena teks disimpan dalam format **UTF-8**. Huruf biasa 1 byte, tapi `é` 2 byte dan emoji 4 byte.

Angka di dalam `&teks[a..b]` juga posisi **byte**. Apa jadinya kalau potongannya jatuh **di tengah** sebuah huruf?
```rust
fn main() {
    let menu = String::from("Kafé enak");
    println!("{}", &menu[0..3]);
    println!("{}", &menu[0..4]);
}
```
Output:
```
Kaf

thread 'main' (12345) panicked at src/main.rs:4:25:
end byte index 4 is not a char boundary; it is inside 'é' (bytes 3..5 of string)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
Baris pertama berhasil (`Kaf`), baris kedua **panic**. Mari lihat byte-nya:
```
huruf:        K     a     f        é          (spasi)  e ...
byte ke:    [ 0 ] [ 1 ] [ 2 ] [ 3 ][ 4 ]       [ 5 ]   [ 6 ] ...
                                └──┬──┘
                               'é' = 2 byte (byte 3 dan 4)

&menu[0..3] → berhenti sebelum byte 3 → "Kaf" ✅
&menu[0..4] → berhenti sebelum byte 4 → memotong 'é' jadi dua ❌ panic
&menu[0..5] → berhenti sebelum byte 5 → "Kafé" ✅
```
| Bagian pesan | Artinya |
|---|---|
| `end byte index 4` | "Posisi akhir potonganmu adalah byte ke-4" |
| `is not a char boundary` | "Posisi itu **bukan batas karakter**" (bukan tempat sebuah huruf mulai atau selesai) |
| `it is inside 'é' (bytes 3..5 of string)` | "Posisi itu ada **di dalam** huruf `é`, yang menempati byte 3 sampai sebelum 5" |

Rust lebih memilih **berhenti** daripada menghasilkan setengah huruf yang rusak. Teks Indonesia jarang memakai huruf beraksen, tapi nama orang, nama kafe, dan **emoji** dari user sangat sering muncul. Jadi jangan pernah memotong teks dari user dengan angka yang kamu tebak sendiri.

### 3.6 Cara aman memotong teks
Ada beberapa cara aman. Pilih sesuai kebutuhan.

**Cara 1: cek dulu dengan `get`**
`get(a..b)` mencoba memotong, tapi **tidak panic** kalau posisinya tidak valid:
```rust
fn main() {
    let menu = "Kafé enak";

    println!("{:?}", menu.get(0..3));
    println!("{:?}", menu.get(0..4));
    println!("{:?}", menu.get(0..5));

    println!("Posisi 4 aman? {}", menu.is_char_boundary(4));
    println!("Posisi 5 aman? {}", menu.is_char_boundary(5));
}
```
Output:
```
Some("Kaf")
None
Some("Kafé")
Posisi 4 aman? false
Posisi 5 aman? true
```
- `Some("Kaf")` artinya "berhasil, ini hasilnya"
- `None` artinya "tidak ada hasil" (posisinya tidak valid), dan program **tetap jalan**
- `is_char_boundary(n)` menjawab `true` atau `false`: apakah posisi byte `n` adalah batas karakter yang aman?

`Some` dan `None` adalah bagian dari tipe bernama **`Option`**, yang dibahas lengkap di Day 10. Untuk sekarang cukup tahu bahwa `get` adalah versi "sopan" yang tidak membuat program crash.

**Cara 2: hitung per karakter dengan `chars`**
Kalau yang kamu mau adalah "**N huruf pertama**" (bukan N byte), pakai `.chars()`, yang membaca teks **per karakter**:
```rust
fn ambil_depan(teks: &str, n: usize) -> String {
    let mut hasil = String::new();
    for huruf in teks.chars().take(n) {
        hasil.push(huruf);
    }
    hasil
}

fn main() {
    println!("{}", ambil_depan("Kafé enak", 4));
    println!("{}", ambil_depan("Halo 🦀 Rust", 6));
    println!("{}", ambil_depan("Hai", 10));

    let pendek: String = "Kafé enak".chars().take(4).collect();
    println!("{pendek}");
}
```
Output:
```
Kafé
Halo 🦀
Hai
Kafé
```
| Kode | Arti |
|---|---|
| `teks.chars()` | Baca teks karakter demi karakter (bukan byte demi byte) |
| `.take(n)` | Ambil **paling banyak** `n` karakter pertama saja |
| `hasil.push(huruf)` | Tambahkan satu karakter ke `String` (Day 4) |
| `.collect()` | Jalan pintas: kumpulkan semua karakter langsung menjadi `String`. Dibahas lengkap di Day 12 (Iterator) |

Perhatikan: function ini mengembalikan `String` **baru**, bukan `&str`. Itu tidak masalah, karena kita memang membuat teks baru (ingat aturan praktis di bagian 1.8).

| Kebutuhan | Cara |
|---|---|
| Memotong di posisi yang **pasti aman** (misalnya posisi dari `char_indices` atau posisi spasi) | `&teks[a..b]` |
| Memotong di posisi yang **belum tentu aman** | `teks.get(a..b)` |
| Mengambil **N huruf pertama** | `teks.chars().take(n)` |
| Menghitung jumlah **huruf** | `teks.chars().count()` (Day 4) |

### 3.7 Parameter str lebih baik daripada String
Di bagian 1 kita memakai `&String` sebagai parameter. Sekarang saatnya menggantinya dengan `&str`. Lihat apa yang terjadi kalau function meminta `&String` tapi diberi string literal:
```rust
fn sapa(nama: &String) {
    println!("Halo, {nama}!");
}

fn main() {
    sapa("Budi");
}
```
```
error[E0308]: mismatched types
 --> src/main.rs:6:10
  |
6 |     sapa("Budi");
  |     ---- ^^^^^^ expected `&String`, found `&str`
  |     |
  |     arguments to this function are incorrect
  |
  = note: expected reference `&String`
             found reference `&'static str`
note: function defined here
 --> src/main.rs:1:4
  |
1 | fn sapa(nama: &String) {
  |    ^^^^ -------------
```
`&String` **hanya** bisa menerima pinjaman dari sebuah `String`. Untuk memanggil `sapa("Budi")`, kamu terpaksa membuat `String` dulu (`sapa(&String::from("Budi"))`), padahal itu membangun rumah di heap hanya untuk dipinjam sebentar.

Sebaliknya, `&str` bisa menerima **semuanya** (lihat contoh `sapa` di bagian 3.2):
| Yang dikirim | Ke parameter `&String` | Ke parameter `&str` |
|---|---|---|
| `"Budi"` (string literal) | ❌ | ✅ |
| `&komang` (`komang` adalah `String`) | ✅ | ✅ (otomatis diubah) |
| `&komang[..6]` (potongan) | ❌ | ✅ |
| `komang.as_str()` | ❌ | ✅ |

Clippy juga akan mengingatkanmu. Menjalankan `cargo clippy` pada contoh di bagian 1.1 menghasilkan:
```
warning: writing `&String` instead of `&str` involves a new object where a slice will do
 --> src/main.rs:1:25
  |
1 | fn hitung_panjang(teks: &String) -> usize {
  |                         ^^^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.99.0/index.html#ptr_arg
  = note: `#[warn(clippy::ptr_arg)]` on by default
help: change this to
  |
1 - fn hitung_panjang(teks: &String) -> usize {
1 + fn hitung_panjang(teks: &str) -> usize {
  |
```
Artinya: "menulis `&String` itu memaksa pemanggil punya objek `String`, padahal sebuah slice (`&str`) sudah cukup". Bagian `help` menunjukkan perbaikannya.

> 💡 **Aturan emas:** kalau function hanya perlu **membaca teks**, parameternya **`&str`**. Kalau hanya perlu **membaca sekumpulan angka**, parameternya **`&[i32]`** (bukan `&[i32; 5]`). Pakai `&String` dan `&mut String` hanya kalau memang butuh fitur khusus `String` (misalnya `&mut String` untuk `push_str`).

Jadi semua function di bagian 1 sebaiknya ditulis ulang begini:
```rust
fn hitung_panjang(teks: &str) -> usize
fn cetak(teks: &str)
fn tambah_gelar(nama: &mut String) // tetap, karena butuh push_str
```
Cara memanggilnya **tidak berubah sama sekali**: `hitung_panjang(&kalimat)` tetap jalan, karena `&String` otomatis diubah menjadi `&str`.

### 3.8 Mengembalikan teks tetap dari function
Sering kali kita butuh function yang mengembalikan salah satu dari beberapa **teks tetap**, misalnya nama hari:
```rust
fn nama_hari(nomor: u32) -> &'static str {
    if nomor == 1 {
        "Senin"
    } else if nomor == 2 {
        "Selasa"
    } else if nomor == 3 {
        "Rabu"
    } else {
        "hari lain"
    }
}

fn main() {
    println!("Hari ke-1: {}", nama_hari(1));
    println!("Hari ke-3: {}", nama_hari(3));
    println!("Hari ke-9: {}", nama_hari(9));
}
```
Output:
```
Hari ke-1: Senin
Hari ke-3: Rabu
Hari ke-9: hari lain
```
Perhatikan tipe kembaliannya: **`&'static str`**. Kalau kamu hanya menulis `&str`:
```rust
fn nama_hari(nomor: u32) -> &str {
    if nomor == 1 { "Senin" } else { "hari lain" }
}

fn main() {
    println!("{}", nama_hari(1));
}
```
```
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:29
  |
1 | fn nama_hari(nomor: u32) -> &str {
  |                             ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
  |
1 | fn nama_hari(nomor: u32) -> &'static str {
  |                              +++++++
help: instead, you are more likely to want to change the argument to be borrowed...
  |
1 | fn nama_hari(nomor: &u32) -> &str {
  |                     +
help: ...or alternatively, you might want to return an owned value
  |
1 - fn nama_hari(nomor: u32) -> &str {
1 + fn nama_hari(nomor: u32) -> String {
  |
```
Error yang sama dengan dangling reference di bagian 1.8! Rust bertanya: "kamu mengembalikan **pinjaman**, tapi pinjaman dari mana? Tidak ada parameter reference yang bisa dipinjam."

Compiler memberi tiga saran. Saran kedua (mengubah `nomor` menjadi `&u32`) tidak cocok di sini, karena `nomor` bukan teks yang ingin kita potong. Saran ketiga (`String`) bisa jalan, tapi boros: membangun rumah baru di heap hanya untuk teks yang sudah tersedia. Jawaban terbaik kali ini adalah saran **pertama**: `'static`. Kenapa?
- `"Senin"` adalah string literal, yang **tercetak permanen** di dalam program (Day 4).
- Teks itu **hidup selama program berjalan**, tidak pernah dibongkar.
- `'static` (dibaca "static") adalah cara Rust menulis "pinjaman ini **selalu valid**, sampai program selesai".

Jadi `&'static str` artinya: "aku mengembalikan pinjaman ke teks yang hidup selamanya". Aman, karena tidak mungkin jadi dangling.

| Function mengembalikan... | Tipe kembalian |
|---|---|
| Potongan dari parameter `&str` (seperti `kata_pertama`) | `&str` |
| Salah satu dari beberapa **string literal** (seperti `nama_hari`) | `&'static str` |
| Teks **baru** yang dibuat di dalam function (`format!`, `String::from`, `push`) | `String` |

> 💡 Simbol `'static` adalah sebuah **lifetime** (masa hidup). Lifetime dibahas lengkap di Day 13. Untuk sekarang, ingat satu pola ini saja: **function tanpa parameter reference yang mengembalikan string literal → `&'static str`**. Kamu akan memakainya di challenge hari ini.

### 3.9 Peta tipe hari ini
| Tipe | Nama | Pemilik? | Bisa mengubah? | Dipakai untuk |
|---|---|---|---|---|
| `String` | String | ✅ | ✅ (kalau `mut`) | Menyimpan dan membuat teks |
| `&String` | Reference ke String | ❌ | ❌ | Jarang. Pakai `&str` saja |
| `&mut String` | Mutable reference ke String | ❌ | ✅ | Function yang menambah atau mengubah teks milik pemanggil |
| `&str` | String slice | ❌ | ❌ | **Parameter teks** (paling sering) dan potongan teks |
| `&'static str` | String slice yang hidup selamanya | ❌ | ❌ | String literal, kembalian teks tetap |
| `[i32; N]` | Array | ✅ | ✅ (kalau `mut`) | Kumpulan data dengan jumlah tetap |
| `&[i32]` | Slice | ❌ | ❌ | **Parameter kumpulan data** yang hanya dibaca |
| `&mut [i32]` | Mutable slice | ❌ | ✅ | Function yang mengubah isi array milik pemanggil |

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / gejala | Perbaikan |
|---|---|---|
| `kata[0]` untuk mengambil huruf | `E0277 the type str cannot be indexed by {integer}` | Pakai range (`&kata[0..1]`) atau `kata.chars()` |
| `&menu[0..4]` di tengah huruf `é` | Panic `byte index 4 is not a char boundary` | Pakai `menu.get(0..4)`, posisi dari `char_indices`, atau `chars().take(n)` |
| `fn sapa(nama: &String)` dipanggil dengan `"Budi"` | `E0308 expected &String, found &str` | Ganti parameternya menjadi `&str` |
| Parameter `&String` | Clippy: `writing &String instead of &str ...` | Ganti menjadi `&str` |
| Mengubah `String` saat potongannya masih dipakai | `E0502 cannot borrow ... as mutable because it is also borrowed as immutable` | Selesaikan pemakaian potongannya dulu |
| `fn nama_hari(n: u32) -> &str` | `E0106 missing lifetime specifier` | `-> &'static str` kalau isinya string literal, atau `-> String` kalau membuat teks baru |
| Mengira `.len()` adalah jumlah huruf | Hasil lebih besar untuk teks beraksen atau emoji | `.chars().count()` |

### ✍️ Latihan mini
1. Dari `let s = String::from("Selamat pagi Bali");`, buat tiga slice: `"Selamat"`, `"pagi"`, dan `"Bali"`. Cetak ketiganya.
2. Buat function `kata_terakhir(teks: &str) -> &str`. Petunjuk: simpan posisi spasi **terakhir** yang ditemukan di dalam loop `char_indices`, lalu potong dari `posisi + 1` sampai akhir. Tulis minimal 3 tes, termasuk teks satu kata.
3. Coba `&"Halo 🦀"[0..6]`. Apa yang terjadi? Lalu perbaiki dengan `get`, dan cetak hasilnya dengan `{:?}`.
4. Buat function `inisial(nama: &str) -> String` yang mengembalikan huruf pertama dari nama, misalnya `"Komang"` → `"K"`. Pakai `chars().take(1)`.
5. Buat function `predikat(nilai: u32) -> &'static str` yang mengembalikan `"A"`, `"B"`, `"C"`, atau `"D"`. Tulis tes untuk setiap predikat.
6. Ubah semua function `&String` yang kamu tulis di latihan bagian 1 menjadi `&str`. Apakah cara memanggilnya perlu diubah? Jalankan `cargo clippy` untuk memastikan warning `ptr_arg` hilang.

---

## 4. Rangkuman

| Topik | Inti |
|---|---|
| Reference | `&x` meminjam `x` tanpa memindahkan kepemilikan. Reference hanya mencatat alamat |
| Borrowing di function | Parameter `&String` / `&str`, panggil dengan `f(&x)`. Variabel asli tetap bisa dipakai, tanpa tuple dan tanpa clone |
| Immutable reference `&` | Hanya untuk membaca. Mengubah lewat `&` menghasilkan E0596 |
| Mutable reference `&mut` | Untuk mengubah. Variabel harus `let mut`, parameter `&mut T`, panggil dengan `f(&mut x)` |
| Aturan borrowing | Banyak `&` **atau** satu `&mut`, tidak bisa dua-duanya. E0499 (dua `&mut`), E0502 (`&` bentrok dengan `&mut`) |
| Masa aktif pinjaman | Berakhir di **pemakaian terakhir**, bukan di `}` (NLL) |
| Dangling reference | Tidak mungkin terjadi di Rust. Data yang dibuat di dalam function dikembalikan sebagai pemilik (`String`) |
| Method | `.len()`, `.push_str()`, dan `println!` meminjam secara otomatis |
| Dereference `*` | Buka reference untuk sampai ke nilainya: `*x += 1`, `*r == 5` |
| Slice | `&arr[a..b]` meminjam sebagian array. Tipe `&[T]`, menyimpan alamat + panjang |
| Range | `a..b`, `a..=b`, `..b`, `a..`, `..` |
| Parameter slice | `&[i32]` menerima array dan potongan sepanjang apa pun. `&mut [i32]` untuk mengubah isinya |
| Slice di luar batas | Panic `range end index ... out of range` |
| String slice | `&s[a..b]` bertipe `&str`. String literal juga `&str` |
| Index byte | Posisi di `&s[a..b]` adalah byte. Memotong di tengah huruf menyebabkan panic. Pakai `get`, `char_indices`, atau `chars` |
| `&str` vs `&String` | Parameter teks sebaiknya `&str`: menerima literal, `String`, dan potongan |
| `&'static str` | Kembalian berupa string literal dari function tanpa parameter reference |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Apa bedanya `fn f(s: String)` dan `fn f(s: &String)` dari sisi pemanggil?
2. Kenapa `let nama = String::from("Budi"); ubah(&mut nama);` error?
3. Sebutkan aturan borrowing dalam satu kalimat.
4. Kenapa kode di bagian 1.7 lolos, padahal ada `&` dan `&mut` untuk variabel yang sama?
5. Kenapa function tidak boleh mengembalikan `&String` dari String yang dibuat di dalamnya? Apa perbaikannya?
6. Kapan kamu perlu menulis `*` di depan sebuah reference?
7. Apa isi `&[1, 2, 3, 4, 5][1..3]`? Berapa panjangnya?
8. Kenapa `fn jumlah(data: &[i32])` lebih baik daripada `fn jumlah(data: [i32; 5])`?
9. Kenapa `&"Kafé"[0..4]` panic, padahal `"Kafé"` terlihat punya 4 huruf?
10. Kenapa parameter teks sebaiknya `&str`, bukan `&String`?
11. Kapan tipe kembalian sebuah function ditulis `&'static str`?

<details>
<summary>Lihat jawaban</summary>

1. Dengan `String`, kepemilikan **pindah** ke function, jadi pemanggil tidak bisa memakai variabelnya lagi. Dengan `&String`, function hanya **meminjam**, jadi variabelnya tetap bisa dipakai. Pemanggil juga harus menulis `f(&s)`.
2. Karena `nama` tidak dibuat dengan `mut`. Kamu tidak bisa meminjamkan izin mengubah kalau variabelnya sendiri tidak boleh diubah (E0596). Perbaikannya: `let mut nama`.
3. Pada satu waktu, boleh ada **banyak** reference biasa (`&`) **atau satu** mutable reference (`&mut`), tapi tidak keduanya. Dan reference harus selalu valid.
4. Karena pinjaman berakhir di tempat **terakhir ia dipakai**. `baca1` dan `baca2` terakhir dipakai di `println!`, **sebelum** `tulis` dibuat. Jadi masa aktif mereka tidak bertumpuk.
5. Karena String itu di-drop saat function selesai, sehingga reference-nya akan menunjuk ke data yang sudah dibuang (dangling reference). Perbaikannya: kembalikan `String`-nya, supaya kepemilikan pindah ke pemanggil.
6. Saat ingin **mengubah** nilai lewat `&mut` (misalnya `*x += 1`) dan saat **membandingkan atau menyimpan** nilai dari sebuah reference sebagai nilai biasa (misalnya `*r == 5`, `maks = *n`). Untuk `println!` dan method, Rust melakukannya otomatis.
7. `[2, 3]`, panjangnya 2 (`3 - 1`). Index 3 tidak ikut.
8. Versi slice bisa menerima array **sepanjang apa pun** dan juga potongan array. Versi `[i32; 5]` hanya menerima array berisi tepat 5 elemen, dan array-nya disalin.
9. Karena angka di range adalah posisi **byte**, bukan huruf. `é` memakai 2 byte (byte 3 dan 4), jadi posisi 4 ada di tengah huruf `é`. Rust panic supaya tidak menghasilkan setengah huruf.
10. Karena `&str` bisa menerima string literal, pinjaman `String` (otomatis diubah), dan potongan teks. `&String` hanya bisa menerima pinjaman dari `String`. Clippy juga memberi warning `ptr_arg` untuk `&String`.
11. Saat function **tidak punya parameter reference** dan mengembalikan salah satu **string literal**. String literal hidup selama program berjalan, jadi pinjamannya selalu valid.

</details>

---

## 5. Challenge

### 🔴 Boss Minggu 1: Tebak Angka
Selamat, kamu sampai di **boss pertama**! 🎉 Challenge ini menggabungkan hampir semua yang kamu pelajari minggu ini: variabel, `if`, loop, input dari keyboard, function, unit test, ownership, dan borrowing.

Buat project baru `tebak_angka` (atau kerjakan di project `D07-Borrowing-Slice`).

**Aturan main:**
1. Program memilih **angka rahasia acak** dari 1 sampai 100.
2. Pemain punya **maksimal 7 tebakan**. Sebelum setiap tebakan, tampilkan **sisa percobaan**.
3. Setiap tebakan dijawab **"terlalu besar"**, **"terlalu kecil"**, atau **benar**.
4. Input yang **bukan angka** atau di luar 1 sampai 100 (misalnya `abc`, `-5`, `150`) **tidak boleh** membuat program crash. Tampilkan pesan, lalu minta tebakan lagi (percobaan tidak berkurang).
5. Kalau benar, tampilkan dalam berapa percobaan. Kalau 7 percobaan habis, tampilkan angka rahasianya.
6. Setelah satu ronde selesai, tanya **"Main lagi? (y/n)"**. Kalau `y`, mulai ronde baru dengan angka rahasia **baru**. Selain itu, program selesai.

### Langkah 0: menambahkan crate `rand`
Rust tidak punya fitur angka acak bawaan di library standarnya. Kita butuh **crate**, yaitu library (kumpulan kode siap pakai) buatan orang lain yang dibagikan di [crates.io](https://crates.io). Crate yang paling populer untuk angka acak bernama `rand`.

Di folder project, jalankan:
```bash
cargo add rand
```
Cargo otomatis menambahkan baris ini ke `Cargo.toml`, di bawah `[dependencies]` (angka versinya mungkin lebih baru di komputermu):
```toml
[dependencies]
rand = "0.10.5"
```
Saat `cargo run` pertama kali, Cargo mengunduh dan meng-compile `rand` (butuh internet, dan sedikit lebih lama). Setelah itu, cara memakainya:
```rust
fn main() {
    let rahasia: u32 = rand::random_range(1..=100);
    println!("Angka acak: {rahasia}");
}
```
`rand::random_range(1..=100)` artinya "beri aku angka acak dari 1 **sampai dengan** 100". Setiap kali program dijalankan, angkanya berbeda.

> ⚠️ Banyak tutorial lama di internet memakai `use rand::Rng;` lalu `rand::thread_rng().gen_range(1..=100)`. Itu cara untuk `rand` versi lama, dan **tidak bisa di-compile** lagi di `rand` 0.10 (`cannot find function thread_rng in crate rand`). Pakai `rand::random_range(1..=100)` seperti di atas.

> 💡 Detail tentang crate, `Cargo.toml`, dan versi dibahas di Day 9. Untuk hari ini, cukup tahu bahwa `cargo add nama_crate` menambahkan library, lalu kamu bisa memakainya dengan `nama_crate::nama_function(...)`.

### Function yang wajib dibuat
```rust
fn baca_input(pesan: &str) -> String
fn ubah_ke_angka(teks: &str) -> u32
fn tebakan_valid(angka: u32) -> bool
fn cek_tebakan(tebakan: u32, rahasia: u32) -> &'static str
fn mau_main_lagi(jawaban: &str) -> bool
```
| Function | Tugasnya | Kenapa tipe ini? |
|---|---|---|
| `baca_input` | Menampilkan `pesan` (pakai `print!` dan `flush`), membaca satu baris, lalu mengembalikan teks yang sudah di-`trim` | `pesan` cukup **dipinjam** (`&str`). Kembaliannya `String` karena teks input **dibuat baru** di dalam function (bagian 1.8) |
| `ubah_ke_angka` | Mengubah teks menjadi angka. Kalau bukan angka, hasilnya `0` | Hanya membaca teks → `&str` |
| `tebakan_valid` | `true` kalau angka di antara 1 dan 100 | Angka itu `Copy`, tidak perlu `&` |
| `cek_tebakan` | Mengembalikan `"terlalu besar"`, `"terlalu kecil"`, atau `"benar"` | Mengembalikan string literal → `&'static str` (bagian 3.8) |
| `mau_main_lagi` | `true` kalau jawabannya `y` atau `Y` | Hanya membaca teks → `&str` |

Kamu boleh (dan disarankan) menambah function lain, misalnya `main_satu_ronde(rahasia: u32)` supaya `main` tetap pendek.

### Membaca angka tanpa crash
Di Day 5, kamu memakai `.parse().expect("...")`, yang membuat program **berhenti** kalau user salah ketik. Untuk game, itu tidak sopan. Ada cara lain:
```rust
fn main() {
    let a = "57".parse::<u32>().unwrap_or(0);
    let b = "abc".parse::<u32>().unwrap_or(0);
    let c = "-5".parse::<u32>().unwrap_or(0);
    println!("a = {a}, b = {b}, c = {c}");

    println!("'57' angka? {}", "57".parse::<u32>().is_ok());
    println!("'lima' angka? {}", "lima".parse::<u32>().is_ok());
}
```
Output:
```
a = 57, b = 0, c = 0
'57' angka? true
'lima' angka? false
```
| Kode | Arti |
|---|---|
| `.parse::<u32>()` | Coba ubah teks menjadi `u32`. Hasilnya bisa **berhasil** atau **gagal** |
| `.unwrap_or(0)` | "Kalau berhasil, ambil angkanya. Kalau gagal, pakai `0` saja." Program **tidak** panic |
| `.is_ok()` | `true` kalau berhasil diubah, `false` kalau gagal |

Triknya: angka `0` bukan tebakan yang sah (tebakan harus 1 sampai 100). Jadi kalau `ubah_ke_angka` menghasilkan `0`, artinya input tidak valid. `"-5"` juga menjadi `0`, karena `u32` tidak bisa negatif.

> 💡 Hasil `.parse()` sebenarnya bertipe **`Result`** (berhasil atau gagal), saudara dekat `Option` yang kamu lihat di bagian 3.6. `Option` dibahas di Day 10 dan `Result` di Day 13. Untuk sekarang, `.unwrap_or(...)` dan `.is_ok()` sudah cukup.

### Contoh sesi
Input user ditulis setelah tanda `:`. Angka rahasia di ronde pertama `42`, di ronde kedua `73`.
```
=== 🎲 Tebak Angka ===
Aku sudah memilih angka 1 sampai 100. Kamu punya 7 kesempatan.

Sisa percobaan: 7
Tebakanmu: 50
50 terlalu besar!

Sisa percobaan: 6
Tebakanmu: abc
⚠️  'abc' bukan angka 1 sampai 100. Coba lagi (percobaan tidak berkurang).

Sisa percobaan: 6
Tebakanmu: 25
25 terlalu kecil!

Sisa percobaan: 5
Tebakanmu: 37
37 terlalu kecil!

Sisa percobaan: 4
Tebakanmu: 45
45 terlalu besar!

Sisa percobaan: 3
Tebakanmu: 42
🎉 Benar! Angkanya 42. Kamu menebak dalam 5 percobaan.

Main lagi? (y/n): y

Sisa percobaan: 7
Tebakanmu: 50
50 terlalu kecil!

Sisa percobaan: 6
Tebakanmu: 75
75 terlalu besar!

Sisa percobaan: 5
Tebakanmu: 62
62 terlalu kecil!

Sisa percobaan: 4
Tebakanmu: 68
68 terlalu kecil!

Sisa percobaan: 3
Tebakanmu: 71
71 terlalu kecil!

Sisa percobaan: 2
Tebakanmu: 74
74 terlalu besar!

Sisa percobaan: 1
Tebakanmu: 72
72 terlalu kecil!

💀 Percobaan habis! Angka rahasianya adalah 73.

Main lagi? (y/n): n
Terima kasih sudah bermain! 👋
```
Kalimat dan emoji boleh kamu ubah sesukamu, asalkan semua aturan main terpenuhi.

**Syarat:**
- Semua function di atas dibuat dan **dipakai** (tidak boleh ada warning `function is never used`)
- `baca_input` adalah satu-satunya tempat yang memanggil `read_line`
- Parameter teks memakai `&str`, bukan `&String` dan bukan `String`
- Function selain `main`, `baca_input`, dan function ronde **tidak boleh** memakai `println!`. Mereka hanya menghitung dan mengembalikan nilai
- Minimal **6 unit test** di dalam `#[cfg(test)] mod tests`, misalnya:
  - `cek_tebakan(80, 42)` hasilnya `"terlalu besar"`
  - `cek_tebakan(10, 42)` hasilnya `"terlalu kecil"`
  - `cek_tebakan(42, 42)` hasilnya `"benar"`
  - `ubah_ke_angka("57")` hasilnya `57`, dan `ubah_ke_angka("abc")` hasilnya `0`
  - `tebakan_valid(1)` dan `tebakan_valid(100)` bernilai `true`, `tebakan_valid(0)` dan `tebakan_valid(101)` bernilai `false`
  - `mau_main_lagi("y")` bernilai `true`, `mau_main_lagi("n")` bernilai `false`
- Program tidak pernah panic, apa pun yang diketik user
- `cargo test` lulus semua
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**

**Petunjuk:**
- Struktur program yang disarankan:
  ```
  main
  └── loop (setiap putaran = satu ronde)
      ├── rahasia = rand::random_range(1..=100)
      ├── main_satu_ronde(rahasia)
      │   └── while sisa > 0
      │       ├── baca_input("Tebakanmu: ")
      │       ├── ubah_ke_angka(&teks), lalu tebakan_valid(...)
      │       │   └── tidak valid? cetak pesan, lalu continue (sisa tidak berkurang)
      │       ├── sisa -= 1
      │       └── cek_tebakan(...): kalau "benar", cetak selamat lalu return
      └── baca_input("Main lagi? (y/n): "), lalu mau_main_lagi(&jawaban): kalau false, break
  ```
- Untuk `baca_input`, lihat lagi bagian "Prompt di baris yang sama: `print!` + `flush`" di Day 5, dan petunjuk `baca_angka` di challenge Day 6. Bedanya, kali ini kembalikan teksnya dengan `input.trim().to_string()`.
- Hasil `cek_tebakan` bisa langsung dibandingkan dengan teks: `if hasil == "benar" { ... }`.
- Untuk `tebakan_valid`, `angka >= 1 && angka <= 100` sudah benar, tapi clippy akan menyarankan `(1..=100).contains(&angka)` (ingat Day 3). Ikuti sarannya.
- Untuk menghitung berapa percobaan yang dipakai: `MAKS_PERCOBAAN - sisa` (setelah `sisa -= 1`). Simpan angka 7 di sebuah `const` (Day 4).
- Tips menang: tebak selalu di **tengah-tengah** rentang yang masih mungkin (50, lalu 25 atau 75, dan seterusnya). Dengan cara ini, 7 tebakan **selalu cukup** untuk angka 1 sampai 100, karena setiap tebakan membuang separuh kemungkinan: 100 → 50 → 25 → 13 → 7 → 4 → 2 → 1.
- Saat mengetes manual, sementara cetak angka rahasianya di awal ronde supaya mudah mengecek "terlalu besar/kecil". Jangan lupa hapus lagi.

**Bonus:**
- **Riwayat tebakan:** simpan tebakan yang sah di array `[u32; 7]` dan catat berapa yang sudah terisi. Di akhir ronde, cetak riwayatnya memakai slice, misalnya `&riwayat[..jumlah]`. Buat function `cetak_riwayat(riwayat: &[u32])`.
- **Tebakan ganda:** kalau user menebak angka yang sama dua kali, beri peringatan dan jangan kurangi percobaan. Petunjuk: `riwayat[..jumlah].contains(&tebakan)`.
- **Level kesulitan:** sebelum ronde dimulai, tanya level (`1` mudah: 1 sampai 50 dengan 10 percobaan, `2` normal: 1 sampai 100 dengan 7 percobaan, `3` sulit: 1 sampai 1000 dengan 10 percobaan). Buat function `batas_level(level: u32) -> (u32, u32)` yang mengembalikan tuple (angka maksimal, jumlah percobaan), lengkap dengan tesnya.
- **Petunjuk panas/dingin:** kalau selisih tebakan dengan rahasia kurang dari 5, tambahkan pesan `"🔥 Sudah dekat!"`. Buat function `sudah_dekat(tebakan: u32, rahasia: u32) -> bool` dengan tes. Hati-hati: `u32` tidak bisa negatif, jadi `tebakan - rahasia` bisa panic kalau `tebakan` lebih kecil. Pakai `tebakan.abs_diff(rahasia)`.
- **Statistik:** hitung berapa ronde dimainkan dan berapa yang dimenangkan, lalu tampilkan saat program selesai.

---

⬅️ **Sebelumnya: [Day 06: Function & Ownership](../D06-Function-Ownership/README.md)**

➡️ **Selanjutnya: [Day 08: Struct, Method & Enum](../D08-Struct-Enum/README.md)**
