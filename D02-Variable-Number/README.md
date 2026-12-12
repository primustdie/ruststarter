# 🦀 Day 02: Variable & Number

> **Target hari ini:** kamu bisa menyimpan data ke dalam variable, menulis komentar di kode, paham apa itu tipe data, mengenal jenis-jenis angka di Rust, dan bisa berhitung dengan benar (termasuk menghindari jebakan-jebakannya).
>
> ⏱️ Perkiraan waktu: 3–4 jam. Kalau terasa berat, pecah jadi 2 sesi: bagian 1–3 dulu, lalu bagian 4–5 besoknya.

## Daftar Isi
1. [Variable](#1-variable)
2. [Comment](#2-comment)
3. [Data Type](#3-data-type)
4. [Number](#4-number)
5. [Numeric Operations](#5-numeric-operations)
6. [Rangkuman](#6-rangkuman)
7. [Challenge](#7-challenge)

> 💡 **Cara memakai materi ini:** folder `D02-Variable-Number` ini sudah berupa project Cargo. Untuk setiap contoh, hapus isi `src/main.rs`, ketik ulang contohnya, lalu jalankan `cargo run`. Ketik sendiri, jangan copy-paste.

---

## 1. Variable

### 🤔 Apa itu?
**Variable** adalah **tempat menyimpan data** yang diberi **nama**. Setelah disimpan, data itu bisa dipakai lagi kapan saja cukup dengan menyebut namanya.

Bayangkan sebuah **kotak berlabel**:
```
   ┌──────────┐      ┌──────────┐
   │    20    │      │ "Komang" │   ← isi kotak (disebut nilai / value)
   └──────────┘      └──────────┘
       umur              nama        ← label kotak (nama variable)
```
- **Label** di kotak = **nama variable** (`umur`, `nama`)
- **Isi** kotak = **nilai** atau *value* (`20`, `"Komang"`)

Kenapa butuh variable? Tanpa variable, kamu harus menulis angka yang sama berulang-ulang. Kalau angkanya berubah, kamu harus mengganti di banyak tempat. Dengan variable, cukup ganti di **satu tempat**.

### Membuat variable dengan `let`
```rust
fn main() {
    let umur = 20;
    let nama = "Komang";

    println!("Nama: {}", nama);
    println!("Umur: {}", umur);
}
```
Output:
```
Nama: Komang
Umur: 20
```

Membedah baris `let umur = 20;`:
| Kode | Arti |
|---|---|
| `let` | Kata kunci untuk **membuat variable baru** ("biarkan ada sebuah kotak...") |
| `umur` | Nama variable (label kotaknya) |
| `=` | **Masukkan** nilai di kanan ke dalam variable di kiri |
| `20` | Nilai yang disimpan |
| `;` | Akhir perintah |

> 💡 Di pemrograman, `=` **bukan** "sama dengan" seperti di matematika. Bacalah `let umur = 20;` sebagai "buat kotak bernama `umur`, lalu **isi** dengan `20`". Tanda `=` seperti ini disebut **assignment** (pemberian nilai).

Istilah baru:
| Istilah | Arti sederhana |
|---|---|
| **Deklarasi** | Membuat variable baru (pakai `let`) |
| **Assignment** | Memasukkan nilai ke variable (pakai `=`) |
| **Nilai** / *value* | Data yang disimpan, misalnya `20` atau `"Komang"` |
| **Keyword** (kata kunci) | Kata yang sudah punya arti khusus di Rust, misalnya `let`, `fn`, `mut` |

### Mencetak variable: `{}` dan `{nama}`
Ada dua cara menyisipkan variable ke dalam `println!`.

**Cara 1: `{}` lalu sebutkan variable setelah koma.** Setiap `{}` diisi berurutan.
```rust
fn main() {
    let nama = "Budi";
    let kota = "Singaraja";
    println!("{} tinggal di {}", nama, kota);
}
```

**Cara 2: tulis nama variable langsung di dalam `{}`.** Lebih mudah dibaca, dan tidak mungkin tertukar urutannya.
```rust
fn main() {
    let nama = "Budi";
    let kota = "Singaraja";
    println!("{nama} tinggal di {kota}");
}
```
Output keduanya sama:
```
Budi tinggal di Singaraja
```

> 💡 Cara 2 (`{nama}`) hanya bisa untuk **nama variable**, bukan perhitungan. `{umur + 1}` akan error. Untuk perhitungan, pakai cara 1: `println!("{}", umur + 1);`

### Memakai variable dalam perhitungan
Variable bisa dipakai untuk menghitung, dan hasilnya disimpan di variable lain:
```rust
fn main() {
    let harga_bakso = 15000;
    let jumlah_porsi = 3;
    let total = harga_bakso * jumlah_porsi;

    println!("Harga satu porsi: {harga_bakso}");
    println!("Jumlah porsi    : {jumlah_porsi}");
    println!("Total bayar     : {total}");
}
```
Output:
```
Harga satu porsi: 15000
Jumlah porsi    : 3
Total bayar     : 45000
```
`*` artinya kali. Operator hitung lengkap dibahas di bagian 5.

### Immutable: tidak bisa diubah (default)
Ini aturan Rust yang paling mengejutkan bagi pemula: **variable di Rust tidak bisa diubah setelah diisi**. Sifat ini disebut **immutable** (*im-* = tidak, *mutable* = bisa diubah).

Analogi: setelah kotak diisi, kotaknya langsung **dilakban**. Kamu masih bisa **melihat** isinya, tapi tidak bisa **menggantinya**.

```rust
fn main() {
    let umur = 20;
    umur = 21;
    println!("{umur}");
}
```
Error:
```
error[E0384]: cannot assign twice to immutable variable `umur`
 --> src/main.rs:3:5
  |
2 |     let umur = 20;
  |         ---- first assignment to `umur`
3 |     umur = 21;
  |     ^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut umur = 20;
  |         +++
```
Artinya: "tidak bisa memberi nilai dua kali ke variable immutable `umur`". Perhatikan bagian `help:`. Rust bahkan memberi tahu perbaikannya: tambahkan `mut`.

**Kenapa Rust dibuat begini?**
- **Aman:** nilai yang seharusnya tetap (misalnya harga, nama) tidak bisa berubah gara-gara salah ketik di baris lain.
- **Mudah dibaca:** kalau kamu melihat `let` tanpa `mut`, kamu langsung yakin nilainya tidak akan berubah sampai akhir. Tidak perlu membaca seluruh kode untuk memastikannya.
- Di program besar, banyak sekali bug terjadi karena nilai berubah diam-diam. Rust memaksa kamu **sengaja** menandai mana yang boleh berubah.

### `mut`: supaya bisa diubah
Kalau nilainya memang perlu berubah, tambahkan `mut` (singkatan *mutable*) setelah `let`:
```rust
fn main() {
    let mut saldo = 50000;
    println!("Saldo awal      : {saldo}");

    saldo = 75000;
    println!("Setelah top up  : {saldo}");

    saldo = saldo - 20000;
    println!("Setelah jajan   : {saldo}");
}
```
Output:
```
Saldo awal      : 50000
Setelah top up  : 75000
Setelah jajan   : 55000
```
Baris `saldo = saldo - 20000;` dibaca dari **kanan dulu**: ambil isi `saldo` (75000), kurangi 20000, lalu masukkan hasilnya (55000) kembali ke `saldo`.

Analogi: kotak dengan `mut` adalah kotak **tanpa lakban**. Isinya boleh dikeluarkan dan diganti.

> 💡 Walaupun pakai `mut`, **jenis** isinya tetap tidak boleh berubah. Kotak angka tetap harus diisi angka, tidak bisa tiba-tiba diisi teks. Ini dibahas di bagian 3.

Kalau kamu menulis `mut` tapi ternyata tidak pernah mengubah nilainya, Rust memberi **warning** (peringatan):
```
warning: variable does not need to be mutable
```
Artinya: "variable ini tidak perlu `mut`". Hapus saja `mut`-nya.

> 💡 **Warning vs error:** **error** membuat program **gagal** di-compile. **Warning** hanya peringatan: program tetap jalan, tapi ada yang sebaiknya dirapikan. Biasakan membuat kode tanpa warning.

### Shadowing: membuat variable baru dengan nama yang sama
Selain `mut`, ada cara lain untuk "mengganti" nilai: tulis `let` **lagi** dengan nama yang sama. Ini disebut **shadowing** (*shadow* = bayangan), karena variable baru "menutupi" variable lama.

```rust
fn main() {
    let harga = 10000;
    println!("Harga awal         : {harga}");

    let harga = harga + 2000;
    println!("Ditambah ongkir    : {harga}");

    let harga = harga * 2;
    println!("Pesan dua          : {harga}");
}
```
Output:
```
Harga awal         : 10000
Ditambah ongkir    : 12000
Pesan dua          : 24000
```
Analogi: kamu **membuat kotak baru**, menempelkan label yang sama (`harga`), lalu menaruhnya **di depan** kotak lama. Saat kamu memanggil `harga`, yang terlihat adalah kotak paling depan.

```
let harga = 10000;            [harga: 10000]
let harga = harga + 2000;     [harga: 12000] menutupi [harga: 10000]
let harga = harga * 2;        [harga: 24000] menutupi yang lain
```

Kelebihan shadowing: **jenis datanya boleh berubah**, karena yang dibuat adalah variable baru.
```rust
fn main() {
    let spasi = "     ";
    let spasi = spasi.len();
    println!("Jumlah spasi: {spasi}");
}
```
Output:
```
Jumlah spasi: 5
```
`.len()` menghitung panjang teks. Awalnya `spasi` berisi **teks**, lalu di-shadow menjadi **angka**. Dengan `mut`, ini tidak mungkin.

### `mut` vs shadowing
| | `mut` | Shadowing |
|---|---|---|
| Cara menulis | `let mut x = 1;` lalu `x = 2;` | `let x = 1;` lalu `let x = 2;` |
| Yang terjadi | Isi kotak **yang sama** diganti | Kotak **baru** dibuat dengan label sama |
| Jenis data boleh berubah? | ❌ Tidak | ✅ Boleh |
| Setelah selesai, masih bisa diubah? | Ya, selama masih `mut` | Tidak (kecuali di-shadow lagi) |
| Kapan dipakai | Nilai yang memang sering berubah (saldo, skor, hitungan) | Mengolah nilai bertahap, lalu hasil akhirnya tetap |

### Aturan penamaan variable
Rust memakai gaya **snake_case**: semua **huruf kecil**, antar kata dipisah **garis bawah** `_` (seperti ular yang memanjang 🐍).

| ✅ Boleh | ❌ Tidak boleh / hindari | Alasan |
|---|---|---|
| `umur`, `nama_lengkap` | `nama lengkap` | Tidak boleh ada spasi |
| `harga_1`, `nilai2` | `1harga` | Tidak boleh diawali angka |
| `total_bayar` | `total-bayar` | `-` dibaca sebagai tanda minus |
| `_sementara` | `let`, `fn`, `mut` | Keyword Rust tidak bisa jadi nama |
| `jumlah_siswa` | `JumlahSiswa`, `jumlahSiswa` | Boleh, tapi Rust memberi warning. Gunakan snake_case |
| `harga_bakso` | `x`, `a1`, `data` | Boleh, tapi tidak jelas isinya apa |

Kalau kamu menulis `let NamaSiswa = "Budi";`, Rust memberi warning sekaligus saran:
```
warning: variable `NamaSiswa` should have a snake case name
 --> src/main.rs:2:9
  |
2 |     let NamaSiswa = "Budi";
  |         ^^^^^^^^^ help: convert the identifier to snake case: `nama_siswa`
```

> 💡 Rust **membedakan huruf besar dan kecil** (*case sensitive*). `umur` dan `Umur` dianggap dua nama yang berbeda.

> 💡 Pilih nama yang **menjelaskan isinya**. `harga_bakso` jauh lebih jelas daripada `hb` atau `x`. Kode lebih sering dibaca daripada ditulis.

### Variable yang tidak dipakai
Kalau kamu membuat variable tapi tidak pernah memakainya, Rust memberi warning:
```rust
fn main() {
    let nama = "Komang";
}
```
```
warning: unused variable: `nama`
 --> src/main.rs:2:9
  |
2 |     let nama = "Komang";
  |         ^^^^ help: if this is intentional, prefix it with an underscore: `_nama`
```
Artinya: "variable `nama` tidak dipakai". Ada dua cara menghilangkannya:
1. **Pakai** variable-nya, misalnya dicetak dengan `println!`.
2. Kalau memang sengaja belum dipakai, beri awalan **garis bawah**: `let _nama = "Komang";`. Awalan `_` memberi tahu Rust: "aku tahu ini belum dipakai, tenang saja".

### Variable harus dibuat sebelum dipakai
Ingat, program berjalan **dari atas ke bawah**. Variable baru ada **setelah** baris `let`-nya.
```rust
fn main() {
    println!("{umur}");
    let umur = 20;
}
```
```
error[E0425]: cannot find value `umur` in this scope
```
Artinya: "tidak menemukan `umur`". Saat baris `println!` dijalankan, kotak `umur` belum dibuat. Pindahkan `let` ke atas.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `let umur = 20;` lalu `umur = 21;` | `cannot assign twice to immutable variable` | Tambahkan `mut`: `let mut umur = 20;` |
| `println!("{umur}");` sebelum `let umur` | `cannot find value umur in this scope` | Buat variable dulu, baru pakai |
| `let umur = 20;` lalu `println!("{}", Umur);` | `cannot find value Umur in this scope` | Huruf besar/kecil harus sama persis |
| `println!("{umur + 1}");` | `invalid format string` | `{}` di dalam teks hanya untuk nama variable. Tulis `println!("{}", umur + 1);` |
| `println!("Umur: {}");` | `1 positional argument in format string, but no arguments were given` | Ada `{}` tapi lupa nilainya. Tulis `println!("Umur: {}", umur);` |
| `let 1nama = "Budi";` | `expected identifier, found 1nama` | Nama tidak boleh diawali angka |
| `let nama-depan = "Budi";` | `expected a pattern, found an expression` | Pakai `_`: `nama_depan` |
| `let harga = 5000` (tanpa `;`) | ``expected `;` `` | Tambahkan `;` di akhir |

### ✍️ Latihan mini
1. Buat variable `nama`, `kota`, dan `hobi` berisi datamu. Cetak dalam satu kalimat memakai cara `{nama}`.
2. Buat variable `mut` bernama `langkah` berisi `0`. Ubah menjadi `1000`, lalu `2500`. Cetak setiap kali berubah.
3. Buat `let berat = 70;`, lalu pakai **shadowing** untuk menambah 2, lalu mengurangi 5. Cetak hasil akhirnya (harusnya `67`).
4. Sengaja hapus `mut` dari soal nomor 2, jalankan, lalu baca error-nya sampai bagian `help:`.

---

## 2. Comment

### 🤔 Apa itu?
**Comment** (komentar) adalah **catatan untuk manusia** di dalam kode. Compiler **mengabaikan** komentar sepenuhnya, jadi komentar tidak memengaruhi jalannya program.

Analogi: catatan pensil di pinggir buku resep, misalnya "*jangan terlalu banyak garam, Budi tidak suka asin*". Masakannya tidak berubah, tapi catatan itu membantu orang yang membaca resepnya, termasuk dirimu sendiri bulan depan.

### Komentar satu baris: `//`
Semua teks setelah `//` sampai akhir baris adalah komentar.
```rust
fn main() {
    // Menghitung total belanja Komang
    let harga_kopi = 18000;
    let jumlah = 2; // dua gelas: untuk Komang dan Budi

    println!("Total: {}", harga_kopi * jumlah);
}
```
Output:
```
Total: 36000
```
Komentar boleh ditulis di **baris sendiri** atau di **akhir baris** kode.

### Komentar banyak baris: `/* ... */`
Semua teks di antara `/*` dan `*/` adalah komentar, walaupun lebih dari satu baris.
```rust
fn main() {
    /*
       Program kasir sederhana.
       Dibuat oleh: Komang
       Hari ke-2 belajar Rust
    */
    let harga = 12000;
    println!("Harga: {harga}");
}
```
Output:
```
Harga: 12000
```

> 💡 Di Rust, gaya `//` jauh lebih sering dipakai, bahkan untuk beberapa baris (tulis `//` di setiap baris). `/* */` jarang dipakai, tapi kamu perlu bisa membacanya.

### Doc comment: `///` (sekilas)
Ada juga komentar khusus dengan **tiga** garis miring: `///`. Ini disebut **doc comment** (komentar dokumentasi). Tulisannya bisa diubah menjadi halaman dokumentasi otomatis dengan perintah `cargo doc`.
```rust
/// Program pertama Komang di Day 2.
/// Mencetak sapaan ke layar.
fn main() {
    println!("Halo dari Day 2!");
}
```
Output:
```
Halo dari Day 2!
```
`///` ditulis **di atas** sesuatu yang ingin dijelaskan, misalnya di atas function. Kamu akan memakainya lebih banyak saat belajar function di Day 6. Untuk sekarang cukup kenali bentuknya.

> 💡 Jangan pakai `///` di dalam function (misalnya di atas `let`). Rust akan memberi warning `unused doc comment` dan menyarankan memakai `//` biasa.

### Kapan perlu menulis komentar?
Kode yang baik sebagian besar bisa "menjelaskan dirinya sendiri" lewat nama variable yang jelas. Komentar dipakai untuk menjelaskan **kenapa**, bukan mengulang **apa** yang sudah terlihat.

❌ Komentar yang tidak berguna (hanya mengulang kode):
```rust
fn main() {
    // buat variable harga berisi 5000
    let harga = 5000;
    println!("{harga}");
}
```

✅ Komentar yang berguna (menjelaskan alasan):
```rust
fn main() {
    // Harga dalam rupiah, tanpa desimal, supaya tidak ada masalah pembulatan
    let harga = 5000;
    println!("{harga}");
}
```

Kapan komentar membantu:
- Menjelaskan **alasan** sebuah keputusan ("kenapa pakai angka ini?")
- Menjelaskan **satuan** (rupiah, kilogram, detik, persen)
- Memberi **judul** untuk bagian-bagian kode yang panjang
- Catatan pekerjaan yang belum selesai, biasanya diawali `TODO`: `// TODO: tambahkan pajak`

### Mematikan kode sementara (*commenting out*)
Komentar juga berguna untuk **mematikan** baris kode tanpa menghapusnya. Ini sering dipakai saat mencoba-coba atau mencari bug.
```rust
fn main() {
    println!("Baris 1");
    // println!("Baris 2");
    println!("Baris 3");
}
```
Output:
```
Baris 1
Baris 3
```
Baris 2 tidak dijalankan karena sudah menjadi komentar. Hapus `//` untuk menghidupkannya lagi.

> 💡 Di VS Code, tekan `Cmd+/` (macOS) atau `Ctrl+/` (Windows) untuk menjadikan baris komentar, atau mengembalikannya. Bisa juga untuk banyak baris sekaligus: blok dulu barisnya, lalu tekan shortcut-nya.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `/ komentar` (garis miring cuma satu) | ``expected expression, found `/` `` | Pakai **dua** garis miring: `// komentar` |
| `/* komentar` tanpa `*/` | `unterminated block comment` | Tutup dengan `*/` |
| `/// catatan` di atas `let` | `warning: unused doc comment` | Pakai `//` biasa di dalam function |
| Komentar yang sudah tidak sesuai dengan kode | (tidak ada error) | Ini paling berbahaya. Kalau kode diubah, ubah juga komentarnya |

### ✍️ Latihan mini
1. Tambahkan komentar judul di atas program dari latihan bagian 1 (nama, kota, hobi), lalu satu komentar di akhir baris yang menjelaskan satuan sebuah angka.
2. Buat program 4 baris `println!`. Matikan baris ke-2 dan ke-3 sekaligus memakai shortcut `Cmd+/` atau `Ctrl+/`.
3. Tulis komentar `/*` tanpa penutup, lalu baca error-nya.

---

## 3. Data Type

### 🤔 Apa itu?
**Data type** (tipe data) adalah **jenis** sebuah nilai. Angka `20`, angka `3.5`, dan teks `"Komang"` adalah jenis data yang berbeda.

Analogi: **wadah di dapur**. Air disimpan di **botol**, telur di **rak telur**, beras di **karung**. Setiap wadah cocok untuk isi tertentu. Kamu tidak menyimpan air di rak telur.

Tipe data menentukan tiga hal:
1. **Nilai apa yang boleh disimpan** (bilangan bulat, desimal, teks, dll.)
2. **Seberapa besar** tempat yang dipakai di memori komputer
3. **Operasi apa yang bisa dilakukan** (angka bisa dikali, teks tidak bisa dibagi)

### Rust adalah bahasa *statically typed*
**Statically typed** artinya: tipe setiap variable **harus sudah diketahui saat compile**, dan **tidak bisa berubah** setelahnya.

| | Statically typed (Rust, Go, Java) | Dynamically typed (Python, JavaScript) |
|---|---|---|
| Kapan tipe dicek | Saat compile, **sebelum** program jalan | Saat program sedang jalan |
| Kalau salah tipe | Program **tidak bisa di-compile** | Program jalan, lalu **error di tengah jalan** |
| Kelebihan | Kesalahan ketahuan lebih awal, program lebih cepat | Menulis kode awal lebih cepat |

Analogi: Rust seperti **petugas yang mengecek tiket sebelum kamu naik kereta**. Agak repot di awal, tapi tidak ada penumpang salah kereta yang baru ketahuan di tengah perjalanan.

### Type inference: compiler menebak tipe
Selama ini kita tidak pernah menulis tipe, kan? Itu karena Rust **menebak** tipenya dari nilai yang diberikan. Ini disebut **type inference** (*inference* = menyimpulkan).
```rust
fn main() {
    let umur = 20; // Rust menebak: bilangan bulat, tipe i32
    let tinggi = 165.5; // Rust menebak: desimal, tipe f64
    let nama = "Budi"; // Rust menebak: teks, tipe &str

    println!("{nama}, {umur} tahun, tinggi {tinggi} cm");
}
```
Output:
```
Budi, 20 tahun, tinggi 165.5 cm
```

> 💡 Di VS Code dengan rust-analyzer, tipe hasil tebakan Rust muncul samar-samar di sebelah nama variable, misalnya `umur: i32`. Kamu juga bisa **mengarahkan mouse** ke nama variable untuk melihat tipenya. Ini cara termudah untuk belajar tipe data.

### Type annotation: menulis tipe sendiri
Kamu juga bisa menulis tipenya sendiri. Ini disebut **type annotation** (anotasi = keterangan tambahan).
```rust
fn main() {
    let umur: u8 = 20;
    let tinggi: f32 = 165.5;
    let tahun: i32 = 2026;

    println!("Umur {umur}, tinggi {tinggi}, tahun {tahun}");
}
```
Output:
```
Umur 20, tinggi 165.5, tahun 2026
```

Membedah `let umur: u8 = 20;`:
| Kode | Arti |
|---|---|
| `let umur` | Buat variable bernama `umur` |
| `:` | "dengan tipe..." |
| `u8` | Tipenya `u8` (bilangan bulat kecil, tidak bisa minus; dibahas di bagian 4) |
| `= 20;` | Isi dengan `20` |

**Kapan perlu menulis tipe sendiri?**
- Saat kamu ingin tipe **selain** tebakan default (misalnya `u8` untuk umur, bukan `i32`)
- Saat Rust **tidak bisa menebak** dan meminta kamu menuliskannya (contohnya ada di bagian 5)
- Saat ingin kode lebih jelas bagi pembaca

### Tipe default
Kalau tidak ada petunjuk lain, tebakan Rust adalah:
| Nilai yang ditulis | Tipe default |
|---|---|
| Bilangan bulat, misalnya `5`, `-20`, `1000` | `i32` |
| Bilangan desimal, misalnya `2.5`, `0.1`, `10.0` | `f64` |
| Teks dalam kutip dua, misalnya `"Halo"` | `&str` |

Tapi Rust cukup pintar: kalau nanti variable itu dipakai di tempat yang butuh tipe lain, tebakannya menyesuaikan.
```rust
fn main() {
    let a = 5; // belum jelas, bisa i32, u8, dll.
    let b: u8 = a; // a dimasukkan ke u8, jadi Rust menyimpulkan a juga u8
    println!("{a} {b}");
}
```
Output:
```
5 5
```

### Peta tipe data di Rust
Tipe data dasar di Rust dibagi dua kelompok besar:

| Kelompok | Arti | Tipe | Contoh nilai | Dipelajari |
|---|---|---|---|---|
| **Scalar** (tunggal) | Menyimpan **satu** nilai | Integer (bilangan bulat) | `20`, `-5` | **Hari ini** |
| | | Float (desimal) | `3.5`, `-0.25` | **Hari ini** |
| | | Boolean (benar/salah) | `true`, `false` | Day 3 |
| | | Char (satu karakter) | `'A'`, `'🦀'` | Day 3 |
| **Compound** (gabungan) | Menyimpan **beberapa** nilai sekaligus | Tuple | `("Budi", 20)` | Day 3 |
| | | Array | `[80, 90, 75]` | Day 3 |

Teks (`&str` dan `String`) punya pembahasan sendiri di Day 4. Untuk sekarang, cukup tahu bahwa teks dalam kutip dua bertipe `&str`.

### Error paling sering: `mismatched types`
Karena tipe tidak boleh berubah, memasukkan nilai yang **tidak cocok** dengan tipenya akan error.
```rust
fn main() {
    let umur: i32 = "dua puluh";
    println!("{umur}");
}
```
Error:
```
error[E0308]: mismatched types
 --> src/main.rs:2:21
  |
2 |     let umur: i32 = "dua puluh";
  |               ---   ^^^^^^^^^^^ expected `i32`, found `&str`
  |               |
  |               expected due to this
```
Cara membacanya:
- `mismatched types` = "tipenya tidak cocok"
- `expected i32` = Rust **mengharapkan** `i32` (bilangan bulat)
- `found &str` = tapi yang **ditemukan** adalah `&str` (teks)
- `expected due to this` = menunjuk ke `i32`, yaitu **alasan** Rust mengharapkan bilangan bulat

Error yang sama muncul kalau variable `mut` diisi nilai dengan tipe berbeda:
```rust
fn main() {
    let mut nilai = 80;
    nilai = "delapan puluh";
    println!("{nilai}");
}
```
Kotak `nilai` sudah ditetapkan sebagai kotak angka sejak baris pertama, jadi tidak bisa diisi teks.

> 💡 Kalau `expected` dan `found` sudah dibaca, biasanya perbaikannya langsung terlihat: ubah nilainya, atau ubah tipenya.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `let umur: i32 = "dua puluh";` | `mismatched types` (expected `i32`, found `&str`) | Isi dengan angka: `let umur: i32 = 20;` |
| `let mut x = 5;` lalu `x = "lima";` | `mismatched types` | `mut` tidak mengizinkan ganti tipe. Pakai shadowing: `let x = "lima";` |
| `let x: f64 = 2;` | `mismatched types` (expected `f64`, found integer) | Float wajib pakai titik: `let x: f64 = 2.0;` |
| `let x: i32 = 2;` lalu `let y: i64 = x * 3;` | `mismatched types` (expected `i64`, found `i32`) | Samakan tipenya, atau konversi dengan `as` (bagian 5) |
| `let umur: I32 = 20;` | `cannot find type I32 in this scope` | Nama tipe huruf kecil: `i32` |

### ✍️ Latihan mini
1. Buat 3 variable **tanpa** menulis tipe: bilangan bulat, desimal, dan teks. Arahkan mouse ke setiap variable di VS Code. Tipe apa yang ditebak Rust?
2. Tulis ulang ketiganya **dengan** type annotation.
3. Buat `let jumlah: i32 = 10.5;`. Baca error-nya: apa yang `expected`, dan apa yang `found`?

---

## 4. Number

### 🤔 Apa itu?
Angka adalah tipe data yang paling sering dipakai. Rust membagi angka menjadi dua keluarga:

| Keluarga | Arti | Contoh | Nama tipe |
|---|---|---|---|
| **Integer** | Bilangan **bulat**, tanpa koma | `0`, `20`, `-5`, `1000000` | `i8` ... `i128`, `u8` ... `u128`, `isize`, `usize` |
| **Float** | Bilangan **desimal**, dengan titik | `3.5`, `-0.25`, `10.0` | `f32`, `f64` |

> 💡 Di Rust (dan hampir semua bahasa pemrograman), desimal memakai **titik**, bukan koma. Tulis `3.5`, bukan `3,5`.

Kenapa ada begitu banyak tipe angka? Karena setiap tipe punya **ukuran** yang berbeda. Ukuran menentukan **seberapa besar** angka yang bisa disimpan dan **seberapa banyak memori** yang dipakai.

### Signed vs unsigned
Huruf pertama nama tipe integer menunjukkan apakah angkanya **boleh negatif**:

| Huruf | Singkatan | Arti | Analogi |
|---|---|---|---|
| `i` | *integer* (**signed**) | Boleh **negatif** dan positif | **Termometer**: bisa di bawah nol (-5°C) |
| `u` | ***u**nsigned* | **Hanya 0 ke atas**, tidak bisa negatif | **Meteran / odometer motor**: tidak pernah minus |

*Signed* artinya "punya tanda" (tanda `+` atau `-`). *Unsigned* artinya "tanpa tanda", jadi selalu positif.

### Angka setelah huruf: ukuran dalam bit
Angka setelah `i` atau `u` adalah **jumlah bit** yang dipakai. **Bit** adalah satuan terkecil memori komputer, isinya hanya `0` atau `1`.

Analogi: **odometer** (penghitung kilometer) dengan jumlah digit tertentu. Odometer 3 digit maksimal `999`. Odometer 6 digit bisa sampai `999999`. Semakin banyak digit, semakin besar angka yang muat. Bit juga begitu: semakin banyak bit, semakin besar jangkauan angkanya.

Contoh `u8`: 8 bit menghasilkan 2⁸ = **256** kemungkinan nilai, yaitu `0` sampai `255`.
Contoh `i8`: juga 256 kemungkinan, tapi dibagi dua untuk negatif dan positif, jadi `-128` sampai `127`.

### Tabel tipe integer
| Tipe | Ukuran | Nilai minimum | Nilai maksimum | Contoh pemakaian |
|---|---|---|---|---|
| `i8` | 8 bit | -128 | 127 | Suhu kulkas, nilai kecil yang bisa minus |
| `u8` | 8 bit | 0 | 255 | Umur, nilai warna RGB (0–255) |
| `i16` | 16 bit | -32.768 | 32.767 | Ketinggian tempat (meter, bisa minus) |
| `u16` | 16 bit | 0 | 65.535 | Nomor port jaringan, jumlah halaman buku |
| `i32` | 32 bit | sekitar -2,1 miliar | sekitar 2,1 miliar | **Default.** Angka sehari-hari |
| `u32` | 32 bit | 0 | sekitar 4,2 miliar | Jumlah pengunjung, jumlah produk |
| `i64` | 64 bit | sekitar -9,2 × 10¹⁸ | sekitar 9,2 × 10¹⁸ | Uang dalam rupiah, saldo, waktu dalam milidetik |
| `u64` | 64 bit | 0 | sekitar 1,8 × 10¹⁹ | ID data di database, ukuran file |
| `i128` | 128 bit | sangat kecil | sangat besar | Hitungan yang benar-benar raksasa (jarang) |
| `u128` | 128 bit | 0 | sangat besar | Sama, jarang dipakai |
| `isize` | tergantung komputer | | | Jarang dipakai langsung |
| `usize` | tergantung komputer | 0 | | **Posisi dan jumlah elemen** (Day 3) |

> 💡 Di tabel, titik pada `32.768` hanya pemisah ribuan cara Indonesia supaya mudah dibaca. Di dalam kode Rust, **jangan** pakai titik sebagai pemisah ribuan. Pakai `_` (dibahas di bawah).

**`isize` dan `usize`** ukurannya mengikuti komputer yang menjalankan program. Di komputer 64-bit (hampir semua laptop sekarang), `usize` sama besarnya dengan `u64`. Tipe `usize` akan sering kamu temui untuk menghitung jumlah elemen dan posisi data, misalnya pada array di Day 3.

**Cara memilih tipe, versi pemula:**
1. Tidak yakin? Pakai **`i32`** (default).
2. Angkanya bisa sangat besar (uang, jumlah penduduk)? Pakai **`i64`** atau **`u64`**.
3. Jumlah atau posisi data? Rust biasanya meminta **`usize`**.
4. Ingin menghemat memori dan yakin angkanya kecil? Baru pakai `u8`, `i16`, dan lainnya.

### Melihat batas setiap tipe: `MIN` dan `MAX`
Setiap tipe integer punya nilai **`MIN`** (terkecil) dan **`MAX`** (terbesar). Cara memanggilnya: `nama_tipe::MIN` atau `nama_tipe::MAX`. Tanda `::` artinya "milik", jadi `i32::MAX` dibaca "MAX milik i32".
```rust
fn main() {
    println!("u8  : {} sampai {}", u8::MIN, u8::MAX);
    println!("i8  : {} sampai {}", i8::MIN, i8::MAX);
    println!("i16 : {} sampai {}", i16::MIN, i16::MAX);
    println!("i32 : {} sampai {}", i32::MIN, i32::MAX);
    println!("u32 : {} sampai {}", u32::MIN, u32::MAX);
    println!("i64 : {} sampai {}", i64::MIN, i64::MAX);
    println!("u64 : {} sampai {}", u64::MIN, u64::MAX);
}
```
Output:
```
u8  : 0 sampai 255
i8  : -128 sampai 127
i16 : -32768 sampai 32767
i32 : -2147483648 sampai 2147483647
u32 : 0 sampai 4294967295
i64 : -9223372036854775808 sampai 9223372036854775807
u64 : 0 sampai 18446744073709551615
```

### Float: bilangan desimal
Ada dua tipe float:
| Tipe | Ukuran | Ketelitian | Kapan dipakai |
|---|---|---|---|
| `f32` | 32 bit | Sekitar 6–7 digit | Grafis dan game, saat butuh hemat memori |
| `f64` | 64 bit | Sekitar 15–16 digit | **Default.** Hampir semua keperluan |

```rust
fn main() {
    let berat_badan = 62.5; // f64 (default)
    let suhu: f32 = -3.25;
    let ipk: f64 = 3.75;

    println!("Berat: {berat_badan} kg");
    println!("Suhu : {suhu} derajat");
    println!("IPK  : {ipk}");
}
```
Output:
```
Berat: 62.5 kg
Suhu : -3.25 derajat
IPK  : 3.75
```

**Nilai float wajib punya titik.** `2` adalah integer, sedangkan `2.0` adalah float. Ini penting karena Rust tidak otomatis mengubah integer menjadi float.

Satu hal yang sering membingungkan: saat dicetak dengan `{}`, float yang angka desimalnya nol **tidak menampilkan** `.0`.
```rust
fn main() {
    let jarak: f64 = 4.0;
    println!("{jarak}");
    println!("{:.1}", jarak);
}
```
Output:
```
4
4.0
```
Nilainya tetap float. Hanya tampilannya yang ringkas. `{:.1}` memaksa menampilkan 1 angka di belakang titik (dibahas lengkap di bagian 5).

### Float tidak selalu tepat
Komputer menyimpan float dalam bentuk biner (`0` dan `1`), sehingga beberapa desimal tidak bisa disimpan dengan **tepat sempurna**.
```rust
fn main() {
    let a = 0.1;
    let b = 0.2;
    println!("{}", a + b);
}
```
Output:
```
0.30000000000000004
```
Ini bukan bug Rust. Semua bahasa pemrograman mengalaminya. Mirip seperti 1/3 yang dalam desimal menjadi `0.3333...` dan tidak pernah tepat.

> 💡 Karena itu, untuk **uang**, programmer biasanya memakai **integer dalam satuan terkecil**. Di Indonesia mudah: simpan dalam **rupiah utuh** (`i64`), bukan desimal. Kalau harus ada sen, simpan dalam sen (Rp 1.250,50 disimpan sebagai `125050`).

### Cara menulis angka (*literal*)
**Literal** adalah nilai yang ditulis langsung di kode, misalnya `20` atau `3.5`. Rust punya beberapa cara menulis literal angka:

| Cara tulis | Arti | Nilainya |
|---|---|---|
| `1_000_000` | `_` sebagai pemisah ribuan, supaya mudah dibaca | 1000000 |
| `0xff` | **Hexadecimal** (basis 16), awalan `0x` | 255 |
| `0o77` | **Octal** (basis 8), awalan `0o` | 63 |
| `0b1010` | **Binary** (basis 2), awalan `0b` | 10 |
| `5u8` atau `5_u8` | Angka 5 dengan tipe `u8` (**suffix** / akhiran tipe) | 5 (tipe `u8`) |
| `2.0` | Float | 2.0 |
| `2.5e3` | **Notasi ilmiah**: 2.5 × 10³ | 2500.0 |

```rust
fn main() {
    let gaji = 7_500_000;
    let warna_hex = 0xff;
    let izin_file = 0o755;
    let biner = 0b1010;
    let kecil = 200u8;
    let jarak_bumi_bulan = 3.844e5; // dalam km

    println!("Gaji        : {gaji}");
    println!("Hex 0xff    : {warna_hex}");
    println!("Octal 0o755 : {izin_file}");
    println!("Biner 0b1010: {biner}");
    println!("200u8       : {kecil}");
    println!("Bumi-Bulan  : {jarak_bumi_bulan} km");
}
```
Output:
```
Gaji        : 7500000
Hex 0xff    : 255
Octal 0o755 : 493
Biner 0b1010: 10
200u8       : 200
Bumi-Bulan  : 384400 km
```
Perhatikan: `_` hanya membantu **kamu** membaca. Saat dicetak, angkanya tampil tanpa `_`.

> 💡 Hexadecimal, octal, dan binary jarang dipakai pemula. Cukup kenali bentuknya. Yang **wajib** kamu biasakan adalah `_` untuk angka besar: `1_000_000` jauh lebih mudah dibaca daripada `1000000`.

### Overflow: angka melebihi batas
Apa yang terjadi kalau angka melebihi `MAX` tipenya? Ini disebut **overflow** (meluap).

Analogi: **odometer motor 3 digit**. Kalau sudah `999` lalu motor jalan 1 km lagi, angkanya **kembali ke `000`**. Komputer bisa mengalami hal yang mirip, dan hasilnya jelas salah.

Rust menangani overflow dengan tiga cara, tergantung situasinya:

**1. Kalau ketahuan saat compile: error.** Misalnya angka literal tidak muat di tipenya:
```rust
fn main() {
    let x: u8 = 256;
    println!("{x}");
}
```
```
error: literal out of range for `u8`
 --> src/main.rs:2:17
  |
2 |     let x: u8 = 256;
  |                 ^^^
  |
  = note: the literal `256` does not fit into the type `u8` whose range is `0..=255`
```
Artinya: "angka `256` tidak muat di `u8` yang jangkauannya `0` sampai `255`".

**2. Kalau baru ketahuan saat program jalan (mode debug): panic.** **Panic** artinya program **berhenti paksa** dengan pesan error, karena Rust lebih memilih berhenti daripada melanjutkan dengan angka yang salah.
```rust
fn main() {
    let mut stok: u8 = 255;
    stok += 1;
    println!("{stok}");
}
```
`stok += 1` artinya "tambah `stok` dengan 1" (dibahas di bagian 5). Program ini lolos compile, tapi saat dijalankan dengan `cargo run`:
```
thread 'main' (12345) panicked at src/main.rs:3:5:
attempt to add with overflow
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
`attempt to add with overflow` = "mencoba menjumlah, tapi hasilnya meluap". Angka di dalam kurung (`12345`) bisa berbeda di komputermu.

**3. Di mode release (`cargo build --release`): angkanya berputar diam-diam.** `255 + 1` menjadi `0`, persis seperti odometer. Tidak ada error, tapi hasilnya salah. Karena itu, pilih tipe yang cukup besar sejak awal.

### Mengatur overflow sendiri (sekilas)
Kalau kamu tahu sebuah hitungan **mungkin** meluap, Rust menyediakan method khusus. **Method** adalah perintah yang "menempel" pada sebuah nilai, dipanggil dengan titik: `nilai.nama_method(...)`.

| Method | Kalau meluap | Contoh `u8`: `250` ditambah `10` |
|---|---|---|
| `checked_add` | Memberi tahu bahwa gagal (`None`) | `None` |
| `wrapping_add` | Berputar seperti odometer | `4` |
| `saturating_add` | Berhenti di batas maksimum | `255` |

```rust
fn main() {
    let nyawa: u8 = 250;

    println!("checked    : {:?}", nyawa.checked_add(10));
    println!("checked    : {:?}", nyawa.checked_add(3));
    println!("wrapping   : {}", nyawa.wrapping_add(10));
    println!("saturating : {}", nyawa.saturating_add(10));
}
```
Output:
```
checked    : None
checked    : Some(253)
wrapping   : 4
saturating : 255
```
- `Some(253)` artinya "berhasil, hasilnya 253". `None` artinya "gagal, tidak ada hasil". Bentuk `Some`/`None` ini akan dipelajari lebih dalam nanti.
- `{:?}` adalah cara mencetak untuk nilai yang tidak bisa dicetak dengan `{}` biasa, seperti `Some(...)`. Untuk sekarang, cukup ingat: kalau `{}` error, coba `{:?}`.
- Selain `_add`, ada juga versi untuk kurang (`_sub`) dan kali (`_mul`), misalnya `saturating_sub`.

> 💡 `saturating_sub` berguna untuk nilai yang tidak boleh di bawah nol, misalnya stok barang: `stok.saturating_sub(5)` tidak akan pernah menghasilkan angka minus.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `let x: u8 = 256;` | ``literal out of range for `u8` `` | Pilih tipe lebih besar, misalnya `u16` |
| `let x: i32 = 3_000_000_000;` | ``literal out of range for `i32` `` | Pakai `i64` (atau `u32`, sesuai saran `help:` dari Rust) |
| `let x: u8 = -1;` | ``cannot apply unary operator `-` to type `u8` `` | Tipe `u` tidak bisa negatif. Pakai `i8`/`i32` |
| `let x: f64 = 2;` | `mismatched types` (expected `f64`, found integer) | Tulis `2.0` |
| `let harga = 1.500.000;` | ``{float} is a primitive type and therefore doesn't have fields`` | Titik dianggap tanda desimal, jadi Rust bingung. Pakai `_`: `1_500_000` |
| `255u8` ditambah 1 saat program jalan | `attempt to add with overflow` (panic) | Pakai tipe lebih besar, atau `checked_add`/`saturating_add` |

### ✍️ Latihan mini
1. Cetak `MIN` dan `MAX` untuk `i128` dan `u128`. Seberapa panjang angkanya?
2. Tipe apa yang paling cocok untuk: (a) umur manusia, (b) suhu di puncak gunung, (c) jumlah penduduk Indonesia, (d) saldo rekening dalam rupiah? Tulis variable-nya dengan type annotation.
3. Tulis harga rumah `Rp 850.000.000` sebagai variable Rust dengan `_`, lalu cetak.
4. Buat `let mut skor: u8 = 250;`, lalu tambahkan `10` dengan `+=`. Jalankan dan baca pesan panic-nya. Lalu ganti dengan `skor = skor.saturating_add(10);`. Apa hasilnya?

---

## 5. Numeric Operations

### 🤔 Apa itu?
**Numeric operations** (operasi angka) adalah perhitungan: tambah, kurang, kali, bagi, dan sisa bagi. Simbol untuk perhitungan disebut **operator**, dan angka yang dihitung disebut **operand**.

```
   7    +    3
   ↑    ↑    ↑
operand │ operand
     operator
```

### Lima operator dasar
| Operator | Arti | Contoh | Hasil |
|---|---|---|---|
| `+` | Tambah | `7 + 3` | `10` |
| `-` | Kurang | `7 - 3` | `4` |
| `*` | Kali | `7 * 3` | `21` |
| `/` | Bagi | `7 / 3` | `2` (bukan 2.33!) |
| `%` | Sisa bagi (*remainder*) | `7 % 3` | `1` |

```rust
fn main() {
    let uang_budi = 50000;
    let uang_komang = 30000;

    println!("Tambah : {}", uang_budi + uang_komang);
    println!("Kurang : {}", uang_budi - uang_komang);
    println!("Kali   : {}", uang_komang * 2);
    println!("Bagi   : {}", uang_budi / 4);
    println!("Sisa   : {}", uang_budi % 3);
}
```
Output:
```
Tambah : 80000
Kurang : 20000
Kali   : 60000
Bagi   : 12500
Sisa   : 2
```

### Pembagian integer: sisanya dibuang
Ini jebakan nomor satu bagi pemula. Kalau **kedua angka integer**, hasil pembagian juga integer, dan bagian desimalnya **dibuang** (bukan dibulatkan).
```rust
fn main() {
    let kue = 7;
    let orang = 2;

    println!("Setiap orang dapat: {} kue", kue / orang);
    println!("Sisa kue          : {}", kue % orang);
}
```
Output:
```
Setiap orang dapat: 3 kue
Sisa kue          : 1
```
Analogi: **membagi 7 kue utuh ke 2 orang**. Kuenya tidak dipotong, jadi masing-masing dapat 3, dan sisa 1 kue. `/` memberi "dapat berapa", `%` memberi "sisa berapa".

Pembuangan desimal selalu **ke arah nol**, bukan dibulatkan:
| Hitungan | Hasil sebenarnya | Hasil integer di Rust |
|---|---|---|
| `7 / 2` | 3.5 | `3` |
| `9 / 10` | 0.9 | `0` (bukan 1!) |
| `-7 / 2` | -3.5 | `-3` |

Kalau butuh hasil desimal, **kedua angka harus float**:
```rust
fn main() {
    println!("{}", 7 / 2);
    println!("{}", 7.0 / 2.0);
}
```
Output:
```
3
3.5
```

### Sisa bagi `%`: kegunaan sehari-hari
`%` terlihat sepele, tapi sangat sering dipakai:

**1. Konversi satuan waktu** (menit ke jam dan menit):
```rust
fn main() {
    let durasi_film = 135; // dalam menit
    let jam = durasi_film / 60;
    let menit = durasi_film % 60;
    println!("Durasi: {jam} jam {menit} menit");
}
```
Output:
```
Durasi: 2 jam 15 menit
```

**2. Mengambil digit terakhir** sebuah angka:
```rust
fn main() {
    let nomor_antrean = 1234;
    println!("Digit terakhir: {}", nomor_antrean % 10);
}
```
Output:
```
Digit terakhir: 4
```

**3. Mengecek genap atau ganjil:** `angka % 2` hasilnya `0` kalau genap, `1` kalau ganjil. (Cara memakai hasil ini untuk membuat keputusan dipelajari di Day 5.)
```rust
fn main() {
    println!("8 % 2 = {}", 8 % 2);
    println!("9 % 2 = {}", 9 % 2);
}
```
Output:
```
8 % 2 = 0
9 % 2 = 1
```

**4. Pecahan uang** (berapa lembar Rp 50.000 dan sisanya):
```rust
fn main() {
    let uang = 175_000;
    let lembar_50rb = uang / 50_000;
    let sisa = uang % 50_000;
    println!("{lembar_50rb} lembar Rp 50.000, sisa Rp {sisa}");
}
```
Output:
```
3 lembar Rp 50.000, sisa Rp 25000
```

### Tidak bisa mencampur tipe
Di Rust, operasi hanya boleh antara angka dengan **tipe yang sama**. `i32` tidak bisa langsung ditambah `f64`.
```rust
fn main() {
    let jumlah: i32 = 3;
    let harga: f64 = 2.5;
    println!("{}", jumlah * harga);
}
```
Error:
```
error[E0277]: cannot multiply `i32` by `f64`
```
Bahkan `i32` dan `i64` pun tidak bisa dicampur. Kenapa Rust seketat ini? Supaya tidak ada konversi diam-diam yang bisa membuang angka tanpa kamu sadari. Kamu harus **sengaja** mengonversi.

### Casting dengan `as`: mengubah tipe angka
**Casting** artinya mengubah sebuah nilai ke tipe lain. Di Rust caranya dengan kata kunci `as`.
```rust
fn main() {
    let jumlah: i32 = 3;
    let harga: f64 = 2.5;

    let total = jumlah as f64 * harga;
    println!("Total: {total}");
}
```
Output:
```
Total: 7.5
```
`jumlah as f64` artinya "ambil nilai `jumlah`, perlakukan sebagai `f64`". Variable `jumlah` sendiri **tidak berubah**, ia tetap `i32`.

**Contoh nyata: menghitung rata-rata.** Total dan jumlah biasanya integer, tapi rata-ratanya perlu desimal:
```rust
fn main() {
    let total_nilai: i32 = 255;
    let jumlah_ujian: i32 = 3;

    let salah = total_nilai / jumlah_ujian;
    let benar = total_nilai as f64 / jumlah_ujian as f64;

    println!("Tanpa as: {salah}");
    println!("Dengan as: {benar}");
}
```
Output:
```
Tanpa as: 85
Dengan as: 85
```
Lho, sama? Karena 255 / 3 memang tepat 85. Ganti `total_nilai` menjadi `256`, lalu jalankan lagi:
```
Tanpa as: 85
Dengan as: 85.33333333333333
```
Sekarang terlihat bedanya: tanpa `as`, desimalnya hilang.

> 💡 Perhatikan **posisi** `as`. `(total_nilai / jumlah_ujian) as f64` **tetap salah**, karena pembagiannya sudah terjadi sebagai integer (desimal sudah dibuang), baru setelah itu diubah ke float. Ubah ke float **sebelum** membagi.

### ⚠️ Jebakan `as`
`as` tidak pernah error, tapi bisa **diam-diam mengubah nilai**:

| Kode | Hasil | Penjelasan |
|---|---|---|
| `3.99 as i32` | `3` | Float ke integer: desimal **dipotong**, tidak dibulatkan |
| `-3.99 as i32` | `-3` | Dipotong ke arah nol |
| `300.7 as u8` | `255` | Float yang terlalu besar ditahan di `MAX` |
| `-5.0 as u8` | `0` | Float negatif ke unsigned ditahan di `0` |
| `300_i32 as u8` | `44` | Integer yang terlalu besar **berputar** (300 - 256 = 44) |
| `-1_i32 as u8` | `255` | Integer negatif ke unsigned juga berputar |

```rust
fn main() {
    let nilai: f64 = 3.99;
    let besar: i32 = 300;
    let minus: i32 = -1;

    println!("{}", nilai as i32);
    println!("{}", besar as u8);
    println!("{}", minus as u8);
}
```
Output:
```
3
44
255
```

> 💡 Aturan aman: `as` untuk mengubah ke tipe yang **lebih besar** (misalnya `i32` ke `i64` atau `i32` ke `f64`) selalu aman. Mengubah ke tipe yang **lebih kecil**, atau dari float ke integer, perlu hati-hati. Kalau ingin membulatkan, pakai `.round()` dulu (dibahas di bawah), baru `as`.

### Compound assignment: `+=`, `-=`, dan teman-temannya
Menulis `saldo = saldo + 1000;` itu panjang. Ada versi singkatnya:

| Singkat | Sama dengan | Arti |
|---|---|---|
| `x += 5` | `x = x + 5` | Tambah 5 |
| `x -= 5` | `x = x - 5` | Kurangi 5 |
| `x *= 5` | `x = x * 5` | Kali 5 |
| `x /= 5` | `x = x / 5` | Bagi 5 |
| `x %= 5` | `x = x % 5` | Ganti dengan sisa bagi 5 |

Ini disebut **compound assignment** (assignment gabungan). Karena mengubah isi variable, variable-nya **wajib `mut`**.
```rust
fn main() {
    let mut poin = 100;
    println!("Awal          : {poin}");

    poin += 50;
    println!("Menang        : {poin}");

    poin -= 30;
    println!("Kena penalti  : {poin}");

    poin *= 2;
    println!("Bonus x2      : {poin}");

    poin /= 4;
    println!("Dibagi 4 tim  : {poin}");
}
```
Output:
```
Awal          : 100
Menang        : 150
Kena penalti  : 120
Bonus x2      : 240
Dibagi 4 tim  : 60
```

> 💡 Ingat contoh `saldo = saldo - 20000;` di bagian 1? Kalau kamu menjalankan `cargo clippy` pada kode itu, clippy akan menyarankan versi singkatnya: `saldo -= 20000;`.

> 💡 Rust **tidak punya** `x++` atau `x--` seperti beberapa bahasa lain. Tulis `x += 1` atau `x -= 1`.

### Urutan operasi (*operator precedence*)
Sama seperti matematika di sekolah: **kali, bagi, dan sisa bagi dikerjakan dulu**, baru tambah dan kurang. Kalau setingkat, dikerjakan **dari kiri ke kanan**.

| Urutan | Operator |
|---|---|
| 1 (pertama) | `( )` tanda kurung |
| 2 | `*` `/` `%` |
| 3 (terakhir) | `+` `-` |

```rust
fn main() {
    println!("{}", 2 + 3 * 4);
    println!("{}", (2 + 3) * 4);
    println!("{}", 20 - 6 - 4);
    println!("{}", 20 / 2 * 5);
}
```
Output:
```
14
20
10
50
```
- `2 + 3 * 4`: kali dulu (12), lalu tambah 2 = `14`
- `(2 + 3) * 4`: kurung dulu (5), lalu kali 4 = `20`
- `20 - 6 - 4`: dari kiri, 14 lalu 10 = `10`
- `20 / 2 * 5`: dari kiri, 10 lalu 50 = `50`

> 💡 Kalau ragu, **pakai tanda kurung**. `harga - (harga * diskon / 100)` lebih mudah dibaca daripada mengandalkan hafalan urutan, dan hasilnya pasti sesuai maksudmu.

### Method angka yang sering dipakai
Selain operator, angka punya banyak **method** (ingat: perintah yang dipanggil dengan titik, misalnya `x.abs()`).

**Method untuk integer dan float:**
Di tabel ini, anggap `x` adalah variable yang sudah punya tipe jelas, misalnya `let x: i32 = -15;`.

| Method | Arti | Kalau `x` = | Contoh | Hasil |
|---|---|---|---|---|
| `abs()` | Nilai mutlak (hilangkan tanda minus) | `-15` | `x.abs()` | `15` |
| `pow(n)` | Pangkat `n` (khusus integer) | `2` | `x.pow(10)` | `1024` |
| `min(b)` | Pilih yang **lebih kecil** | `8` | `x.min(3)` | `3` |
| `max(b)` | Pilih yang **lebih besar** | `8` | `x.max(3)` | `8` |

**Method khusus float:**
Di sini `x` bertipe `f64`, misalnya `let x: f64 = 2.5;`.

| Method | Arti | Kalau `x` = | Contoh | Hasil |
|---|---|---|---|---|
| `sqrt()` | Akar kuadrat | `16.0` | `x.sqrt()` | `4` |
| `round()` | Bulatkan ke terdekat | `2.5` / `2.4` | `x.round()` | `3` / `2` |
| `floor()` | Bulatkan **ke bawah** | `2.9` | `x.floor()` | `2` |
| `ceil()` | Bulatkan **ke atas** | `2.1` | `x.ceil()` | `3` |
| `trunc()` | Buang desimal | `-2.9` | `x.trunc()` | `-2` |
| `powi(n)` | Pangkat bilangan bulat | `1.5` | `x.powi(2)` | `2.25` |
| `powf(n)` | Pangkat desimal | `9.0` | `x.powf(0.5)` | `3` |

```rust
fn main() {
    let utang: i32 = -15000;
    let dasar: i32 = 2;
    let skor_a: i32 = 80;
    let skor_b: i32 = 95;

    println!("abs  : {}", utang.abs());
    println!("pow  : {}", dasar.pow(10));
    println!("min  : {}", skor_a.min(skor_b));
    println!("max  : {}", skor_a.max(skor_b));

    let luas: f64 = 49.0;
    let nilai: f64 = 7.45;

    println!("sqrt : {}", luas.sqrt());
    println!("round: {}", nilai.round());
    println!("floor: {}", nilai.floor());
    println!("ceil : {}", nilai.ceil());
    println!("powi : {}", nilai.powi(2));
}
```
Output:
```
abs  : 15000
pow  : 1024
min  : 80
max  : 95
sqrt : 7
round: 7
floor: 7
ceil : 8
powi : 55.502500000000005
```
Perhatikan `powi` menghasilkan `55.502500000000005`, bukan tepat `55.5025`. Ingat lagi: float tidak selalu tepat. Solusinya: atur jumlah desimal saat mencetak.

**Contoh nyata: berapa motor yang dibutuhkan?** 7 orang, 1 motor maksimal 2 orang. `7 / 2` memberi `3`, padahal butuh 4 motor. Pakai `ceil()`:
```rust
fn main() {
    let orang: f64 = 7.0;
    let kapasitas: f64 = 2.0;
    let motor = (orang / kapasitas).ceil();
    println!("Butuh {motor} motor");
}
```
Output:
```
Butuh 4 motor
```

### Rust kadang perlu tahu tipenya dulu
Kalau kamu memanggil method pada angka yang tipenya belum jelas, Rust tidak tahu harus memakai method milik tipe yang mana:
```rust
fn main() {
    let suhu = -5;
    println!("{}", suhu.abs());
}
```
```
error[E0689]: can't call method `abs` on ambiguous numeric type `{integer}`
 --> src/main.rs:3:25
  |
3 |     println!("{}", suhu.abs());
  |                         ^^^
  |
help: you must specify a type for this binding, like `i32`
  |
2 |     let suhu: i32 = -5;
  |             +++++
```
`ambiguous numeric type` = "tipe angkanya belum jelas". `{integer}` artinya Rust hanya tahu ini bilangan bulat, tapi belum tahu `i32`, `i64`, atau yang lain. Perbaikannya sesuai `help:`: tulis tipenya, `let suhu: i32 = -5;`.

Inilah salah satu situasi di mana **type annotation wajib** ditulis.

### Mengatur jumlah desimal: `{:.2}`
Saat mencetak float, kamu bisa menentukan berapa angka di belakang titik dengan `{:.N}`, di mana `N` adalah jumlah desimalnya. Angkanya **dibulatkan** otomatis.
```rust
fn main() {
    let hasil = 10.0 / 3.0;

    println!("Apa adanya : {}", hasil);
    println!("2 desimal  : {:.2}", hasil);
    println!("1 desimal  : {:.1}", hasil);
    println!("0 desimal  : {:.0}", hasil);
    println!("Inline     : {hasil:.3}");
}
```
Output:
```
Apa adanya : 3.3333333333333335
2 desimal  : 3.33
1 desimal  : 3.3
0 desimal  : 3
Inline     : 3.333
```
- `{:.2}` dipakai bersama nilai setelah koma
- `{hasil:.3}` adalah versi inline: nama variable, titik dua, lalu aturannya
- `{:.2}` **hanya mengubah tampilan**. Nilai di dalam variable tetap `3.3333333333333335`

> 💡 **Bonus: merapikan kolom.** `{:>8}` artinya "tampilkan dengan lebar 8 karakter, rata kanan". Berguna untuk membuat struk belanja yang rapi. Bisa digabung dengan desimal: `{:>10.2}`.
> ```rust
> fn main() {
>     let kopi = 18000;
>     let roti = 7500;
>     println!("Kopi {:>8}", kopi);
>     println!("Roti {:>8}", roti);
> }
> ```
> Output:
> ```
> Kopi    18000
> Roti     7500
> ```

### Pembagian dengan nol
Membagi integer dengan nol tidak punya jawaban. Kalau Rust bisa melihatnya saat compile, langsung error:
```
error: this operation will panic at runtime
```
Kalau baru ketahuan saat program jalan, program akan **panic** dengan pesan `attempt to divide by zero`. Float sedikit berbeda: `5.0 / 0.0` tidak panic, tapi menghasilkan `inf` (*infinity*, tak hingga), yang tentu juga bukan hasil yang kamu inginkan.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / hasil | Perbaikan |
|---|---|---|
| `let a: i32 = 5;` `let b: f64 = 2.5;` lalu `a + b` | ``cannot add `f64` to `i32` `` | Samakan tipe: `a as f64 + b` |
| `5 + 2.5` | `cannot add a float to an integer` | Tulis `5.0 + 2.5` |
| `let rata: f64 = total / jumlah;` (keduanya `i32`) | `mismatched types` (expected `f64`, found `i32`) | `total as f64 / jumlah as f64` |
| `(total / jumlah) as f64` | Tidak error, tapi desimal hilang | Ubah ke float **sebelum** membagi |
| `let saldo = 100;` lalu `saldo += 50;` | `cannot assign twice to immutable variable` | `let mut saldo = 100;` |
| `let x = -5;` lalu `x.abs()` | `can't call method abs on ambiguous numeric type {integer}` | Tulis tipenya: `let x: i32 = -5;` |
| `let x: i32 = 16;` lalu `x.sqrt()` | ``no method named `sqrt` found for type `i32` `` | `sqrt` khusus float: `(x as f64).sqrt()` |
| `10 / 0` | `this operation will panic at runtime` | Jangan membagi dengan nol |
| `x++` | `Rust has no postfix increment operator` | Rust tidak punya `++`. Tulis `x += 1` |
| `-2_i32.pow(2)` | Hasilnya `-4`, bukan `4` | Method dikerjakan sebelum tanda minus. Tulis `(-2_i32).pow(2)` |

### ✍️ Latihan mini
1. Komang punya 23 permen, akan dibagi rata ke 4 temannya. Hitung berapa permen yang didapat setiap teman dan berapa sisanya.
2. Konversi `3725` detik menjadi format `1 jam 2 menit 5 detik` memakai `/` dan `%`.
3. Nilai Budi: 78, 85, 92. Hitung rata-ratanya sebagai `f64` dan cetak dengan 2 desimal (harusnya `85.00`).
4. Hitung luas lingkaran dengan jari-jari `7.0`. Gunakan `std::f64::consts::PI` untuk nilai π (pi): `let pi = std::f64::consts::PI;`. Cetak dengan 2 desimal.
5. Buat `let mut tabungan = 100_000;`, lalu pakai compound assignment: tambah 25.000, kurangi 40.000, kali 2. Hasil akhirnya harus `170000`.
6. Buat unit test yang mengecek `17 / 5` sama dengan `3` dan `17 % 5` sama dengan `2`.

---

## 6. Rangkuman

| Topik | Inti |
|---|---|
| Variable | `let nama = nilai;`. Seperti kotak berlabel |
| Immutable | Variable **tidak bisa diubah** secara default. Supaya aman dan mudah dibaca |
| `mut` | `let mut x = 1;` supaya isinya bisa diganti. Tipenya tetap tidak boleh berubah |
| Shadowing | `let x` lagi dengan nama sama = variable baru. Tipenya boleh berubah |
| Penamaan | `snake_case`, huruf kecil, pisah dengan `_`. Awalan `_` untuk variable yang sengaja tidak dipakai |
| Mencetak | `{}` lalu nilai setelah koma, atau `{nama}` langsung di dalam teks |
| Comment | `//` satu baris, `/* */` banyak baris, `///` dokumentasi. Jelaskan **kenapa**, bukan **apa** |
| Data type | Jenis data. Rust *statically typed*: tipe dicek saat compile dan tidak bisa berubah |
| Inference vs annotation | Rust bisa menebak tipe, atau kamu tulis sendiri: `let x: i32 = 5;` |
| Tipe default | Integer → `i32`, float → `f64` |
| Integer | `i` = boleh negatif, `u` = hanya positif. Angkanya = jumlah bit. Cek batas dengan `MIN`/`MAX` |
| Float | `f64` (default) dan `f32`. Wajib pakai titik. Tidak selalu tepat |
| Literal | `1_000_000`, `0xff`, `0b1010`, `0o77`, `5u8`, `2.5e3` |
| Overflow | Melebihi batas → error saat compile, atau panic saat jalan (mode debug) |
| Operator | `+ - * / %`. Pembagian integer **membuang** desimal |
| Campur tipe | Tidak boleh. Ubah dulu dengan `as` (hati-hati: bisa memotong nilai) |
| Compound assignment | `+= -= *= /= %=`, butuh `mut` |
| Method | `abs`, `pow`, `min`, `max`, `sqrt`, `round`, `floor`, `ceil` |
| Format desimal | `{:.2}` atau `{nilai:.2}`, hanya mengubah tampilan |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Kenapa `let x = 5;` lalu `x = 6;` error? Sebutkan dua cara memperbaikinya.
2. Apa beda `mut` dan shadowing? Mana yang bisa mengubah tipe?
3. Apa arti `i` dan `u` pada `i32` dan `u8`? Berapa nilai maksimum `u8`?
4. Berapa hasil `9 / 2` dan `9 % 2` di Rust? Bagaimana supaya hasil `9 / 2` adalah `4.5`?
5. Berapa hasil `2.99 as i32`?
6. Tipe default untuk `let a = 10;` dan `let b = 10.0;` apa?
7. Kenapa `let total = 0; total += 5;` error?
8. Apa yang ditampilkan `println!("{:.2}", 2.0 / 3.0);`?

<details>
<summary>Lihat jawaban</summary>

1. Karena variable di Rust **immutable** secara default. Perbaikan: tambahkan `mut` (`let mut x = 5;`), atau pakai shadowing (`let x = 6;`).
2. `mut` mengganti isi kotak yang **sama**. Shadowing membuat kotak **baru** dengan nama yang sama. Hanya **shadowing** yang bisa mengubah tipe.
3. `i` = *signed*, boleh negatif. `u` = *unsigned*, hanya 0 ke atas. Maksimum `u8` adalah `255`.
4. `9 / 2` = `4` (desimal dibuang), `9 % 2` = `1`. Supaya `4.5`, pakai float: `9.0 / 2.0`.
5. `2` (desimal dipotong, tidak dibulatkan).
6. `a` bertipe `i32`, `b` bertipe `f64`.
7. Karena `total` tidak `mut`. `+=` mengubah isi variable, jadi harus `let mut total = 0;`.
8. `0.67` (dibulatkan ke 2 desimal).

</details>

---

## 7. Challenge

### 🟢 Kalkulator Belanja
Komang belanja di warung Bu Made. Buat project baru `kalkulator_belanja` yang menghitung belanjaannya dan mencetak **struk** yang rapi.

**Data belanja** (tulis langsung di kode sebagai variable):
| Barang | Harga satuan | Jumlah |
|---|---|---|
| Beras (kg) | 14.500 | 2 |
| Telur (kg) | 28.000 | 1 |
| Minyak goreng (liter) | 17.000 | 2 |
| Gula (kg) | 16.500 | 1 |

**Yang harus dihitung:**
1. **Total per barang** = harga × jumlah
2. **Subtotal** = jumlah semua total per barang
3. **Diskon 10%** dari subtotal
4. **Setelah diskon** = subtotal - diskon
5. **PPN 11%** (pajak) dari harga setelah diskon. *Opsional, tapi coba kerjakan*
6. **Total bayar** = setelah diskon + PPN
7. Komang membayar dengan uang **Rp 150.000**. Hitung **kembalian**

**Contoh output** (memakai integer rupiah dan `{:>8}` untuk merapikan kolom):
```
==================================
        WARUNG BU MADE
==================================
Beras     2 x  14500 =    29000
Telur     1 x  28000 =    28000
Minyak    2 x  17000 =    34000
Gula      1 x  16500 =    16500
----------------------------------
Subtotal             :   107500
Diskon 10%           :    10750
Setelah diskon       :    96750
PPN 11%              :    10642
----------------------------------
TOTAL BAYAR          :   107392
Tunai                :   150000
Kembalian            :    42608
==================================
     Terima kasih, Komang! 🙏
```
Perhatikan PPN: 11% dari 96.750 sebenarnya 10.642,5. Karena memakai integer, desimalnya terbuang menjadi `10642`. Itu wajar untuk challenge ini.

**Syarat:**
- Semua harga, jumlah, persen diskon, persen PPN, dan uang tunai disimpan di **variable** dengan nama snake_case yang jelas (jangan menulis angka langsung di dalam perhitungan)
- Pakai `_` untuk angka besar, misalnya `150_000`
- Pilih tipe yang masuk akal dan tulis **type annotation** minimal untuk harga (misalnya `u32` atau `i64`)
- Minimal satu komentar yang menjelaskan **kenapa** (misalnya kenapa memakai integer untuk uang)
- Tambahkan minimal **2 unit test**, misalnya:
  - subtotal: `assert_eq!(14_500 * 2 + 28_000 + 17_000 * 2 + 16_500, 107_500);`
  - diskon: `assert_eq!(107_500 * 10 / 100, 10_750);`
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**
- `cargo test` harus lulus semua

**Petunjuk:**
- Persen dihitung dengan: `nilai * persen / 100`. Kali dulu baru bagi, supaya desimal yang terbuang sesedikit mungkin. Coba bandingkan dengan `nilai / 100 * persen`!
- Rata kanan angka dengan `{:>8}`, misalnya `println!("Subtotal             : {:>8}", subtotal);`
- Kalau kolommu belum rapi, tidak apa-apa. Yang penting angkanya benar dulu.

**Bonus:**
- Versi kedua memakai `f64` dan `{:.2}`, sehingga PPN tampil `10642.50`. Bandingkan hasilnya dengan versi integer.
- Tambahkan baris "Kamu hemat: Rp ..." yang menampilkan besar diskon.
- Ubah `uang_tunai` menjadi `100_000` (kurang dari total bayar), lalu jalankan. Apa yang terjadi pada kembalian? Kalau kamu memakai tipe `u32`, program akan panic dengan pesan `attempt to subtract with overflow`. Pikirkan kenapa (ingat: `u` tidak bisa negatif), lalu coba `saturating_sub`. (Cara menampilkan "uang kurang" dengan benar dipelajari di Day 5 dengan `if`.)

---

⬅️ **Sebelumnya: [Day 01: Pengenalan Rust](../D01-Pengenalan/README.md)**

➡️ **Selanjutnya: [Day 03: Boolean, Char, Tuple & Array](../D03-Boolean-Array/README.md)**
