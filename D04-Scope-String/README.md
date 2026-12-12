# 🦀 Day 04: Constant, Variable Scope, Memory & String

> **Target hari ini:** kamu bisa membuat nilai tetap dengan `const`, paham di mana sebuah variable "hidup" dan kapan ia "mati", punya gambaran bagaimana komputer menyimpan data di memori, dan bisa membuat, menggabungkan, serta mengolah teks dengan `String`.
>
> ⏱️ Perkiraan waktu: 3–4 jam. Hari ini sedikit lebih berat (🟡). Kalau capek, pecah jadi 2 hari: bagian 1–2 hari ini, bagian 3–4 besok.

## Daftar Isi
1. [Constant](#1-constant)
2. [Variable Scope](#2-variable-scope)
3. [Memory Management](#3-memory-management)
4. [String](#4-string)
5. [Rangkuman](#5-rangkuman)
6. [Challenge](#6-challenge)

---

## 1. Constant

### 🤔 Apa itu?
**Constant** (konstanta) adalah nilai yang **tidak akan pernah berubah** selama program berjalan, dan **sudah pasti nilainya sejak kode ditulis**.

Bayangkan papan pengumuman di sekolah:
```
╔══════════════════════════════╗
║  JAM MASUK SEKOLAH: 07.30    ║
║  MAKSIMAL SISWA PER KELAS: 30║
╚══════════════════════════════╝
```
Tulisan itu dipaku di dinding. Semua orang di sekolah bisa membacanya, tapi tidak ada yang boleh mencoretnya. Itulah constant.

Bandingkan dengan **variable** (Day 2): variable seperti **kotak berlabel** yang isinya bisa kamu taruh saat program jalan, dan kalau `mut`, isinya bisa diganti.

### Cara menulis constant
```rust
const MAKS_PESERTA: u32 = 30;

fn main() {
    println!("Kelas ini maksimal {MAKS_PESERTA} orang");
    println!("Dua kelas: {} orang", MAKS_PESERTA * 2);
}
```
Output:
```
Kelas ini maksimal 30 orang
Dua kelas: 60 orang
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `const` | Kata kunci untuk membuat constant (bukan `let`) |
| `MAKS_PESERTA` | Nama constant. **Wajib** huruf besar semua, kata dipisah `_` |
| `: u32` | Tipe data. Untuk constant, tipe **wajib** ditulis, tidak boleh ditebak Rust |
| `= 30` | Nilainya |
| Letaknya di luar `fn main()` | Constant boleh ditaruh di luar function. Artinya bisa dipakai di **mana saja** di file itu |

### Aturan 1: nama pakai SCREAMING_SNAKE_CASE
**SCREAMING_SNAKE_CASE** artinya "huruf besar semua, kata dipisah garis bawah". Disebut *screaming* (berteriak) karena huruf besar terlihat seperti orang berteriak.

| Jenis | Gaya nama | Contoh |
|---|---|---|
| Variable | `snake_case` (huruf kecil) | `harga_kopi`, `nama_siswa` |
| Constant | `SCREAMING_SNAKE_CASE` | `HARGA_KOPI`, `BATAS_NILAI` |

Dengan begitu, sekali lihat kamu langsung tahu: "oh, ini constant, nilainya tetap".

### Aturan 2: tipe data wajib ditulis
Untuk `let`, Rust bisa menebak tipe sendiri (`let umur = 21;` otomatis `i32`). Untuk `const`, **tidak bisa**. Kamu harus menuliskannya:
```rust
const PAJAK: f64 = 0.11;      // ✅
const PAJAK = 0.11;           // ❌ error, tipe tidak ditulis
```

### Aturan 3: nilainya harus sudah pasti saat compile
Ingat dari Day 1: **compile** adalah proses menerjemahkan kode **sebelum** program dijalankan. Jadi ada dua "waktu":

| Istilah | Artinya |
|---|---|
| **Compile time** | Saat compiler membaca dan menerjemahkan kodemu (sebelum program jalan) |
| **Run time** | Saat program sedang berjalan |

Nilai constant harus bisa dihitung **saat compile time**. Angka, teks tetap, `true`/`false`, dan hitungan dari constant lain boleh:
```rust
const DETIK_PER_MENIT: u32 = 60;
const DETIK_PER_JAM: u32 = 60 * DETIK_PER_MENIT;
const DETIK_PER_HARI: u32 = 24 * DETIK_PER_JAM;

fn main() {
    println!("1 jam  = {DETIK_PER_JAM} detik");
    println!("1 hari = {DETIK_PER_HARI} detik");
}
```
Output:
```
1 jam  = 3600 detik
1 hari = 86400 detik
```
Compiler sudah menghitung `60 * 60` dan `24 * 3600` **sebelum** program jalan, jadi programmu tidak perlu menghitungnya lagi.

Yang **tidak boleh**: nilai dari variable `let`. Kenapa? Karena variable baru punya isi **saat program jalan**, sedangkan constant harus siap **sebelum** program jalan.

### Kenapa pakai constant? Contoh nyata
**Contoh 1: pajak.** Bayangkan pajak 11% dipakai di 20 tempat di programmu. Suatu hari pajak naik jadi 12%. Kalau kamu menulis `0.11` di 20 tempat, kamu harus mengganti 20 kali (dan pasti ada yang terlewat). Dengan constant, cukup ganti **satu baris**.
```rust
const PAJAK: f64 = 0.11;

fn main() {
    let harga_kopi: f64 = 25000.0;
    let harga_roti: f64 = 15000.0;

    let pajak_kopi = harga_kopi * PAJAK;
    let pajak_roti = harga_roti * PAJAK;

    println!("Pajak kopi: Rp{pajak_kopi:.2}");
    println!("Pajak roti: Rp{pajak_roti:.2}");
    let total = harga_kopi + harga_roti + pajak_kopi + pajak_roti;
    println!("Total bayar: Rp{total:.2}");
}
```
Output:
```
Pajak kopi: Rp2750.00
Pajak roti: Rp1650.00
Total bayar: Rp44400.00
```

**Contoh 2: batas nilai lulus.** Constant juga membuat kode **lebih mudah dibaca**. Bandingkan `nilai >= 75` dengan `nilai >= BATAS_NILAI`. Yang kedua langsung menjelaskan maksudnya.
```rust
const BATAS_NILAI: u32 = 75;

fn main() {
    let nilai_komang: u32 = 82;
    let nilai_budi: u32 = 70;

    let komang_lulus = nilai_komang >= BATAS_NILAI;
    let budi_lulus = nilai_budi >= BATAS_NILAI;

    println!("Batas lulus: {BATAS_NILAI}");
    println!("Komang lulus? {komang_lulus}");
    println!("Budi lulus? {budi_lulus}");
}
```
Output:
```
Batas lulus: 75
Komang lulus? true
Budi lulus? false
```

> 💡 Angka yang muncul begitu saja di kode tanpa penjelasan (seperti `0.11` atau `75`) sering disebut **magic number** (angka ajaib), karena orang lain tidak tahu artinya. Ubah magic number menjadi constant dengan nama yang jelas.

**Contoh 3: constant bukan hanya angka.** Teks, bool, dan array juga bisa:
```rust
const NAMA_TOKO: &str = "Warung Komang";
const BUKA_24_JAM: bool = false;
const HARI_KERJA: [&str; 3] = ["Senin", "Rabu", "Jumat"];

fn main() {
    println!("Selamat datang di {NAMA_TOKO}");
    println!("Buka 24 jam? {BUKA_24_JAM}");
    println!("Hari buka: {:?}", HARI_KERJA);
}
```
Output:
```
Selamat datang di Warung Komang
Buka 24 jam? false
Hari buka: ["Senin", "Rabu", "Jumat"]
```
Tipe `&str` adalah tipe untuk teks tetap. Tanda `&` di depannya adalah "tanda pinjam", detailnya di Day 7. Kita akan membahas `&str` lebih dalam di bagian 4 hari ini.

### Constant di dalam function
Constant juga boleh ditulis di dalam `main`. Bedanya, constant itu hanya bisa dipakai di dalam `main` saja (kamu akan paham alasannya di bagian 2, Scope).
```rust
fn main() {
    const DISKON: u32 = 10;
    println!("Diskon hari ini {DISKON}%");
}
```
Output:
```
Diskon hari ini 10%
```
Kebiasaan umum: taruh constant **di bagian paling atas file**, di luar `main`, supaya mudah ditemukan.

### `const` vs `let`
| | `let` | `let mut` | `const` |
|---|---|---|---|
| Bisa diubah? | ❌ | ✅ | ❌ Tidak pernah |
| Tipe wajib ditulis? | ❌ (boleh ditebak) | ❌ (boleh ditebak) | ✅ Wajib |
| Nilai ditentukan kapan? | Saat program jalan | Saat program jalan | Saat compile |
| Boleh di luar `main`? | ❌ | ❌ | ✅ |
| Gaya nama | `snake_case` | `snake_case` | `SCREAMING_SNAKE_CASE` |
| Contoh | `let umur = 21;` | `let mut skor = 0;` | `const PAJAK: f64 = 0.11;` |

Cara memilih yang gampang:
- Nilainya **sama untuk semua orang, selamanya** (pajak, batas nilai, nama aplikasi)? Pakai `const`.
- Nilainya **tergantung data** (umur seseorang, nilai ujian, input user)? Pakai `let`.

### Sekilas: `static`
Ada juga kata kunci `static` yang mirip `const`:
```rust
static NAMA_APLIKASI: &str = "Belajar Rust";

fn main() {
    println!("{NAMA_APLIKASI}");
}
```
Output:
```
Belajar Rust
```
Bedanya ada di cara penyimpanan: `const` **ditempelkan** (disalin) ke setiap tempat ia dipakai, sedangkan `static` punya **satu tempat tetap** di memori. Untuk sekarang, **selalu pakai `const`**. `static` dibahas di Day 13.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `const PAJAK = 0.11;` | `error: missing type for` `` `const` `` `item` | Tulis tipenya: `const PAJAK: f64 = 0.11;` |
| `const pajak: f64 = 0.11;` | `warning: constant` `` `pajak` `` `should have an upper case name` | Ganti nama jadi huruf besar: `PAJAK` |
| `PAJAK = 0.12;` (di dalam `main`) | `error[E0070]: invalid left-hand side of assignment` | Constant tidak bisa diubah. Kalau memang harus berubah, pakai `let mut` |
| `const mut PAJAK: f64 = 0.11;` | `error: const globals cannot be mutable` | Hapus `mut`. Constant memang tidak bisa diubah |
| `let persen = 11;`<br>`const PAJAK: u32 = persen;` | `error[E0435]: attempt to use a non-constant value in a constant` | Nilai constant tidak boleh dari variable. Tulis langsung: `const PAJAK: u32 = 11;` |

Contoh pesan error lengkap kalau lupa menulis tipe:
```
error: missing type for `const` item
 --> src/main.rs:1:12
  |
1 | const PAJAK = 0.11;
  |            ^ help: provide a type for the constant: `: f64`
```
Perhatikan bagian `help`: Rust bahkan memberi tahu tipe yang harus kamu tulis.

### ✍️ Latihan mini
1. Buat constant `HARGA_TIKET: u32 = 50000` dan `JUMLAH_ORANG: u32 = 4`, lalu cetak total harga tiket untuk satu keluarga.
2. Buat constant `MENIT_PER_JAM` dan `JAM_PER_HARI`, lalu buat constant ketiga `MENIT_PER_HARI` yang dihitung dari dua constant sebelumnya. Cetak hasilnya.
3. Sengaja tulis `const umur: u32 = 21;` (huruf kecil). Jalankan `cargo run` dan baca warning-nya.

---

## 2. Variable Scope

### 🤔 Apa itu?
**Scope** (ruang lingkup) adalah **area tempat sebuah variable hidup dan bisa dipakai**. Di luar area itu, variable tersebut **tidak ada**.

Bayangkan sebuah **sekolah**:
```
┌──────────────── SEKOLAH (main) ────────────────┐
│  Papan di gerbang: "SMA Rust"                  │
│                                                │
│   ┌──────── Ruang Kelas XII IPA 1 ────────┐    │
│   │  Tulisan di papan tulis kelas:        │    │
│   │  "PR halaman 42"                      │    │
│   └───────────────────────────────────────┘    │
│                                                │
└────────────────────────────────────────────────┘
```
- Siswa **di dalam kelas** bisa tahu nama sekolah (papan gerbang terlihat oleh semua orang di sekolah).
- Orang **di luar kelas** (misalnya di kantin) **tidak bisa** melihat tulisan di papan tulis kelas.
- Begitu jam pelajaran selesai, papan tulis kelas **dihapus**. Tulisan "PR halaman 42" hilang.

Di Rust, "ruangan" itu dibuat dengan **blok**, yaitu pasangan kurung kurawal `{ }`.

### Blok `{ }`
Kamu sudah sering melihat blok: isi `fn main() { ... }` adalah sebuah blok. Kamu juga boleh membuat blok sendiri di mana saja di dalam `main`, cukup dengan `{` dan `}`:
```rust
fn main() {
    let sekolah = "SMA Rust";

    {
        let kelas = "XII IPA 1";
        println!("Di dalam blok: {sekolah}, {kelas}");
    }

    println!("Di luar blok: {sekolah}");
}
```
Output:
```
Di dalam blok: SMA Rust, XII IPA 1
Di luar blok: SMA Rust
```

Perjalanan hidup setiap variable:
```
fn main() {
    let sekolah = ...;        ← sekolah LAHIR
    {
        let kelas = ...;      ← kelas LAHIR
        println!(...);        ← sekolah ✅  kelas ✅
    }                         ← kelas MATI (blok selesai)
    println!(...);            ← sekolah ✅  kelas ❌ (sudah tidak ada)
}                             ← sekolah MATI
```

### Aturan 1: blok dalam bisa melihat variable di luarnya
Blok dalam bisa memakai variable dari blok yang membungkusnya, berapa pun tingkatnya:
```rust
fn main() {
    let a = 1;
    println!("Level 1: a = {a}");

    {
        let b = 2;
        println!("Level 2: a = {a}, b = {b}");

        {
            let c = 3;
            println!("Level 3: a = {a}, b = {b}, c = {c}");
        }

        println!("Kembali ke level 2: a = {a}, b = {b}");
    }

    println!("Kembali ke level 1: a = {a}");
}
```
Output:
```
Level 1: a = 1
Level 2: a = 1, b = 2
Level 3: a = 1, b = 2, c = 3
Kembali ke level 2: a = 1, b = 2
Kembali ke level 1: a = 1
```
Seperti kotak di dalam kotak: dari kotak paling dalam, kamu bisa melihat ke semua kotak di luarnya. Tapi dari luar, kamu tidak bisa melihat isi kotak di dalam.

### Aturan 2: blok luar TIDAK bisa melihat variable di dalam blok
```rust
fn main() {
    {
        let kelas = "XII IPA 1";
        println!("{kelas}");
    }

    println!("{kelas}");
}
```
Hasil `cargo run`:
```
error[E0425]: cannot find value `kelas` in this scope
 --> src/main.rs:7:16
  |
7 |     println!("{kelas}");
  |                ^^^^^
  |
help: the binding `kelas` is available in a different scope in the same function
 --> src/main.rs:3:13
  |
3 |         let kelas = "XII IPA 1";
  |             ^^^^^
```
Cara membaca pesannya:
- `cannot find value` `` `kelas` `` `in this scope` = "aku tidak menemukan `kelas` di area ini".
- `help: ... available in a different scope` = "`kelas` memang ada, tapi di ruangan lain (baris 3)".

Perbaikannya: buat variable di blok **luar** kalau ia perlu dipakai di luar:
```rust
fn main() {
    let kelas = "XII IPA 1";
    {
        println!("{kelas}");
    }
    println!("{kelas}");
}
```

### Aturan 3: variable baru ada setelah baris `let`-nya
Scope sebuah variable dimulai **dari baris `let`**, bukan dari awal blok:
```rust
fn main() {
    println!("{nama}");
    let nama = "Budi";
}
```
Hasil `cargo run`:
```
error[E0425]: cannot find value `nama` in this scope
 --> src/main.rs:2:16
  |
2 |     println!("{nama}");
  |                ^^^^ not found in this scope
```
Ingat, program dibaca dari atas ke bawah. Di baris 2, `nama` belum "lahir".

### Shadowing di dalam blok
Di Day 2 kamu belajar **shadowing**: membuat variable baru dengan nama yang sama memakai `let`. Kalau shadowing dilakukan **di dalam blok**, efeknya **hanya berlaku sampai blok selesai**:
```rust
fn main() {
    let nama = "Komang";
    println!("Sebelum blok: {nama}");

    {
        let nama = "Budi";
        println!("Di dalam blok: {nama}");
    }

    println!("Setelah blok: {nama}");
}
```
Output:
```
Sebelum blok: Komang
Di dalam blok: Budi
Setelah blok: Komang
```
`nama` yang berisi `"Budi"` adalah **variable baru** yang hidup di dalam blok saja. Ia hanya "menutupi" `nama` yang lama sementara. Begitu blok selesai, `"Budi"` mati, dan `nama` yang lama (`"Komang"`) terlihat lagi.

### Bandingkan: mengubah variable `mut` di dalam blok
Kalau kamu **tidak** memakai `let`, melainkan mengubah variable `mut` dari luar, perubahannya **tetap ada** setelah blok selesai:
```rust
fn main() {
    let mut saldo = 100_000;
    println!("Saldo awal: {saldo}");

    {
        saldo += 50_000;
        println!("Di dalam blok: {saldo}");
    }

    println!("Setelah blok: {saldo}");
}
```
Output:
```
Saldo awal: 100000
Di dalam blok: 150000
Setelah blok: 150000
```

| Di dalam blok kamu menulis | Yang terjadi | Setelah blok selesai |
|---|---|---|
| `let nama = "Budi";` (shadowing) | Membuat variable **baru** di dalam blok | Variable lama kembali, nilainya tidak berubah |
| `saldo += 50_000;` (ubah `mut`) | Mengubah variable **lama** dari luar | Perubahannya tetap ada |

### Blok sebagai ekspresi: blok bisa menghasilkan nilai
Ini fitur yang sangat berguna. Sebuah blok bisa **menghasilkan nilai**, dan nilai itu bisa langsung disimpan ke variable:
```rust
fn main() {
    let total = {
        let harga = 15_000;
        let jumlah = 3;
        harga * jumlah
    };

    println!("Total belanja: Rp{total}");
}
```
Output:
```
Total belanja: Rp45000
```

Perhatikan dua hal:
1. Baris terakhir di dalam blok, `harga * jumlah`, **tidak memakai titik koma `;`**. Baris terakhir tanpa `;` itulah **nilai hasil** blok.
2. Setelah `}` ada `;`, karena `let total = { ... };` adalah satu perintah `let` yang utuh.

Dua istilah baru:
| Istilah | Arti | Contoh |
|---|---|---|
| **Ekspresi** (*expression*) | Sesuatu yang **menghasilkan nilai** | `5`, `harga * jumlah`, `umur >= 17` |
| **Pernyataan** (*statement*) | Perintah yang **tidak menghasilkan nilai**, biasanya diakhiri `;` | `let x = 5;`, `println!("halo");` |

Menambahkan `;` di akhir ekspresi mengubahnya menjadi pernyataan, sehingga nilainya "dibuang".

Kenapa ini berguna? Variable bantu seperti `harga` dan `jumlah` **hanya hidup di dalam blok**. Setelah total dihitung, mereka langsung dibuang dan tidak "mengotori" sisa program. Yang tersisa hanya `total`.

Contoh lain, menghitung umur dan status dewasa:
```rust
fn main() {
    let tahun_lahir = 2005;

    let umur = {
        let tahun_sekarang = 2026;
        tahun_sekarang - tahun_lahir
    };

    let sudah_dewasa = {
        let batas = 17;
        umur >= batas
    };

    println!("Umur: {umur}");
    println!("Sudah dewasa? {sudah_dewasa}");
}
```
Output:
```
Umur: 21
Sudah dewasa? true
```

### Kalau tidak sengaja menambahkan `;` di baris terakhir
```rust
fn main() {
    let total = {
        let harga = 15_000;
        let jumlah = 3;
        harga * jumlah;
    };

    println!("Total belanja: Rp{total}");
}
```
Hasil `cargo run`:
```
error[E0277]: `()` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:32
  |
8 |     println!("Total belanja: Rp{total}");
  |                                ^^^^^^^ `()` cannot be formatted with the default formatter
```
Ingat tipe **unit** `()` dari Day 3, artinya "tidak ada nilai". Karena ada `;`, blok tidak menghasilkan apa-apa, jadi `total` berisi `()`. Dan `()` tidak bisa dicetak dengan `{}`. Solusinya: **hapus `;`** di baris terakhir blok.

### Akhir scope = variable dibersihkan
Saat sebuah blok selesai (bertemu `}`), semua variable yang lahir di dalamnya **dibuang**, dan tempat yang mereka pakai di memori **dikembalikan**. Ini terjadi otomatis, kamu tidak perlu menulis apa pun.

Apa maksudnya "tempat di memori"? Itu topik bagian berikutnya.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| Memakai variable dari blok dalam, di luar blok | `error[E0425]: cannot find value` `` `kelas` `` `in this scope` | Pindahkan `let`-nya ke blok luar |
| Memakai variable sebelum baris `let` | `error[E0425]: cannot find value` `` `nama` `` `in this scope` | Pindahkan `let` ke atas, sebelum dipakai |
| `let x = { ...; nilai; };` | `` error[E0277]: `()` doesn't implement `std::fmt::Display` `` | Hapus `;` di baris terakhir blok |
| Mengira shadowing di blok mengubah variable luar | Tidak ada error, tapi hasilnya "kembali" ke nilai lama | Kalau ingin mengubah, pakai `let mut` di luar lalu ubah tanpa `let` |
| Lupa `;` setelah `}` pada `let x = { ... }` | `` error: expected `;`, found `println` `` (kata terakhir tergantung baris berikutnya) | Tambahkan `;` setelah `}` |

### ✍️ Latihan mini
1. Tanpa menjalankan, tebak output program ini, lalu jalankan untuk mengecek:
   ```rust
   fn main() {
       let x = 10;
       {
           let x = x * 2;
           println!("{x}");
       }
       println!("{x}");
   }
   ```
2. Buat blok yang menghitung luas persegi panjang (`panjang = 8`, `lebar = 5`, keduanya dibuat di dalam blok) dan hasilnya disimpan di variable `luas`. Cetak `luas`.
3. Coba cetak `panjang` di luar blok dari soal 2. Error apa yang muncul?

---

## 3. Memory Management

### 🤔 Apa itu?
**Memory management** (manajemen memori) adalah cara sebuah program **meminjam** tempat penyimpanan sementara di komputer, lalu **mengembalikannya** setelah selesai dipakai.

Bagian ini lebih banyak konsep daripada kode. Tidak apa-apa kalau belum 100% paham. Yang penting kamu punya **gambaran**, karena Day 6 (Ownership) dibangun di atas gambaran ini.

### Apa itu RAM?
Komputer punya dua jenis tempat menyimpan data:

| | **Penyimpanan** (SSD / harddisk) | **Memori** (RAM) |
|---|---|---|
| Analogi | Lemari arsip di gudang | Meja kerja |
| Isinya | File, foto, aplikasi yang terinstall | Data yang **sedang dipakai** program yang sedang jalan |
| Kecepatan | Lebih lambat | Sangat cepat |
| Saat komputer mati | Tetap ada | **Hilang** |
| Ukuran umum | 256 GB – 2 TB | 8 – 32 GB |

Setiap kali program jalan, semua variable-nya (`umur`, `nama`, `total`) disimpan di **RAM**. Bayangkan RAM sebagai deretan **laci kecil bernomor** yang sangat panjang:
```
Alamat:  1000   1001   1002   1003   1004   1005   ...
       ┌──────┬──────┬──────┬──────┬──────┬──────┬───
Isi:   │  21  │  K   │  o   │  m   │  a   │  n   │ ...
       └──────┴──────┴──────┴──────┴──────┴──────┴───
```
Setiap laci menyimpan 1 **byte** dan punya nomor yang disebut **alamat** (*address*).

### Kenapa memori perlu "diatur"?
Karena meja kerja (RAM) itu **terbatas**. Kalau program terus memakai tempat baru tanpa pernah mengembalikannya, lama-lama meja penuh, komputer jadi lambat, lalu programnya bisa **crash** (berhenti mendadak).

Jadi setiap program harus:
1. **Meminta** tempat saat butuh menyimpan data (disebut *alokasi*, *allocate*)
2. **Mengembalikan** tempat itu saat datanya sudah tidak dipakai (disebut *dealokasi*, *free*)

### Dua area memori: Stack dan Heap
Program membagi memorinya menjadi dua area dengan cara kerja yang berbeda.

#### Stack: tumpukan piring
```
        ┌─────────┐  ← piring terakhir ditaruh paling atas
        │ piring 3│     dan diambil PERTAMA
        ├─────────┤
        │ piring 2│
        ├─────────┤
        │ piring 1│  ← piring pertama, diambil terakhir
        └─────────┘
```
**Stack** (artinya "tumpukan") bekerja seperti tumpukan piring:
- Piring baru selalu ditaruh **di atas**.
- Piring diambil juga **dari atas**.
- Semua piring **ukurannya sudah pasti**.

Karena aturannya sederhana, stack **sangat cepat**. Tapi ada syaratnya: **ukuran data harus sudah diketahui sejak compile** dan tidak bisa berubah.

#### Heap: gudang dengan nomor rak
```
  GUDANG (heap)
  ┌────────┬────────┬────────┬────────┬────────┐
  │ Rak 01 │ Rak 02 │ Rak 03 │ Rak 04 │ Rak 05 │
  │ (isi)  │ kosong │ (isi)  │ (isi)  │ kosong │
  └────────┴────────┴────────┴────────┴────────┘
```
**Heap** (artinya "tumpukan acak") bekerja seperti **gudang besar**:
- Kamu datang ke petugas: "Saya butuh tempat untuk barang sebesar ini."
- Petugas mencarikan rak yang kosong, lalu memberimu **kertas berisi nomor rak**.
- Barangnya boleh **bertambah**. Kalau raknya kurang besar, petugas memindahkan barangmu ke rak yang lebih besar dan memberimu nomor baru.

Heap **fleksibel** (ukuran data boleh berubah), tapi **lebih lambat** dari stack karena ada proses mencari tempat kosong.

#### Pointer: kertas nomor rak
Kertas berisi nomor rak tadi disebut **pointer** (penunjuk). Pointer adalah **alamat** yang menunjuk ke lokasi data di heap. Ukuran pointer selalu tetap (8 byte di komputer 64-bit), jadi pointer-nya sendiri disimpan di **stack**, sedangkan barangnya ada di **heap**.

```
     STACK                          HEAP
  ┌──────────────┐
  │ umur = 21    │
  ├──────────────┤
  │ catatan:     │              ┌───────────────────────┐
  │  pointer ────┼─────────────▶│ B e l a j a r   R u s t│
  │  panjang = 12│              └───────────────────────┘
  └──────────────┘
```

#### Apa yang masuk ke mana?
| Data | Ukuran | Disimpan di |
|---|---|---|
| `let umur: u8 = 21;` | Tetap, 1 byte | Stack |
| `let tinggi: f64 = 170.5;` | Tetap, 8 byte | Stack |
| `let aktif: bool = true;` | Tetap, 1 byte | Stack |
| `let nilai: [u32; 3] = [80, 90, 85];` | Tetap, 3 × 4 = 12 byte | Stack |
| `let titik: (i32, i32) = (3, 4);` | Tetap, 8 byte | Stack |
| `String` (teks yang bisa bertambah) | **Bisa berubah** | Isinya di **heap**, pointer-nya di stack |

Aturan mudahnya: **ukuran pasti → stack. Ukuran bisa bertambah → heap.**

Contoh dalam kode (kita pakai `String` yang dibahas di bagian 4):
```rust
fn main() {
    let umur: u8 = 21; // ukuran tetap (1 byte) -> stack
    let tinggi: f64 = 170.5; // ukuran tetap (8 byte) -> stack
    let nilai: [u32; 3] = [80, 90, 85]; // ukuran tetap (3 x 4 byte) -> stack

    let mut catatan = String::from("Belajar"); // isinya -> heap
    catatan.push_str(" Rust hari ini"); // isi bertambah, heap menyesuaikan

    println!("{umur} {tinggi} {:?}", nilai);
    println!("{catatan}");
} // <- semua variable di atas dibersihkan di sini, otomatis
```
Output:
```
21 170.5 [80, 90, 85]
Belajar Rust hari ini
```

| | Stack | Heap |
|---|---|---|
| Analogi | Tumpukan piring | Gudang dengan nomor rak |
| Kecepatan | Sangat cepat | Lebih lambat |
| Ukuran data | Harus pasti dan tetap | Boleh berubah |
| Cara mengakses | Langsung | Lewat pointer (alamat) |
| Contoh | Angka, bool, char, array, tuple | Isi `String` |

### Masalah terbesar: siapa yang mengembalikan tempat di heap?
Tempat di stack dikembalikan otomatis (piring paling atas diambil saat blok selesai). Tapi tempat di **heap** harus ada yang "lapor ke petugas gudang" bahwa raknya sudah boleh dipakai orang lain. Setiap bahasa pemrograman punya cara berbeda.

#### Cara 1: Manual (bahasa C, C++)
Programmer sendiri yang meminta dan mengembalikan memori. Di bahasa C, meminta tempat memakai `malloc` dan mengembalikannya memakai `free`:
```
pesan = malloc(100);   // minta 100 byte di heap
... pakai pesan ...
free(pesan);           // kembalikan ke gudang
```
(Itu kode C, bukan Rust. Tidak perlu diketik.)

Kedengarannya mudah, tapi manusia sering lupa atau salah urutan. Tiga bug paling terkenal:

| Bug | Analogi | Akibat |
|---|---|---|
| **Memory leak** (lupa `free`) | Menyewa rak gudang, lalu lupa mengembalikan kunci. Rak itu kosong tapi tidak bisa dipakai siapa pun | Memori terus berkurang, program makin lambat, lalu crash |
| **Double free** (`free` dua kali) | Mengembalikan kunci rak yang sama dua kali. Petugas bingung, bisa memberikan rak yang sama ke dua orang | Data rusak, program crash |
| **Dangling pointer** (pakai setelah `free`) | Masih menyimpan kertas nomor rak lama, lalu datang mengambil barang. Ternyata rak itu sudah diisi barang orang lain | Membaca data yang salah, atau celah keamanan |

Bug memori seperti ini adalah penyebab **sekitar 70% celah keamanan** di software besar (angka yang pernah dilaporkan Microsoft dan Google).

#### Cara 2: Garbage Collector (Java, Go, Python, JavaScript)
**Garbage collector** (GC, "petugas kebersihan") adalah program kecil yang ikut berjalan bersama programmu. Secara berkala, ia berkeliling memeriksa: "Rak mana yang sudah tidak dipakai siapa pun?" lalu membersihkannya.

| Kelebihan | Kekurangan |
|---|---|
| Programmer tidak perlu memikirkan `free` sama sekali | Petugas kebersihan juga butuh tenaga: program memakai **lebih banyak memori dan CPU** |
| Tidak ada lupa `free` atau double free | Kadang program harus **berhenti sebentar** (*pause*) saat GC bekerja. Untuk game atau sistem real-time, jeda ini terasa |
| | Kamu tidak tahu persis **kapan** memori dibersihkan |

#### Cara 3: Ownership (Rust)
Rust memilih jalan ketiga: **tidak ada `free` manual, dan tidak ada garbage collector**.

Caranya: setiap data di heap punya **satu pemilik** (*owner*), yaitu variable yang memegangnya. Saat pemiliknya **keluar dari scope** (bloknya selesai), **compiler sendiri yang menuliskan perintah pembersihan** di titik itu. Semua terjadi saat compile, jadi tidak ada petugas kebersihan yang ikut berjalan.

```rust
fn main() {
    println!("Mulai main");

    {
        let pesan = String::from("Aku hanya hidup di blok ini");
        println!("{pesan}");
    } // <- `pesan` dibuang di sini, memorinya langsung dikembalikan

    println!("Blok sudah selesai, memori `pesan` sudah bersih");
}
```
Output:
```
Mulai main
Aku hanya hidup di blok ini
Blok sudah selesai, memori `pesan` sudah bersih
```
Di titik `}` itu, Rust otomatis "memanggil `free`" untuk `pesan`. Kamu tidak menulis apa-apa, tapi juga tidak ada yang lupa.

Inilah kenapa **scope** (bagian 2) sangat penting di Rust: scope menentukan **kapan memori dibersihkan**.

| | Manual (C) | Garbage Collector (Java, Go, Python) | Ownership (Rust) |
|---|---|---|---|
| Siapa yang membersihkan | Programmer | Program GC, saat program jalan | Compiler menyisipkan pembersihan di akhir scope |
| Bisa lupa / salah? | ✅ Sering | ❌ | ❌ Compiler menolak kode yang salah |
| Ada jeda saat jalan? | ❌ | ✅ Kadang | ❌ |
| Mudah dipelajari? | Sulit | Mudah | Awalnya sulit, lalu terbiasa |

> 💡 Aturan lengkap ownership (pindah pemilik, meminjam, dan kenapa compiler kadang menolak kodemu) dibahas tuntas di **Day 6** dan **Day 7**. Hari ini cukup ingat satu kalimat: **di Rust, data dibersihkan otomatis saat pemiliknya keluar dari scope.**

### ⚠️ Salah paham umum
Bagian ini tidak punya pesan error, jadi yang ada adalah salah paham yang sering terjadi:

| Salah paham | Yang benar |
|---|---|
| "RAM sama dengan penyimpanan (SSD)" | RAM adalah memori sementara untuk program yang sedang jalan. Isinya hilang saat program selesai atau komputer mati |
| "Heap lebih bagus karena lebih fleksibel" | Stack lebih cepat. Rust memakai stack sebisa mungkin, heap hanya untuk data yang ukurannya bisa berubah |
| "Rust punya garbage collector" | Tidak. Rust membersihkan memori di akhir scope, ditentukan saat compile |
| "Aku harus menulis `free` di Rust" | Tidak perlu. Compiler yang menyisipkan pembersihan |
| "Variable di blok dalam tetap ada sampai program selesai" | Tidak. Ia dibersihkan begitu bloknya selesai |

### ✍️ Latihan mini
1. Untuk setiap data ini, tebak disimpan di stack atau heap: `let a: i32 = 5;`, `let b = [1.5, 2.5];`, `let c = 'x';`, `let d = String::from("halo");`.
2. Jelaskan dengan bahasamu sendiri: apa itu **memory leak**, dan bagaimana Rust mencegahnya?
3. Di program contoh `pesan` di atas, pada baris ke berapa memori `pesan` dibersihkan?

---

## 4. String

### 🤔 Apa itu?
**String** adalah tipe data untuk **teks**: nama, kalimat, email, alamat, dan sebagainya. Di Day 3 kamu sudah kenal `char` (satu karakter, kutip satu `'a'`). String adalah **rangkaian karakter** (kutip dua `"halo"`).

Yang membuat Rust sedikit berbeda dari bahasa lain: Rust punya **dua jenis teks**.

| | `&str` | `String` |
|---|---|---|
| Analogi | **Tulisan tercetak di buku**: bisa dibaca, tidak bisa dihapus atau ditambah | **Catatan di papan tulis**: bisa ditambah, dihapus, ditulis ulang |
| Cara membuat | `"halo"` | `String::from("halo")` |
| Bisa ditambah isinya? | ❌ | ✅ (kalau `mut`) |
| Disimpan di | Tertanam di dalam file program | Heap |
| Dibaca | "string slice" atau "str" | "String" |

### Jenis 1: `&str` (string literal)
Setiap teks yang kamu tulis langsung di dalam kode dengan kutip dua disebut **string literal**. Tipenya `&str`.
```rust
fn main() {
    let sapaan: &str = "Halo, Komang!";
    let kota = "Denpasar"; // tipe otomatis: &str

    println!("{sapaan}");
    println!("Kota: {kota}");
}
```
Output:
```
Halo, Komang!
Kota: Denpasar
```
Teks `"Halo, Komang!"` sudah **dicetak permanen** di dalam file program hasil compile, seperti tulisan di buku. Variable `sapaan` hanya **menunjuk** ke tulisan itu. Karena itulah `&str` tidak bisa ditambah isinya.

Tanda `&` pada `&str` adalah **tanda pinjam**: artinya kamu hanya "meminjam untuk membaca" teks yang disimpan di tempat lain. Detailnya di Day 7. Untuk sekarang, anggap saja `&str` sebagai satu nama tipe.

> 💡 Kamu mungkin akan melihat tulisan `&'static str` di dokumentasi. Itu sama dengan `&str` untuk string literal. `'static` artinya "teks ini hidup selama program berjalan" (karena tercetak di dalam program). Detailnya di Day 13.

### Jenis 2: `String` (teks yang bisa tumbuh)
`String` disimpan di **heap** (ingat bagian 3), jadi ukurannya boleh bertambah. Ada tiga cara umum membuatnya:
```rust
fn main() {
    let a = String::from("Komang");
    let b = "Budi".to_string();
    let c = String::new();

    println!("a = {a}");
    println!("b = {b}");
    println!("c = '{c}'");
}
```
Output:
```
a = Komang
b = Budi
c = ''
```

| Cara | Arti |
|---|---|
| `String::from("Komang")` | Buat `String` dari teks `"Komang"`. Dibaca: "String dari Komang" |
| `"Budi".to_string()` | Ubah `&str` `"Budi"` menjadi `String`. Hasilnya sama dengan `String::from` |
| `String::new()` | Buat `String` **kosong**, siap diisi nanti |

Tanda `::` pada `String::from` artinya "fungsi `from` milik `String`". Tanda `.` pada `.to_string()` artinya "jalankan perintah `to_string` pada nilai di depannya". Perintah yang dipanggil dengan titik seperti ini disebut **method**.

### Menambah isi: `push_str` dan `push`
Supaya bisa ditambah, `String` harus dibuat dengan `let mut`:
```rust
fn main() {
    let mut catatan = String::from("Belanja:");
    println!("{catatan}");

    catatan.push_str(" telur");
    println!("{catatan}");

    catatan.push_str(", beras");
    println!("{catatan}");

    catatan.push('!');
    println!("{catatan}");
}
```
Output:
```
Belanja:
Belanja: telur
Belanja: telur, beras
Belanja: telur, beras!
```

| Method | Menambahkan | Kutip |
|---|---|---|
| `push_str("...")` | Teks (`&str`), boleh banyak huruf | Kutip **dua** `"` |
| `push('.')` | **Satu** karakter (`char`) | Kutip **satu** `'` |

Apa yang terjadi di memori saat `push_str`?
```
Awal:     heap: [B e l a n j a :]
push_str: heap: [B e l a n j a :   t e l u r]        ← isi bertambah
push_str: heap: [B e l a n j a :   t e l u r ,   b e r a s]
```
Kalau tempatnya kurang, Rust otomatis pindah ke "rak" yang lebih besar di heap. Kamu tidak perlu mengurusnya.

### Menggabungkan teks dengan `format!` (✅ paling disarankan)
`format!` bekerja **persis seperti `println!`**, tapi hasilnya **tidak dicetak**, melainkan **dijadikan `String`** yang bisa kamu simpan:
```rust
fn main() {
    let nama_depan = "Komang";
    let nama_belakang = "Apriana";
    let umur = 21;

    let perkenalan = format!("Nama saya {nama_depan} {nama_belakang}, umur {umur} tahun");
    println!("{perkenalan}");

    let kode = format!("{}-{}", "KMG", 2026);
    println!("Kode: {kode}");
}
```
Output:
```
Nama saya Komang Apriana, umur 21 tahun
Kode: KMG-2026
```
Semua yang kamu tahu dari `println!` berlaku: `{}`, `{nama}`, `{:?}`, `{:.2}`. Dan `format!` bisa menggabungkan teks dengan angka, bool, apa saja.

### Menggabungkan teks dengan `+`
Cara lain adalah operator `+`, tapi aturannya lebih ketat:
```rust
fn main() {
    let salam = String::from("Halo, ");
    let nama = String::from("Budi");

    let kalimat = salam + &nama;
    println!("{kalimat}");

    let panjang = kalimat + "!" + " Apa kabar?";
    println!("{panjang}");
}
```
Output:
```
Halo, Budi
Halo, Budi! Apa kabar?
```

Aturan `+`:
1. Yang **di kiri** harus `String`.
2. Yang **di kanan** harus `&str`. Kalau yang di kanan adalah `String`, tambahkan `&` di depannya (`&nama`) untuk "meminjamnya" sebagai `&str`.
3. `String` yang di kiri **habis dipakai**. Setelah `salam + &nama`, variable `salam` tidak bisa dipakai lagi (alasannya dibahas di Day 6, Ownership).

Karena aturan ini membingungkan untuk pemula, **pakai `format!` saja**. Hasilnya sama, lebih mudah dibaca, dan tidak ada variable yang "habis":
```rust
let kalimat = format!("{salam}{nama}"); // salam dan nama tetap bisa dipakai
```

### Method yang sering dipakai
Semua method di bawah ini bisa dipakai pada `&str` **maupun** `String`.

#### Huruf besar, huruf kecil, panjang, kosong
```rust
fn main() {
    let nama = String::from("Komang Apriana");

    println!("Asli      : {nama}");
    println!("Besar     : {}", nama.to_uppercase());
    println!("Kecil     : {}", nama.to_lowercase());
    println!("Panjang   : {}", nama.len());
    println!("Kosong?   : {}", nama.is_empty());
}
```
Output:
```
Asli      : Komang Apriana
Besar     : KOMANG APRIANA
Kecil     : komang apriana
Panjang   : 14
Kosong?   : false
```
Penting: `to_uppercase()` **tidak mengubah** `nama`. Ia membuat `String` **baru** berisi versi huruf besar. `nama` tetap `"Komang Apriana"`.

#### `trim`: membuang spasi di awal dan akhir
Sangat berguna untuk membersihkan input dari user (Day 5), yang sering tidak sengaja berisi spasi:
```rust
fn main() {
    let input = "   budi@email.com   ";
    let bersih = input.trim();

    println!("Sebelum: [{input}]");
    println!("Sesudah: [{bersih}]");
}
```
Output:
```
Sebelum: [   budi@email.com   ]
Sesudah: [budi@email.com]
```
Tanda `[ ]` di sini hanya bagian dari teks, supaya spasinya terlihat. Cara lain untuk melihat spasi adalah `{:?}`, yang mencetak teks lengkap dengan tanda kutipnya:
```rust
fn main() {
    let input = "  budi  ";
    let kosong = String::new();

    println!("{input}");
    println!("{:?}", input);
    println!("{:?}", input.trim());
    println!("{:?}", kosong);
}
```
Output:
```
  budi  
"  budi  "
"budi"
""
```

#### `contains`, `starts_with`, `ends_with`: mengecek isi
Ketiganya menghasilkan `bool` (`true`/`false`):
```rust
fn main() {
    let email = "komang@gmail.com";

    println!("Ada '@'?          {}", email.contains('@'));
    println!("Ada 'gmail'?      {}", email.contains("gmail"));
    println!("Diawali 'komang'? {}", email.starts_with("komang"));
    println!("Diakhiri '.com'?  {}", email.ends_with(".com"));
    println!("Diawali 'budi'?   {}", email.starts_with("budi"));
}
```
Output:
```
Ada '@'?          true
Ada 'gmail'?      true
Diawali 'komang'? true
Diakhiri '.com'?  true
Diawali 'budi'?   false
```
`contains` bisa menerima satu `char` (`'@'`) atau teks (`"gmail"`).

#### `replace`: mengganti teks
```rust
fn main() {
    let kalimat = "Saya suka kopi. Kopi itu enak, kopi pahit juga enak.";
    let baru = kalimat.replace("kopi", "teh");

    println!("{kalimat}");
    println!("{baru}");
}
```
Output:
```
Saya suka kopi. Kopi itu enak, kopi pahit juga enak.
Saya suka teh. Kopi itu enak, teh pahit juga enak.
```
Perhatikan: `"Kopi"` (huruf K besar) **tidak** diganti. Pencarian teks di Rust **membedakan huruf besar dan kecil** (*case sensitive*).

#### `is_empty`: apakah teks kosong?
```rust
fn main() {
    let kosong = String::new();
    let spasi = String::from("   ");
    let isi = String::from("Rust");

    println!("kosong kosong?        {}", kosong.is_empty());
    println!("spasi kosong?         {}", spasi.is_empty());
    println!("spasi setelah trim?   {}", spasi.trim().is_empty());
    println!("isi kosong?           {}", isi.is_empty());
}
```
Output:
```
kosong kosong?        true
spasi kosong?         false
spasi setelah trim?   true
isi kosong?           false
```
Teks berisi spasi saja **tidak** dianggap kosong. Gabungkan dengan `trim()` dulu untuk mengecek "kosong atau hanya spasi".

#### Menyambung beberapa method sekaligus
Method bisa disambung dengan titik. Rust mengerjakannya dari kiri ke kanan:
```rust
fn main() {
    let nama = String::from("  komang apriana  ");

    let rapi = nama.trim().to_uppercase();
    println!("[{rapi}]");

    let jumlah_huruf = nama.trim().chars().count();
    println!("Jumlah karakter: {jumlah_huruf}");
}
```
Output:
```
[KOMANG APRIANA]
Jumlah karakter: 14
```
`nama.trim().to_uppercase()` dibaca: "ambil `nama`, buang spasinya, lalu jadikan huruf besar".

#### Membandingkan teks dengan `==`
Operator perbandingan dari Day 3 juga berlaku untuk teks, dan `String` bisa dibandingkan langsung dengan `&str`:
```rust
fn main() {
    let a = String::from("Rust");
    let b = "Rust";

    println!("{}", a == b);
    println!("{}", "rust" == "Rust");
    println!("{}", "rust" == "Rust".to_lowercase());
}
```
Output:
```
true
false
true
```

#### Ringkasan method
| Method | Fungsi | Contoh | Hasil |
|---|---|---|---|
| `len()` | Panjang dalam **byte** (lihat jebakan di bawah) | `"Rust".len()` | `4` |
| `chars().count()` | Jumlah **karakter** | `"Kafé".chars().count()` | `4` |
| `to_uppercase()` | Huruf besar semua | `"budi".to_uppercase()` | `"BUDI"` |
| `to_lowercase()` | Huruf kecil semua | `"BUDI".to_lowercase()` | `"budi"` |
| `trim()` | Buang spasi di awal dan akhir | `"  hai  ".trim()` | `"hai"` |
| `contains(x)` | Apakah mengandung `x`? | `"halo".contains("al")` | `true` |
| `starts_with(x)` | Apakah diawali `x`? | `"halo".starts_with("ha")` | `true` |
| `ends_with(x)` | Apakah diakhiri `x`? | `"halo".ends_with("lo")` | `true` |
| `replace(a, b)` | Ganti semua `a` dengan `b` | `"aba".replace("a", "o")` | `"obo"` |
| `is_empty()` | Apakah kosong? | `"".is_empty()` | `true` |
| `push_str(x)` | Tambah teks (hanya `String` + `mut`) | `s.push_str("!!")` | `s` bertambah |
| `push(c)` | Tambah satu char (hanya `String` + `mut`) | `s.push('!')` | `s` bertambah |

### ⚠️ Jebakan besar: `len()` menghitung byte, bukan huruf
Coba tebak, berapa panjang `"Kafé🦀"`? Kamu melihat 5 karakter: K, a, f, é, 🦀. Tapi:
```rust
fn main() {
    let kata = "Kafé🦀";

    println!("len()           = {}", kata.len());
    println!("chars().count() = {}", kata.chars().count());
}
```
Output:
```
len()           = 9
chars().count() = 5
```
Kenapa 9? Karena teks di Rust disimpan dalam format **UTF-8**. UTF-8 adalah aturan untuk mengubah setiap karakter menjadi byte. Huruf biasa cukup 1 byte, tapi huruf beraksen, huruf Jepang, dan emoji butuh lebih banyak:
```rust
fn main() {
    println!("{}", "A".len());
    println!("{}", "é".len());
    println!("{}", "あ".len());
    println!("{}", "🦀".len());
}
```
Output:
```
1
2
3
4
```

Jadi `"Kafé🦀"` di memori terlihat seperti ini:
```
Karakter :   K     a     f     é           🦀
           ┌─────┬─────┬─────┬───────────┬───────────────────────┐
Byte     : │  1  │  1  │  1  │ 2 byte    │ 4 byte                │
           └─────┴─────┴─────┴───────────┴───────────────────────┘
Total    : 1 + 1 + 1 + 2 + 4 = 9 byte, tapi hanya 5 karakter
```

| Kamu ingin tahu | Pakai |
|---|---|
| Berapa **huruf/karakter** yang dilihat manusia | `.chars().count()` |
| Berapa **byte** yang dipakai di memori | `.len()` |

> 💡 Untuk teks berbahasa Indonesia tanpa emoji atau aksen, `len()` dan `chars().count()` hasilnya sama. Tapi begitu ada emoji (dan user suka emoji!), hasilnya berbeda. Kalau ingin menghitung "jumlah huruf", biasakan pakai `.chars().count()`.

`.chars()` artinya "pecah teks ini menjadi karakter satu per satu", lalu `.count()` menghitung berapa banyak.

### Teks tidak bisa diambil dengan index `s[0]`
Di Day 3, kamu mengambil isi array dengan `nilai[0]`. Untuk teks, ini **tidak boleh**:
```rust
fn main() {
    let nama = String::from("Komang");
    println!("{}", nama[0]);
}
```
Hasil `cargo run` (dipotong bagian pentingnya):
```
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:25
  |
3 |     println!("{}", nama[0]);
  |                         ^ string indices are ranges of `usize`
  |
  = note: you can use `.chars().nth()` or `.bytes().nth()`
```
Alasannya jebakan UTF-8 tadi: kalau `s[0]` artinya "byte ke-0", untuk teks `"🦀"` kamu hanya mendapat seperempat kepiting, yang tidak ada artinya. Supaya tidak ada yang salah paham, Rust melarangnya sama sekali. Cara aman mengambil sebagian teks dibahas di Day 7 (String Slice).

### `{nama}` hanya bekerja di dalam `println!` dan `format!`
Ini jebakan yang sering terjadi:
```rust
fn main() {
    let nama = "Komang";

    println!("Halo {nama}"); // diisi oleh println!
    let teks = "Halo {nama}"; // hanya teks biasa
    println!("{teks}");
    let teks2 = format!("Halo {nama}"); // diisi oleh format!
    println!("{teks2}");
}
```
Output:
```
Halo Komang
Halo {nama}
Halo Komang
```
`{nama}` bukan sihir yang bekerja di semua teks. Yang mengganti `{nama}` dengan isinya adalah **macro** `println!` dan `format!`. Di dalam string literal biasa, `{nama}` hanyalah 6 karakter biasa.

### Menguji String dengan unit test
`assert_eq!` dari Day 1 juga bisa membandingkan teks:
```rust
fn main() {
    let nama = String::from("budi");
    let besar = nama.to_uppercase();

    println!("nama  = {nama}");
    println!("besar = {besar}");
}

#[test]
fn test_huruf_besar() {
    assert_eq!("budi".to_uppercase(), "BUDI");
}

#[test]
fn test_jumlah_karakter() {
    let kata = "Kafé🦀";
    assert_eq!(kata.len(), 9);
    assert_eq!(kata.chars().count(), 5);
}

#[test]
fn test_gabung() {
    let sapaan = format!("Halo, {}!", "Komang");
    assert_eq!(sapaan, "Halo, Komang!");
}
```
`cargo test`:
```
running 3 tests
test test_gabung ... ok
test test_huruf_besar ... ok
test test_jumlah_karakter ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```
(Urutan baris `test ... ok` bisa berbeda di komputermu, karena test dijalankan bersamaan.)

### Kapan pakai `&str`, kapan pakai `String`?
Untuk pemula, aturan sederhananya:

| Situasi | Pakai | Contoh |
|---|---|---|
| Teks tetap yang ditulis langsung di kode | `&str` | `let kota = "Denpasar";` |
| Constant berisi teks | `&str` | `const NAMA_APLIKASI: &str = "RustBook";` |
| Teks yang akan **ditambah** isinya | `String` + `mut` | `let mut catatan = String::new();` |
| Hasil gabungan beberapa nilai | `String` (dari `format!`) | `let profil = format!("{nama} ({umur})");` |
| Hasil `to_uppercase`, `replace`, dll. | `String` (otomatis) | `let besar = nama.to_uppercase();` |
| Input dari user (Day 5) | `String` | |

> 💡 Kalau ragu, **tidak apa-apa memakai `String`**. Di Day 7 kamu akan belajar kapan `&str` lebih tepat.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `let s = String::from("a");`<br>`s.push_str("b");` | `error[E0596]: cannot borrow` `` `s` `` `as mutable, as it is not declared as mutable` | Tambahkan `mut`: `let mut s = ...` |
| `let mut s = "Belanja:";`<br>`s.push_str(" telur");` | `error[E0599]: no method named` `` `push_str` `` `found for reference` `` `&str` `` | `&str` tidak bisa ditambah. Pakai `String::from("Belanja:")` |
| `let nama: String = "Komang";` | `error[E0308]: mismatched types` ... `` expected `String`, found `&str` `` | `"Komang".to_string()` atau `String::from("Komang")` |
| `kata.push("!");` | `error[E0308]: mismatched types` ... `` expected `char`, found `&str` `` | `push` untuk satu char: `push('!')`. Untuk teks: `push_str("!")` |
| `kata.push_str('!');` | `error[E0308]: mismatched types` ... `` expected `&str`, found `char` `` | Pakai kutip dua: `push_str("!")` |
| `let k = salam + nama;` (keduanya `String`) | `error[E0308]: mismatched types` ... `` expected `&str`, found `String` `` | Tambahkan `&`: `salam + &nama`, atau pakai `format!` |
| `let k = "Halo, " + "Budi";` | `` error[E0369]: cannot add `&str` to `&str` `` | Pakai `format!("{}{}", "Halo, ", "Budi")` |
| Memakai `salam` setelah `salam + &nama` | `` error[E0382]: borrow of moved value: `salam` `` | Pakai `format!` supaya `salam` tetap bisa dipakai (detail di Day 6) |
| `nama[0]` | `` error[E0277]: the type `str` cannot be indexed by `{integer}` `` | Teks tidak bisa di-index. Tunggu Day 7 |
| `let t = "Halo {nama}";` | Tidak error, tapi tercetak `Halo {nama}` | Pakai `format!("Halo {nama}")` |
| Menghitung huruf dengan `len()` pada teks ber-emoji | Tidak error, tapi angkanya kebesaran | Pakai `.chars().count()` |

Contoh pesan error lengkap saat lupa `mut`:
```
error[E0596]: cannot borrow `catatan` as mutable, as it is not declared as mutable
 --> src/main.rs:3:5
  |
3 |     catatan.push_str(" telur");
  |     ^^^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
2 |     let mut catatan = String::from("Belanja:");
  |         +++
```
Bagian `help` menunjukkan persis apa yang perlu ditambahkan: `+++` di bawah kata `mut`.

### ✍️ Latihan mini
1. Buat `String` kosong bernama `kalimat` dengan `String::new()`. Tambahkan `"Saya"`, `" belajar"`, `" Rust"` dengan `push_str`, lalu `'!'` dengan `push`. Cetak hasilnya.
2. Dari `let email = "  BUDI@Gmail.COM  ";`, buat versi yang rapi: tanpa spasi dan huruf kecil semua. Cetak dengan `{:?}` untuk memastikan tidak ada spasi tersisa.
3. Cetak `len()` dan `chars().count()` dari `"Selamat pagi 🌞"`. Kenapa hasilnya berbeda?
4. Buat dua variable `nama_depan` dan `nama_belakang`, lalu gabungkan menjadi `nama_lengkap` dengan `format!`. Tulis satu unit test yang mengecek hasilnya.

---

## 5. Rangkuman

| Topik | Inti |
|---|---|
| `const` | Nilai tetap. Tipe wajib ditulis, nama `SCREAMING_SNAKE_CASE`, nilai harus pasti saat compile, boleh di luar `main` |
| `const` vs `let` | `const` untuk nilai yang sama selamanya (pajak, batas nilai). `let` untuk data yang tergantung keadaan |
| `static` | Mirip `const`, tapi punya satu tempat tetap di memori. Dibahas di Day 13 |
| Scope | Variable hanya hidup dari baris `let`-nya sampai `}` blok tempat ia dibuat |
| Blok dalam/luar | Dalam bisa melihat luar. Luar **tidak** bisa melihat dalam (`E0425`) |
| Shadowing di blok | Hanya berlaku sampai blok selesai |
| Blok sebagai ekspresi | `let x = { ...; nilai };` baris terakhir **tanpa `;`** adalah hasilnya |
| RAM | Memori sementara untuk program yang sedang jalan |
| Stack | Tumpukan piring: cepat, untuk data berukuran tetap |
| Heap | Gudang dengan nomor rak: fleksibel, untuk data yang bisa tumbuh. Diakses lewat pointer |
| Cara bersih-bersih memori | C: manual (`free`). Java/Go/Python: garbage collector. Rust: otomatis di akhir scope (ownership, Day 6) |
| `&str` | Teks tetap (string literal), tidak bisa ditambah |
| `String` | Teks di heap yang bisa ditambah (`push_str`, `push`) kalau `mut` |
| Menggabungkan | `format!` (disarankan) atau `+` (kiri `String`, kanan `&str`) |
| `len()` vs `chars().count()` | `len()` = byte, `chars().count()` = karakter. Berbeda untuk emoji dan huruf beraksen |
| `s[0]` | Tidak boleh. Teks tidak bisa di-index |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Apa tiga hal yang membedakan `const` dari `let`?
2. Kenapa `const PAJAK: f64 = persen;` (dengan `persen` sebuah variable `let`) ditolak compiler?
3. Apa output program ini?
   ```rust
   fn main() {
       let a = 5;
       {
           let a = a + 1;
           println!("{a}");
       }
       println!("{a}");
   }
   ```
4. Kenapa `let x = { 2 + 3; };` membuat `x` berisi `()`?
5. Data seperti apa yang disimpan di stack, dan data seperti apa yang disimpan di heap?
6. Sebutkan satu kelemahan cara manual (C) dan satu kelemahan garbage collector.
7. Kapan memori sebuah `String` dibersihkan di Rust?
8. Apa beda `"halo"` dan `String::from("halo")`?
9. Berapa `"🦀".len()`? Dan `"🦀".chars().count()`?
10. Kenapa `let t = "Halo {nama}";` tidak menghasilkan `Halo Komang`?

<details>
<summary>Lihat jawaban</summary>

1. `const` tidak pernah bisa diubah, tipenya wajib ditulis, nilainya harus pasti saat compile (dan boleh ditaruh di luar `main`, namanya `SCREAMING_SNAKE_CASE`).
2. Karena nilai variable `let` baru ada saat program jalan, sedangkan constant harus sudah diketahui saat compile.
3. `6` lalu `5`. `a` yang berisi `6` adalah variable baru (shadowing) yang mati di akhir blok.
4. Karena baris terakhir diakhiri `;`, jadi ia menjadi pernyataan dan nilainya dibuang. Blok tidak menghasilkan apa-apa, yaitu `()`.
5. Stack: data yang ukurannya pasti dan tetap (angka, bool, char, array, tuple). Heap: data yang ukurannya bisa berubah (isi `String`).
6. Manual: bisa lupa `free` (memory leak), `free` dua kali (double free), atau memakai memori yang sudah di-`free` (dangling pointer). Garbage collector: butuh memori dan CPU tambahan, dan kadang membuat program berhenti sebentar.
7. Saat variable pemiliknya keluar dari scope, yaitu di `}` blok tempat ia dibuat.
8. `"halo"` adalah `&str`: teks tetap yang tercetak di dalam program, tidak bisa ditambah. `String::from("halo")` adalah `String`: disimpan di heap, bisa ditambah kalau `mut`.
9. `4` (byte) dan `1` (karakter).
10. Karena yang mengganti `{nama}` dengan isinya hanya macro seperti `println!` dan `format!`. Di string literal biasa, `{nama}` hanyalah teks biasa.

</details>

---

## 6. Challenge

### 🟡 Profil Pengguna
Buat project baru `profil_pengguna` yang mencetak profil seorang pengguna aplikasi. Hasil akhirnya harus terlihat seperti ini (isi boleh diganti dengan datamu):
```
==================================
  PROFIL PENGGUNA - RustBook
==================================
Nama        : KOMANG APRIANA
Kota        : Denpasar
Umur        : 21 tahun
Bio         : Suka kopi ☕ dan Rust 🦀
Panjang bio : 22 karakter (27 byte)
==================================
```

**Syarat:**
- Buat minimal 2 **constant** di luar `main`: nama aplikasi (`NAMA_APLIKASI: &str`) dan tahun sekarang (`TAHUN_SEKARANG: u32`). Boleh tambah constant untuk garis `=====`.
- Nama disimpan sebagai `String` dalam **huruf kecil** (`"komang apriana"`), lalu dicetak dalam **huruf besar** memakai `to_uppercase()`.
- Bio dibuat sebagai `String` dengan `let mut`, lalu ditambah isinya minimal sekali dengan `push_str`.
- Umur dihitung di dalam **blok scope** yang mengembalikan nilai: `let umur = { ... };`. Variable bantu (misalnya `tahun_ini`) hanya boleh hidup di dalam blok itu.
- Judul `PROFIL PENGGUNA - RustBook` dibuat dengan `format!` dan memakai constant nama aplikasi.
- Cetak panjang bio dengan **benar**: jumlah karakter (`chars().count()`) **dan** jumlah byte (`len()`). Bio harus mengandung minimal satu emoji supaya kedua angka berbeda.
- Tambahkan minimal **3 unit test**, misalnya:
  - perhitungan umur memakai `TAHUN_SEKARANG`
  - `to_uppercase()` pada nama
  - jumlah karakter dan jumlah byte bio
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**.
- `cargo test` harus lulus semua.

**Petunjuk:**
- Constant bisa langsung dipakai di dalam function test, karena constant di luar `main` berlaku untuk seluruh file.
- ☕ butuh 3 byte dan 🦀 butuh 4 byte. Kalau angka byte-mu berbeda dari contoh, cek apakah bio-mu sama persis (termasuk spasi).
- Kalau `cargo clippy` memberi warning ``returning the result of a `let` binding from a block``, artinya kamu menulis `let x = ...; x` di akhir blok. Langsung tulis ekspresinya di baris terakhir tanpa `let`.

**Bonus:**
- Tambahkan baris `Email : ...` dan baris `Gmail? : true/false` memakai `contains("@gmail.com")`.
- Tambahkan baris `Dewasa? : true/false` yang dihitung di blok scope kedua, memakai constant `BATAS_UMUR_DEWASA: u32 = 17`.
- Coba ganti `format!` untuk judul dengan operator `+`. Apa yang perlu diubah supaya bisa di-compile?

---

⬅️ **Sebelumnya: [Day 03: Boolean & Array](../D03-Boolean-Array/README.md)**

➡️ **Selanjutnya: [Day 05: Control Flow](../D05-Control-Flow/README.md)**
