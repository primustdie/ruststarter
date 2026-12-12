# 🦀 Day 03: Boolean, Char, Tuple & Array

> **Target hari ini:** kamu paham tipe data `bool` dan `char`, bisa membandingkan nilai dan menggabungkan beberapa syarat, lalu bisa menyimpan banyak nilai sekaligus memakai **tuple** dan **array**.
>
> ⏱️ Perkiraan waktu: 3–4 jam. Materinya banyak tapi tidak sulit. Boleh dipecah jadi 2 sesi: bagian 1–3 dulu, lalu bagian 4–6.

## Daftar Isi
1. [Boolean](#1-boolean)
2. [Comparison Operators](#2-comparison-operators)
3. [Boolean Operators](#3-boolean-operators)
4. [Char](#4-char)
5. [Tuple](#5-tuple)
6. [Array](#6-array)
7. [Rangkuman](#7-rangkuman)
8. [Challenge](#8-challenge)

> 💡 Semua contoh di bawah adalah program lengkap. Buat satu project latihan (misalnya `cargo new latihan_day3`), lalu ganti isi `src/main.rs` dengan contoh yang sedang kamu pelajari, kemudian jalankan `cargo run`.

---

## 1. Boolean

### 🤔 Apa itu?
**Boolean** (di Rust ditulis `bool`) adalah tipe data yang **hanya punya dua kemungkinan nilai**:
- `true` artinya **benar** / ya
- `false` artinya **salah** / tidak

Bayangkan sebuah **saklar lampu**. Saklar hanya punya dua posisi: **nyala** atau **mati**. Tidak ada posisi "setengah nyala". Boolean juga begitu: hanya `true` atau `false`.

Boolean dipakai untuk menjawab **pertanyaan ya/tidak**:

| Pertanyaan | Jawaban (bool) |
|---|---|
| Apakah Komang sudah makan? | `true` |
| Apakah hari ini hujan? | `false` |
| Apakah umur Budi 17 tahun ke atas? | `true` |
| Apakah stok barang habis? | `false` |

Nama "boolean" diambil dari nama **George Boole**, ahli matematika yang mempelajari logika benar/salah.

### Membuat variable boolean
```rust
fn main() {
    let sudah_makan = true;
    let hujan: bool = false; // boleh juga ditulis dengan type annotation

    println!("Sudah makan? {sudah_makan}");
    println!("Hujan? {hujan}");
}
```
Output:
```
Sudah makan? true
Hujan? false
```

Perhatikan:
- `true` dan `false` ditulis **huruf kecil semua**
- **Tanpa** tanda kutip. `"true"` (pakai kutip) adalah **teks**, bukan boolean

### Boolean bisa diubah kalau `mut`
Sama seperti variable lain di Day 2, boolean bisa diubah nilainya kalau memakai `mut`:
```rust
fn main() {
    let mut lampu_nyala = false;
    println!("Lampu nyala? {lampu_nyala}");

    lampu_nyala = true; // saklar ditekan
    println!("Lampu nyala? {lampu_nyala}");
}
```
Output:
```
Lampu nyala? false
Lampu nyala? true
```

### Dari mana boolean berasal?
Di program sungguhan, kita jarang menulis `true` atau `false` secara langsung. Boolean biasanya **dihasilkan** dari sesuatu:

| Sumber | Contoh | Dibahas di |
|---|---|---|
| Ditulis langsung | `let aktif = true;` | Bagian ini |
| Hasil **membandingkan** dua nilai | `let dewasa = umur >= 17;` | Bagian 2 |
| Hasil **menggabungkan** boolean lain | `let boleh = dewasa && punya_ktp;` | Bagian 3 |
| Hasil **bertanya** ke sebuah nilai | `let huruf = 'a'.is_alphabetic();` | Bagian 4 |

Contoh kecil sebagai gambaran:
```rust
fn main() {
    let umur = 20;
    let dewasa = umur >= 17; // ">=" artinya "lebih besar atau sama dengan"

    println!("Umur {umur}, dewasa? {dewasa}");
}
```
Output:
```
Umur 20, dewasa? true
```

> 💡 Kenapa boolean penting? Karena program sering harus **memutuskan** sesuatu. "Kalau saldo cukup, transaksi jalan." "Kalau password salah, tolak." Keputusan seperti itu dibuat memakai `if` (Day 5), dan `if` selalu butuh boolean. Jadi hari ini kita menyiapkan "bahan bakarnya".

### Memberi nama variable boolean
Nama variable boolean sebaiknya **terdengar seperti pertanyaan ya/tidak**. Dengan begitu, kode lebih mudah dibaca.

| ✅ Nama yang jelas | ❌ Nama yang membingungkan |
|---|---|
| `is_active`, `is_admin` | `active_status`, `admin` |
| `sudah_bayar`, `sudah_login` | `bayar`, `login` |
| `punya_ktp`, `has_ticket` | `ktp`, `ticket` |
| `boleh_masuk`, `can_vote` | `masuk`, `vote` |
| `ada_diskon` | `diskon` (ini terdengar seperti angka diskon) |

Awalan yang umum dipakai: `is_` (apakah), `has_` (punya), `can_` (bisa/boleh), `sudah_`, `punya_`, `boleh_`, `ada_`.

### Ukuran boolean di memori
Boolean memakai **1 byte** memori. Kamu bisa mengeceknya dengan kode di bawah. Tidak perlu dihafal cara menulisnya, cukup lihat hasilnya:
```rust
fn main() {
    println!("Ukuran bool: {} byte", std::mem::size_of::<bool>());
    println!("Ukuran i32 : {} byte", std::mem::size_of::<i32>());
}
```
Output:
```
Ukuran bool: 1 byte
Ukuran i32 : 4 byte
```

> 💡 Secara teori, `true`/`false` cukup disimpan dalam 1 **bit** (0 atau 1). Tapi komputer mengatur memori per **byte** (1 byte = 8 bit), jadi Rust memakai 1 byte supaya cepat diakses.

### Mengubah boolean menjadi angka dengan `as`
Di Day 2 kamu sudah belajar `as` untuk mengubah tipe angka. `as` juga bisa mengubah boolean menjadi angka:
- `true` menjadi `1`
- `false` menjadi `0`

```rust
fn main() {
    let hadir_senin = true;
    let hadir_selasa = false;
    let hadir_rabu = true;

    let jumlah_hadir = hadir_senin as i32 + hadir_selasa as i32 + hadir_rabu as i32;
    println!("true as i32  = {}", true as i32);
    println!("false as i32 = {}", false as i32);
    println!("Jumlah hari hadir: {jumlah_hadir}");
}
```
Output:
```
true as i32  = 1
false as i32 = 0
Jumlah hari hadir: 2
```
Trik ini berguna untuk **menghitung berapa banyak yang `true`**.

Kebalikannya (angka menjadi boolean) **tidak bisa** dengan `as`. Kalau mau, bandingkan dengan nol: `angka != 0` (bagian 2).

### Boolean di unit test
Di Day 1 kamu sudah kenal `assert!`. `assert!` menerima sebuah **boolean**: test lulus kalau nilainya `true`.
```rust
fn main() {
    println!("Jalankan dengan: cargo test");
}

#[test]
fn test_boolean() {
    let sudah_makan = true;
    assert!(sudah_makan);
    assert_eq!(true as i32, 1);
}
```
Output `cargo test`:
```
running 1 test
test test_boolean ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `let a = True;` | `cannot find value True in this scope` | Huruf kecil semua: `true` |
| `let a: bool = "true";` | `expected bool, found &str` | Hapus tanda kutip: `true` |
| `let x = true + 1;` | `cannot add {integer} to bool` | Boolean tidak bisa dihitung. Ubah dulu: `true as i32 + 1` |
| `let a = 1 as bool;` | `cannot cast i32 as bool` | Bandingkan dengan nol: `1 != 0` |

### ✍️ Latihan mini
1. Buat 3 variable boolean tentang dirimu (misalnya `sudah_mandi`, `punya_motor`, `suka_kopi`), lalu cetak semuanya.
2. Buat 5 variable boolean `hadir_senin` sampai `hadir_jumat`. Hitung jumlah hari hadir memakai `as i32`.
3. Ganti nama-nama ini menjadi nama boolean yang lebih jelas: `bayar`, `member`, `stok`.

---

## 2. Comparison Operators

### 🤔 Apa itu?
**Comparison operator** (operator perbandingan) adalah simbol untuk **membandingkan dua nilai**. Hasilnya **selalu boolean**: `true` atau `false`.

Analogi: **timbangan**. Taruh dua benda di kiri dan kanan, lalu timbangan menjawab "kiri lebih berat?", jawabannya ya atau tidak.

| Operator | Arti | Contoh | Hasil |
|---|---|---|---|
| `==` | sama dengan | `5 == 5` | `true` |
| `!=` | tidak sama dengan | `5 != 3` | `true` |
| `<` | lebih kecil dari | `3 < 5` | `true` |
| `>` | lebih besar dari | `3 > 5` | `false` |
| `<=` | lebih kecil **atau sama dengan** | `5 <= 5` | `true` |
| `>=` | lebih besar **atau sama dengan** | `4 >= 5` | `false` |

> 💡 Cara mengingat `<` dan `>`: sisi yang **terbuka lebar** menghadap ke angka yang **lebih besar**. Di `3 < 5`, mulut `<` terbuka ke arah `5`.

### Contoh: semua operator
```rust
fn main() {
    let a = 10;
    let b = 3;

    println!("{a} == {b} -> {}", a == b);
    println!("{a} != {b} -> {}", a != b);
    println!("{a} <  {b} -> {}", a < b);
    println!("{a} >  {b} -> {}", a > b);
    println!("{a} <= {b} -> {}", a <= b);
    println!("{a} >= {b} -> {}", a >= b);
}
```
Output:
```
10 == 3 -> false
10 != 3 -> true
10 <  3 -> false
10 >  3 -> true
10 <= 3 -> false
10 >= 3 -> true
```

### Menyimpan hasil perbandingan
Karena hasilnya boolean, hasil perbandingan bisa disimpan di variable:
```rust
fn main() {
    let nilai_budi = 78;
    let batas_lulus = 75;

    let lulus = nilai_budi >= batas_lulus;
    let nilai_sempurna = nilai_budi == 100;

    println!("Nilai Budi: {nilai_budi}");
    println!("Lulus? {lulus}");
    println!("Nilai sempurna? {nilai_sempurna}");
}
```
Output:
```
Nilai Budi: 78
Lulus? true
Nilai sempurna? false
```

### `<` vs `<=`: hati-hati di batas
Perbedaan kecil ini sering membuat bug. Misalnya aturan: "Lulus kalau nilai **minimal** 75".
```rust
fn main() {
    let nilai = 75;

    let pakai_lebih_besar = nilai > 75; // salah untuk aturan "minimal 75"
    let pakai_lebih_besar_sama = nilai >= 75; // benar

    println!("nilai > 75  -> {pakai_lebih_besar}");
    println!("nilai >= 75 -> {pakai_lebih_besar_sama}");
}
```
Output:
```
nilai > 75  -> false
nilai >= 75 -> true
```
Kata "minimal", "paling sedikit", "ke atas" biasanya berarti `>=`. Kata "maksimal", "paling banyak" biasanya berarti `<=`.

### Membandingkan desimal (float): jangan pakai `==`
Ini kejutan untuk banyak pemula:
```rust
fn main() {
    let hasil = 0.1 + 0.2;
    println!("0.1 + 0.2 = {hasil}");
    println!("Sama dengan 0.3? {}", hasil == 0.3);
}
```
Output:
```
0.1 + 0.2 = 0.30000000000000004
Sama dengan 0.3? false
```
Kenapa? Komputer menyimpan angka desimal dalam bentuk biner (0 dan 1). Beberapa angka seperti `0.1` **tidak bisa disimpan dengan tepat**, mirip seperti `1/3` yang tidak bisa ditulis tepat dalam desimal (`0.3333...`). Hasilnya ada selisih yang sangat kecil.

Cara yang benar: cek apakah **selisihnya cukup kecil**. Method `.abs()` mengambil nilai mutlak (membuang tanda minus):
```rust
fn main() {
    let hasil: f64 = 0.1 + 0.2;
    let selisih = (hasil - 0.3).abs();
    let hampir_sama = selisih < 0.000001;

    println!("Selisih: {selisih}");
    println!("Hampir sama dengan 0.3? {hampir_sama}");
}
```
Output:
```
Selisih: 0.00000000000000005551115123125783
Hampir sama dengan 0.3? true
```

> 💡 Untuk perbandingan `<`, `>`, `<=`, `>=` pada float biasanya aman. Yang berbahaya adalah `==` dan `!=`.

### Tidak bisa membandingkan tipe yang berbeda
Rust sangat ketat soal tipe data. Kamu **tidak bisa** membandingkan `i32` dengan `f64` secara langsung:
```rust
fn main() {
    let a: i32 = 5;
    let b: f64 = 5.0;
    let sama = a == b;
    println!("{sama}");
}
```
Error:
```
error[E0308]: mismatched types
 --> src/main.rs:4:21
  |
4 |     let sama = a == b;
  |                -    ^ expected `i32`, found `f64`
  |                |
  |                expected because this is `i32`
```
Solusinya, samakan dulu tipenya memakai `as`:
```rust
fn main() {
    let a: i32 = 5;
    let b: f64 = 5.0;
    let sama = a as f64 == b;
    let lebih_kecil = (a as f64) < b;
    println!("Sama? {sama}");
    println!("Lebih kecil? {lebih_kecil}");
}
```
Output:
```
Sama? true
Lebih kecil? false
```
Perhatikan tanda kurung di `(a as f64) < b`. Tanpa kurung, Rust salah paham dan mengira `<` adalah bagian dari nama tipe. Jadi biasakan: **kalau memakai `as` lalu `<`, beri tanda kurung.**

### `=` vs `==`: jangan tertukar!
| Simbol | Nama | Arti | Contoh |
|---|---|---|---|
| `=` | assignment | **Memberi** nilai ke variable | `let umur = 17;` |
| `==` | equality | **Bertanya** apakah dua nilai sama | `umur == 17` |

Analogi: `=` itu **menuliskan** angka di papan tulis. `==` itu **bertanya** "apakah yang tertulis di papan angka 17?".

Kalau tertukar, Rust akan menegurmu:
```rust
fn main() {
    let umur = 17;
    assert!(umur = 17);
}
```
Error:
```
error[E0308]: mismatched types
 --> src/main.rs:3:13
  |
3 |     assert!(umur = 17);
  |             ^^^^^^^^^ expected `bool`, found `()`
  |
help: you might have meant to compare for equality
  |
3 |     assert!(umur == 17);
  |                   +
```

### Membandingkan bukan hanya angka
Operator perbandingan juga bisa dipakai untuk boolean, huruf (char, bagian 4), tuple, dan array (bagian 5 dan 6):
```rust
fn main() {
    let jawaban_komang = true;
    let kunci_jawaban = true;
    println!("Jawaban benar? {}", jawaban_komang == kunci_jawaban);
    println!("'a' < 'b'? {}", 'a' < 'b');
}
```
Output:
```
Jawaban benar? true
'a' < 'b'? true
```

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `a == b` (a `i32`, b `f64`) | `expected i32, found f64` | Samakan tipe: `a as f64 == b` |
| `a as f64 < b` | `` `<` is interpreted as a start of generic arguments for `f64` `` | Beri kurung: `(a as f64) < b` |
| `assert!(umur = 17);` | `expected bool, found ()` | Pakai `==` untuk membandingkan |
| `1 < x < 10` | `comparison operators cannot be chained` | Pecah dua dan gabungkan: `1 < x && x < 10` (bagian 3) |
| `0.1 + 0.2 == 0.3` | Tidak error, tapi hasilnya `false` | Cek selisih: `(a - b).abs() < 0.000001` |
| `a => 3` atau `a =< 3` | Error sintaks (`expected one of ... found =>`) | Tanda `=` selalu di **belakang**: `>=` dan `<=` |

### ✍️ Latihan mini
1. Simpan `harga = 15000` dan `uang = 20000`. Buat boolean `uang_cukup` (uang lebih besar atau sama dengan harga), lalu cetak.
2. Simpan suhu `37.5` (f64). Buat boolean `demam` yang `true` kalau suhu **di atas** 37.5. Apa hasilnya? Kenapa?
3. Buat test dengan `assert!` yang mengecek `10 != 11` dan `7 <= 7`.

---

## 3. Boolean Operators

### 🤔 Apa itu?
**Boolean operator** (operator logika) dipakai untuk **menggabungkan** atau **membalik** boolean. Ada tiga:

| Operator | Nama | Arti sehari-hari |
|---|---|---|
| `&&` | AND (dan) | **Semua** syarat harus benar |
| `\|\|` | OR (atau) | **Salah satu** syarat benar sudah cukup |
| `!` | NOT (bukan) | **Membalik**: `true` jadi `false`, `false` jadi `true` |

> 💡 Simbol `||` adalah dua garis tegak. Di keyboard, biasanya ada di atas tombol Enter (tekan Shift + `\`).

### `&&` (AND): semua syarat harus terpenuhi
Analogi: untuk **membuat SIM**, kamu harus berumur minimal 17 tahun **DAN** punya KTP. Kalau salah satu tidak terpenuhi, tidak bisa.

```rust
fn main() {
    let umur = 18;
    let punya_ktp = true;

    let boleh_bikin_sim = umur >= 17 && punya_ktp;
    println!("Boleh bikin SIM? {boleh_bikin_sim}");
}
```
Output:
```
Boleh bikin SIM? true
```

Tabel kebenaran `&&` (semua kemungkinan):

| `a` | `b` | `a && b` |
|---|---|---|
| `true` | `true` | `true` |
| `true` | `false` | `false` |
| `false` | `true` | `false` |
| `false` | `false` | `false` |

Ingat: `&&` hanya `true` kalau **keduanya** `true`.

### `||` (OR): salah satu cukup
Analogi: kamu dapat **diskon** kalau kamu **member** **ATAU** belanja minimal Rp100.000. Salah satu saja sudah cukup.

```rust
fn main() {
    let member = false;
    let total_belanja = 120000;

    let dapat_diskon = member || total_belanja >= 100000;
    println!("Dapat diskon? {dapat_diskon}");
}
```
Output:
```
Dapat diskon? true
```

Tabel kebenaran `||`:

| `a` | `b` | `a \|\| b` |
|---|---|---|
| `true` | `true` | `true` |
| `true` | `false` | `true` |
| `false` | `true` | `true` |
| `false` | `false` | `false` |

Ingat: `||` hanya `false` kalau **keduanya** `false`.

### `!` (NOT): membalik
Analogi: tombol **kebalikan**. Kalau lampu nyala, `!` membuatnya mati.
```rust
fn main() {
    let hujan = false;
    let cerah = !hujan;

    println!("Hujan? {hujan}");
    println!("Cerah? {cerah}");
    println!("!true = {}", !true);
}
```
Output:
```
Hujan? false
Cerah? true
!true = false
```

| `a` | `!a` |
|---|---|
| `true` | `false` |
| `false` | `true` |

### Semua tabel kebenaran sekaligus
Program ini mencetak semua kombinasi. Ketik dan jalankan, lalu cocokkan dengan tabel di atas:
```rust
fn main() {
    println!("a     b     | a && b | a || b");

    let a = true;
    let b = true;
    println!("true  true  | {}   | {}", a && b, a || b);

    let b = false; // shadowing dari Day 2
    println!("true  false | {}  | {}", a && b, a || b);

    let a = false;
    let b = true;
    println!("false true  | {}  | {}", a && b, a || b);

    let b = false;
    println!("false false | {}  | {}", a && b, a || b);
}
```
Output:
```
a     b     | a && b | a || b
true  true  | true   | true
true  false | false  | true
false true  | false  | true
false false | false  | false
```

### Menggabungkan perbandingan
Kekuatan sebenarnya muncul saat operator logika digabung dengan operator perbandingan.

**Mengecek rentang** (apakah sebuah angka ada di antara dua batas):
```rust
fn main() {
    let jam = 14;
    let jam_kerja = jam >= 8 && jam < 17;
    println!("Jam {jam}, jam kerja? {jam_kerja}");

    let nilai = 105;
    let nilai_valid = nilai >= 0 && nilai <= 100;
    let nilai_tidak_valid = nilai < 0 || nilai > 100;
    println!("Nilai {nilai}, valid? {nilai_valid}");
    println!("Nilai {nilai}, tidak valid? {nilai_tidak_valid}");
}
```
Output:
```
Jam 14, jam kerja? true
Nilai 105, valid? false
Nilai 105, tidak valid? true
```

> 💡 Kalau menjalankan `cargo clippy` pada contoh ini, clippy menyarankan cara lain menulis rentang, misalnya `(8..17).contains(&jam)`. Itu bukan error. Cara menulis **range** `8..17` akan dibahas di Day 5 (For Loop). Untuk sekarang, `jam >= 8 && jam < 17` sudah benar.

**Contoh tiket bioskop**: boleh menonton film 17+ kalau umur minimal 17 dan punya tiket, dan tidak sedang diblokir.
```rust
fn main() {
    let umur = 16;
    let punya_tiket = true;
    let diblokir = false;

    let boleh_masuk = umur >= 17 && punya_tiket && !diblokir;
    println!("Budi boleh masuk? {boleh_masuk}");
}
```
Output:
```
Budi boleh masuk? false
```

### Short-circuit: Rust berhenti lebih awal
**Short-circuit** artinya Rust **berhenti mengecek** begitu jawabannya sudah pasti.

- Di `a && b`: kalau `a` sudah `false`, hasilnya **pasti** `false`. Rust **tidak mengecek** `b` sama sekali.
- Di `a || b`: kalau `a` sudah `true`, hasilnya **pasti** `true`. Rust **tidak mengecek** `b`.

Analogi: satpam mengecek syarat masuk "punya undangan **DAN** berpakaian rapi". Kalau tamu tidak punya undangan, satpam langsung menolak tanpa perlu melihat bajunya.

Ini bukan sekadar hemat waktu. Ini bisa **mencegah error**. Contoh: membagi dengan nol adalah hal terlarang (program akan crash).
```rust
fn main() {
    let pembagi = 0;
    let aman = pembagi != 0 && 10 / pembagi > 2;
    println!("Hasil: {aman}");
}
```
Output:
```
Hasil: false
```
Karena `pembagi != 0` bernilai `false`, Rust berhenti di situ dan **tidak pernah menjalankan** `10 / pembagi`. Programnya aman.

Kalau urutannya dibalik menjadi `10 / pembagi > 2 && pembagi != 0`, pembagian dijalankan duluan. Di contoh ini compiler cukup pintar untuk menolaknya:
```
error: this operation will panic at runtime
 --> src/main.rs:3:16
  |
3 |     let aman = 10 / pembagi > 2 && pembagi != 0;
  |                ^^^^^^^^^^^^ attempt to divide `10_i32` by zero
```
Pelajarannya: **taruh pengecekan "penjaga" di depan.**

### Urutan pengerjaan (precedence)
Seperti di matematika (kali dikerjakan sebelum tambah), operator logika juga punya urutan:

| Urutan | Operator |
|---|---|
| 1 (pertama) | `!` |
| 2 | Aritmatika: `*` `/` `%`, lalu `+` `-` |
| 3 | Perbandingan: `==` `!=` `<` `>` `<=` `>=` |
| 4 | `&&` |
| 5 (terakhir) | `\|\|` |

Artinya **`&&` dikerjakan sebelum `||`**, mirip seperti kali sebelum tambah.
```rust
fn main() {
    let a = true;
    let b = false;
    let c = false;

    let tanpa_kurung = a || b && c;
    let dengan_kurung = (a || b) && c;

    println!("a || b && c   = {tanpa_kurung}");
    println!("(a || b) && c = {dengan_kurung}");
}
```
Output:
```
a || b && c   = true
(a || b) && c = false
```
Dengan `a = true`, `b = false`, `c = false`, baris pertama dibaca `a || (b && c)` = `true || false` = `true`. Baris kedua: `(true || false) && false` = `true && false` = `false`.

> 💡 Jangan menghafal urutan. **Pakai tanda kurung** setiap kali kamu mencampur `&&` dan `||`. Kode jadi lebih jelas untuk dirimu dan orang lain.

Contoh nyata: "Boleh masuk kolam renang kalau (umur minimal 12 **atau** didampingi orang tua) **dan** sudah bayar."
```rust
fn main() {
    let umur = 10;
    let didampingi = true;
    let sudah_bayar = true;

    let boleh_renang = (umur >= 12 || didampingi) && sudah_bayar;
    println!("Boleh berenang? {boleh_renang}");
}
```
Output:
```
Boleh berenang? true
```

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `true and false` | `` `and` is not a logical operator `` | Pakai `&&` (dan `\|\|` untuk "or") |
| `1 < x < 10` | `comparison operators cannot be chained` | `1 < x && x < 10` |
| `let lulus = 1;` lalu `lulus && true` | `expected bool, found integer` | Rust tidak menganggap `1` sebagai `true`. Pakai `bool` sungguhan |
| `sudah_login == true` | Tidak error, tapi `cargo clippy` menegur `equality checks against true are unnecessary` | Cukup tulis `sudah_login` (atau `!sudah_login` untuk `== false`) |
| `a \|\| b && c` padahal maksudnya `(a \|\| b) && c` | Tidak error, tapi hasilnya beda | Pakai tanda kurung |

> 💡 Kamu mungkin melihat `&` dan `|` (satu simbol) di kode orang lain. Untuk boolean, keduanya mirip `&&` dan `||` tapi **tanpa short-circuit**. Sebagai pemula, selalu pakai `&&` dan `||`.

### ✍️ Latihan mini
1. Buat boolean `boleh_pinjam_buku`: `true` kalau punya kartu perpustakaan **dan** tidak punya denda.
2. Buat boolean `akhir_pekan` dari variable `hari_ke` (1 = Senin ... 7 = Minggu): `true` kalau hari ke-6 atau ke-7.
3. Tanpa menjalankan program, tebak hasil `!(true && false) || false`. Lalu cek dengan program.

---

## 4. Char

### 🤔 Apa itu?
**Char** (singkatan *character*) adalah tipe data untuk **satu karakter**: satu huruf, satu angka, satu simbol, atau satu emoji.

Analogi: kalau teks adalah **kalung manik-manik**, maka char adalah **satu butir maniknya**.

Char ditulis dengan **kutip satu** `'...'`:
```rust
fn main() {
    let huruf = 'K';
    let angka = '7';
    let simbol = '#';
    let spasi = ' ';
    let kepiting: char = '🦀';

    println!("Huruf: {huruf}");
    println!("Angka: {angka}");
    println!("Simbol: {simbol}");
    println!("Spasi: [{spasi}]");
    println!("Emoji: {kepiting}");
}
```
Output:
```
Huruf: K
Angka: 7
Simbol: #
Spasi: [ ]
Emoji: 🦀
```

> 💡 `'7'` (char) **berbeda** dengan `7` (angka). `'7'` hanya gambar angka tujuh, tidak bisa dijumlahkan seperti angka.

### Kutip satu vs kutip dua
Ini aturan yang sangat penting:

| Tulisan | Tipe | Arti |
|---|---|---|
| `'a'` | `char` | **Satu** karakter |
| `"a"` | teks (`&str`) | Teks yang kebetulan isinya satu huruf |
| `"Komang"` | teks (`&str`) | Teks berisi banyak karakter |

Tipe teks (`&str` dan `String`) akan dibahas lengkap di Day 4. Untuk sekarang ingat: **kutip satu untuk char, kutip dua untuk teks.**

Kalau memakai kutip dua untuk char:
```rust
fn main() {
    let huruf: char = "a";
    println!("{huruf}");
}
```
Error:
```
error[E0308]: mismatched types
 --> src/main.rs:2:23
  |
2 |     let huruf: char = "a";
  |                ----   ^^^ expected `char`, found `&str`
  |                |
  |                expected due to this
  |
help: if you meant to write a `char` literal, use single quotes
```

Kalau memasukkan lebih dari satu karakter ke kutip satu:
```rust
fn main() {
    let huruf = 'ab';
    println!("{huruf}");
}
```
Error:
```
error: character literal may only contain one codepoint
 --> src/main.rs:2:17
  |
2 |     let huruf = 'ab';
  |                 ^^^^
  |
help: if you meant to write a string literal, use double quotes
```

### Unicode: semua huruf di dunia
Char di Rust memakai standar **Unicode**. Unicode adalah "kamus besar" yang memberi **nomor unik** untuk hampir semua karakter di dunia: huruf Latin, huruf Jepang, aksara Jawa dan Bali, simbol matematika, sampai emoji.

```rust
fn main() {
    let latin = 'A';
    let aksen = 'é';
    let jepang = 'あ';
    let aksara_bali = 'ᬅ';
    let simbol = '∞';
    let emoji = '😀';

    println!("{latin} {aksen} {jepang} {aksara_bali} {simbol} {emoji}");
}
```
Output:
```
A é あ ᬅ ∞ 😀
```

> 💡 Kalau aksara Bali atau Jepang tampil sebagai kotak kosong di terminalmu, itu masalah **font** terminal, bukan masalah programmu.

### Ukuran char: 4 byte
Supaya bisa menampung semua karakter Unicode, setiap char memakai **4 byte**:
```rust
fn main() {
    println!("Ukuran char: {} byte", std::mem::size_of::<char>());
}
```
Output:
```
Ukuran char: 4 byte
```

### Nomor Unicode (code point)
Setiap char punya nomor Unicode yang disebut **code point**. Kamu bisa melihat nomornya dengan `as u32`:
```rust
fn main() {
    println!("'A' = {}", 'A' as u32);
    println!("'B' = {}", 'B' as u32);
    println!("'a' = {}", 'a' as u32);
    println!("'0' = {}", '0' as u32);
    println!("'🦀' = {}", '🦀' as u32);
}
```
Output:
```
'A' = 65
'B' = 66
'a' = 97
'0' = 48
'🦀' = 129408
```
Perhatikan: huruf besar `'A'` (65) dan huruf kecil `'a'` (97) punya nomor **berbeda**. Bagi komputer, keduanya karakter yang berbeda.

Karena itu char juga bisa **dibandingkan**. Yang dibandingkan adalah nomornya:
```rust
fn main() {
    println!("'a' < 'z'? {}", 'a' < 'z');
    println!("'Z' < 'a'? {}", 'Z' < 'a');
    println!("'A' == 'a'? {}", 'A' == 'a');
}
```
Output:
```
'a' < 'z'? true
'Z' < 'a'? true
'A' == 'a'? false
```
`'Z' < 'a'` bernilai `true` karena semua huruf besar (65 sampai 90) bernomor lebih kecil dari huruf kecil (97 sampai 122).

Kebalikannya, dari nomor menjadi char, bisa memakai `char::from_u32`:
```rust
fn main() {
    let c = char::from_u32(75);
    println!("{:?}", c);
}
```
Output:
```
Some('K')
```
Hasilnya dibungkus `Some(...)` karena tidak semua nomor adalah karakter yang valid. `Some` dan `{:?}` akan dijelaskan nanti (`{:?}` di bagian 5, `Some` di Day 10). Untuk sekarang cukup tahu bahwa fitur ini ada.

### Bertanya ke sebuah char (method)
**Method** adalah "kemampuan" yang dimiliki sebuah nilai, dipanggil dengan tanda titik: `nilai.nama_method()`. Char punya banyak method yang menjawab pertanyaan ya/tidak, jadi hasilnya **boolean**.

| Method | Pertanyaan | `'a'` | `'Z'` | `'7'` | `' '` |
|---|---|---|---|---|---|
| `is_alphabetic()` | Apakah huruf? | `true` | `true` | `false` | `false` |
| `is_numeric()` | Apakah angka? | `false` | `false` | `true` | `false` |
| `is_alphanumeric()` | Huruf **atau** angka? | `true` | `true` | `true` | `false` |
| `is_uppercase()` | Huruf besar? | `false` | `true` | `false` | `false` |
| `is_lowercase()` | Huruf kecil? | `true` | `false` | `false` | `false` |
| `is_whitespace()` | Spasi/tab/enter? | `false` | `false` | `false` | `true` |

```rust
fn main() {
    let c = 'R';

    println!("Karakter: {c}");
    println!("Huruf?       {}", c.is_alphabetic());
    println!("Angka?       {}", c.is_numeric());
    println!("Huruf besar? {}", c.is_uppercase());
    println!("Huruf kecil? {}", c.is_lowercase());
    println!("Spasi?       {}", c.is_whitespace());
}
```
Output:
```
Karakter: R
Huruf?       true
Angka?       false
Huruf besar? true
Huruf kecil? false
Spasi?       false
```

Method ini juga mengerti huruf non-Latin:
```rust
fn main() {
    println!("'ᬅ' huruf? {}", 'ᬅ'.is_alphabetic());
    println!("'é' huruf? {}", 'é'.is_alphabetic());
    println!("'🦀' huruf? {}", '🦀'.is_alphabetic());
}
```
Output:
```
'ᬅ' huruf? true
'é' huruf? true
'🦀' huruf? false
```

### Mengubah huruf besar/kecil
Ada dua method yang menghasilkan **char baru** (bukan boolean):
```rust
fn main() {
    let kecil = 'k';
    let besar = kecil.to_ascii_uppercase();
    let kecil_lagi = 'M'.to_ascii_lowercase();
    let angka = '5'.to_ascii_uppercase(); // bukan huruf, tidak berubah

    println!("{kecil} -> {besar}");
    println!("M -> {kecil_lagi}");
    println!("5 -> {angka}");
}
```
Output:
```
k -> K
M -> m
5 -> 5
```
Kata **ASCII** artinya method ini hanya mengubah huruf Latin dasar (A sampai Z). Huruf lain dibiarkan apa adanya.

### Menggabungkan dengan operator logika
```rust
fn main() {
    let c = 'b';
    let huruf_vokal = c == 'a' || c == 'i' || c == 'u' || c == 'e' || c == 'o';
    let huruf_konsonan = c.is_alphabetic() && !huruf_vokal;

    println!("'{c}' vokal? {huruf_vokal}");
    println!("'{c}' konsonan? {huruf_konsonan}");
}
```
Output:
```
'b' vokal? false
'b' konsonan? true
```

### Karakter khusus (escape)
Beberapa karakter tidak bisa diketik langsung di antara kutip satu. Gunakan **garis miring terbalik** `\` (disebut *escape*), sama seperti di teks pada Day 1:

| Tulis | Arti |
|---|---|
| `'\n'` | Pindah baris (*newline*) |
| `'\t'` | Tab |
| `'\''` | Tanda kutip satu `'` |
| `'\\'` | Garis miring terbalik `\` |

```rust
fn main() {
    let kutip = '\'';
    let miring = '\\';
    let tab = '\t';
    let enter = '\n';

    println!("Kutip: {kutip}");
    println!("Miring: {miring}");
    println!("A{tab}B");
    print!("Baris satu{enter}Baris dua{enter}");
}
```
Output:
```
Kutip: '
Miring: \
A	B
Baris satu
Baris dua
```
Meskipun ditulis dengan dua simbol (`\` dan `n`), `'\n'` tetap **satu** char.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `let c: char = "a";` | `expected char, found &str` | Pakai kutip satu: `'a'` |
| `let c = 'ab';` | `character literal may only contain one codepoint` | Char hanya satu karakter. Untuk teks pakai `"ab"` |
| `let c = '';` | `empty character literal` | Char tidak boleh kosong. Isi satu karakter, misalnya `' '` (spasi) |
| `let c = ''';` | ``character constant must be escaped: `'` `` | Tulis `'\''` |
| `'7' + 1` | `cannot add {integer} to char` | `'7'` bukan angka. Kalau butuh angka, tulis `7` |

### ✍️ Latihan mini
1. Simpan inisial namamu sebagai char (misalnya `'K'`), lalu cetak nomor Unicode-nya dengan `as u32`.
2. Untuk char `'x'`, cetak hasil `is_alphabetic`, `is_numeric`, `is_uppercase`, lalu ubah menjadi huruf besar.
3. Buat boolean `huruf_besar_atau_angka` untuk sebuah char: `true` kalau char itu huruf besar **atau** angka. Coba dengan `'A'`, `'a'`, dan `'9'`.

---

## 5. Tuple

### 🤔 Apa itu?
**Tuple** adalah cara **mengelompokkan beberapa nilai** (boleh berbeda tipe) menjadi **satu** nilai.

Analogi: **kotak bekal** dengan beberapa sekat. Satu sekat berisi nasi, satu sekat lauk, satu sekat buah. Isinya berbeda-beda, tapi dibawa sebagai **satu** kotak.

Contoh: data seorang siswa terdiri dari nama (teks), umur (angka bulat), dan nilai (desimal). Daripada tiga variable terpisah, kita kelompokkan menjadi satu tuple:
```rust
fn main() {
    let siswa = ("Budi", 17, 88.5);
    println!("Nama: {}", siswa.0);
    println!("Umur: {}", siswa.1);
    println!("Nilai: {}", siswa.2);
}
```
Output:
```
Nama: Budi
Umur: 17
Nilai: 88.5
```

Aturan tuple:
- Ditulis dengan **kurung biasa** `( )`, isinya dipisah **koma**
- Isinya boleh **berbeda tipe**
- Jumlah isinya **tetap**. Setelah dibuat, tidak bisa ditambah atau dikurangi
- Urutan **penting**: `("Budi", 17)` berbeda dengan `(17, "Budi")`

### Type annotation tuple
Tipe tuple ditulis dengan menyebutkan tipe setiap isinya, berurutan:
```rust
fn main() {
    let titik: (i32, i32) = (3, -5);
    let produk: (&str, u32, bool) = ("Kopi Susu", 18000, true);

    println!("Titik: x = {}, y = {}", titik.0, titik.1);
    println!(
        "{} harganya Rp{}, tersedia: {}",
        produk.0, produk.1, produk.2
    );
}
```
Output:
```
Titik: x = 3, y = -5
Kopi Susu harganya Rp18000, tersedia: true
```
`&str` adalah tipe untuk teks yang ditulis dengan kutip dua. Detailnya dibahas di Day 4.

### Mengambil isi tuple dengan `.0`, `.1`, `.2`
Isi tuple diambil memakai **titik + nomor urut**. Nomor urut **dimulai dari 0**, bukan 1.

```
let siswa = ("Budi", 17, 88.5);
              ^^^^^^  ^^  ^^^^
              .0      .1  .2
```

> 💡 Hampir semua hal di pemrograman **mulai menghitung dari 0**. Awalnya aneh, tapi nanti terbiasa. Isi pertama = nomor 0, isi kedua = nomor 1, dan seterusnya.

### Mencetak tuple dengan `{:?}` dan `{:#?}`
Coba cetak tuple dengan `{}`:
```rust
fn main() {
    let data = (10, 2.5);
    println!("{}", data);
}
```
Error:
```
error[E0277]: `({integer}, {float})` doesn't implement `std::fmt::Display`
 --> src/main.rs:3:20
  |
3 |     println!("{}", data);
  |               --   ^^^^ `({integer}, {float})` cannot be formatted with the default formatter
  |               |
  |               required by this formatting parameter
  |
  = help: the trait `std::fmt::Display` is not implemented for `({integer}, {float})`
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
```
Artinya: `{}` hanya untuk tampilan "rapi untuk pengguna" (disebut **Display**), dan Rust tidak tahu bagaimana tuple seharusnya ditampilkan secara rapi. Perhatikan baris `note`: Rust menyarankan `{:?}`.

`{:?}` adalah format **Debug**: tampilan "apa adanya" untuk programmer, berguna untuk mengecek isi data.
```rust
fn main() {
    let siswa = ("Budi", 17, 88.5);
    let siswa_tanpa_nama = (17, 88.5);

    println!("{:?}", siswa);
    println!("{siswa:?}"); // sama saja, nama variable ditulis di dalam
    println!("{:?}", siswa_tanpa_nama);
    println!("{:#?}", siswa);
}
```
Output:
```
("Budi", 17, 88.5)
("Budi", 17, 88.5)
(17, 88.5)
(
    "Budi",
    17,
    88.5,
)
```
- `{:?}` mencetak dalam satu baris. Teks ditampilkan **lengkap dengan kutip**
- `{:#?}` mencetak dengan **rapi**, satu isi per baris (*pretty print*). Berguna untuk data yang panjang

| Format | Nama | Untuk siapa | Contoh hasil untuk `'a'` |
|---|---|---|---|
| `{}` | Display | Pengguna program | `a` |
| `{:?}` | Debug | Programmer | `'a'` |
| `{:#?}` | Debug (pretty) | Programmer, data panjang | `'a'` |

### Destructuring: membongkar tuple
**Destructuring** artinya membongkar isi tuple langsung ke beberapa variable sekaligus. Analogi: membuka kotak bekal dan memindahkan isinya ke piring masing-masing.
```rust
fn main() {
    let siswa = ("Komang", 16, 91.0);
    let (nama, umur, nilai) = siswa;

    println!("{nama} berumur {umur} tahun, nilainya {nilai}");
}
```
Output:
```
Komang berumur 16 tahun, nilainya 91
```
Nama variable di kiri **bebas**, yang penting **jumlahnya sama** dengan isi tuple. Dengan destructuring, kode lebih mudah dibaca daripada `siswa.0`, `siswa.1`, `siswa.2`.

### Mengabaikan isi dengan `_`
Kalau hanya butuh sebagian isi, pakai `_` (garis bawah) untuk bagian yang tidak dipakai:
```rust
fn main() {
    let siswa = ("Komang", 16, 91.0);
    let (nama, _, nilai) = siswa;

    println!("{nama}: {nilai}");
}
```
Output:
```
Komang: 91
```
`_` artinya "ada isinya, tapi aku tidak peduli".

### Tuple yang bisa diubah
Sama seperti variable lain, tuple bisa diubah kalau memakai `mut`. Yang bisa diubah adalah **nilai** isinya, bukan **tipe** atau **jumlah** isinya.
```rust
fn main() {
    let mut posisi = (0, 0);
    println!("Posisi awal: {:?}", posisi);

    posisi.0 = 5; // geser ke kanan
    posisi.1 += 3; // geser ke atas
    println!("Posisi baru: {:?}", posisi);
}
```
Output:
```
Posisi awal: (0, 0)
Posisi baru: (5, 3)
```

### Membandingkan tuple
Tuple bisa dibandingkan dengan `==` kalau tipenya sama. Hasilnya `true` hanya kalau **semua isinya sama dan urutannya sama**:
```rust
fn main() {
    let a = (1, 2);
    let b = (1, 2);
    let c = (2, 1);

    println!("a == b? {}", a == b);
    println!("a == c? {}", a == c);
}
```
Output:
```
a == b? true
a == c? false
```

### Tuple di dalam tuple
Isi tuple boleh berupa tuple lain:
```rust
fn main() {
    let toko = ("Warung Komang", (-8.65, 115.22));
    println!("Nama toko: {}", toko.0);
    println!("Lokasi: {:?}", toko.1);
    println!("Lintang: {}", toko.1.0);
}
```
Output:
```
Nama toko: Warung Komang
Lokasi: (-8.65, 115.22)
Lintang: -8.65
```

### Unit: tuple kosong `()`
Tuple tanpa isi ditulis `()` dan disebut **unit**. Unit artinya "tidak ada nilai yang berarti".
```rust
fn main() {
    let kosong = ();
    println!("{:?}", kosong);
}
```
Output:
```
()
```
Kenapa ini penting? Kamu akan sering melihat `()` di pesan error. Misalnya di bagian 2, error `expected bool, found ()` muncul karena `umur = 17` (assignment) tidak menghasilkan nilai apa pun, yaitu `()`. Function `main` juga mengembalikan `()`.

### Berapa banyak isi tuple yang wajar?
Secara teknis tuple bisa berisi banyak nilai, tapi `{:?}` hanya bisa mencetak tuple sampai **12 isi**. Lebih penting lagi, `data.7` atau `data.9` sangat sulit dibaca karena kamu harus mengingat nomor 7 itu isinya apa.

> 💡 Pakai tuple untuk **2 sampai 3 isi** yang jelas hubungannya, misalnya koordinat `(x, y)` atau `(nama, kelas)`. Kalau lebih dari itu, nanti gunakan **struct** (Day 8), yang setiap isinya punya **nama**.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `println!("{}", data);` | `` `({integer}, {float})` doesn't implement `std::fmt::Display` `` | Pakai `{:?}` atau `{:#?}` |
| `data.2` padahal isinya hanya 2 | `` no field `2` on type `({integer}, {float})` `` | Ingat, mulai dari 0: isi terakhir adalah `.1` |
| `let (a, b) = (1, 2, 3);` | `expected a tuple with 3 elements, found one with 2 elements` | Jumlah variable harus sama, atau pakai `_` |
| `data.0 = 5;` tanpa `mut` | `` cannot assign to `data.0`, as `data` is not declared as mutable `` | `let mut data = ...` |
| `siswa[0]` | `cannot index into a value of type (&str, {integer})` | Tuple tidak memakai `[ ]`. Pakai titik: `siswa.0` |

### ✍️ Latihan mini
1. Buat tuple `buku` berisi judul (teks), jumlah halaman (`u32`), dan sudah dibaca (`bool`). Cetak setiap isinya dengan `.0`, `.1`, `.2`, lalu cetak semuanya dengan `{:?}` dan `{:#?}`.
2. Bongkar tuple `("Budi", "Denpasar", 2008)` menjadi tiga variable, lalu cetak kalimat "Budi dari Denpasar, lahir 2008".
3. Buat tuple `mut skor = (0, 0)` untuk skor pertandingan. Tambah 2 poin ke tim pertama dan 1 poin ke tim kedua, lalu cetak hasilnya. Buat boolean `tim_satu_menang`.

---

## 6. Array

### 🤔 Apa itu?
**Array** adalah kumpulan beberapa nilai dengan **tipe yang sama** dan **jumlah yang tetap**, disimpan berurutan.

Analogi: **rak telur**. Satu rak berisi tepat 6 lubang (jumlah tetap), dan semua lubangnya hanya untuk telur (tipe sama). Setiap lubang punya nomor posisi.

```
let nilai = [80, 95, 70, 88, 92];
index:        0   1   2   3   4
```

Kapan pakai array? Saat kamu punya **banyak data sejenis**: nilai 5 mata pelajaran, suhu 7 hari, nama 12 bulan.

### Membuat array
```rust
fn main() {
    let nilai = [80, 95, 70, 88, 92];
    let hari = ["Senin", "Selasa", "Rabu", "Kamis", "Jumat"];
    let hadir = [true, true, false, true, true];

    println!("Nilai: {:?}", nilai);
    println!("Hari: {:?}", hari);
    println!("Hadir: {:?}", hadir);
}
```
Output:
```
Nilai: [80, 95, 70, 88, 92]
Hari: ["Senin", "Selasa", "Rabu", "Kamis", "Jumat"]
Hadir: [true, true, false, true, true]
```
- Ditulis dengan **kurung siku** `[ ]`, isinya dipisah koma
- Setiap isi disebut **elemen**
- Sama seperti tuple, array dicetak dengan `{:?}` atau `{:#?}`, bukan `{}`

### Type annotation array: `[tipe; jumlah]`
```rust
fn main() {
    let suhu: [f64; 3] = [30.5, 31.0, 29.8];
    let kode: [char; 4] = ['R', 'U', 'S', 'T'];

    println!("Suhu: {:?}", suhu);
    println!("Kode: {:?}", kode);
}
```
Output:
```
Suhu: [30.5, 31.0, 29.8]
Kode: ['R', 'U', 'S', 'T']
```
`[f64; 3]` dibaca "array berisi **3** elemen bertipe **f64**". Jumlah elemen adalah **bagian dari tipe**. Jadi `[i32; 3]` dan `[i32; 4]` adalah dua tipe yang berbeda.

### Membuat array dengan nilai yang sama: `[nilai; jumlah]`
```rust
fn main() {
    let skor_awal = [0; 5];
    let kursi_kosong = [true; 4];

    println!("{:?}", skor_awal);
    println!("{:?}", kursi_kosong);
}
```
Output:
```
[0, 0, 0, 0, 0]
[true, true, true, true]
```
Perhatikan bedanya: di **tipe**, `[i32; 5]` artinya "tipe i32, 5 elemen". Di **nilai**, `[0; 5]` artinya "angka 0, diulang 5 kali".

### Mengambil elemen dengan index
**Index** adalah nomor posisi elemen, ditulis di dalam kurung siku. Sama seperti tuple, index **mulai dari 0**.
```rust
fn main() {
    let buah = ["apel", "jeruk", "mangga", "pisang"];

    println!("Buah pertama: {}", buah[0]);
    println!("Buah kedua: {}", buah[1]);
    println!("Buah terakhir: {}", buah[3]);
}
```
Output:
```
Buah pertama: apel
Buah kedua: jeruk
Buah terakhir: pisang
```
Untuk array berisi 4 elemen, index-nya `0, 1, 2, 3`. **Index terakhir selalu jumlah elemen dikurangi 1.**

### Menghitung jumlah elemen: `.len()`
Method `.len()` (singkatan *length*, panjang) memberi tahu berapa banyak elemen di array:
```rust
fn main() {
    let buah = ["apel", "jeruk", "mangga", "pisang"];
    let jumlah = buah.len();

    println!("Ada {jumlah} buah");
    println!("Index terakhir: {}", jumlah - 1);
    println!("Buah terakhir: {}", buah[jumlah - 1]);
}
```
Output:
```
Ada 4 buah
Index terakhir: 3
Buah terakhir: pisang
```
Hasil `.len()` bertipe **`usize`**, tipe bilangan bulat tanpa minus yang dipakai Rust untuk ukuran dan index.

### Index di luar batas (out of bounds)
Apa yang terjadi kalau kita meminta elemen yang tidak ada? Rust **tidak akan** diam-diam memberi nilai acak. Ada dua kemungkinan.

**1. Compiler sudah tahu saat compile.** Kalau index-nya jelas terlihat di kode, program **tidak bisa di-compile**:
```rust
fn main() {
    let nilai = [80, 90, 75];
    println!("{}", nilai[5]);
}
```
Error:
```
error: this operation will panic at runtime
 --> src/main.rs:3:20
  |
3 |     println!("{}", nilai[5]);
  |                    ^^^^^^^^ index out of bounds: the length is 3 but the index is 5
  |
  = note: `#[deny(unconditional_panic)]` on by default
```

**2. Baru ketahuan saat program jalan.** Kalau index dihitung saat program berjalan, compiler tidak selalu bisa menebaknya. Program akan berhenti mendadak. Ini disebut **panic**:
```rust
fn main() {
    let nilai = [80, 90, 75];
    let i = nilai.len(); // 3, padahal index terakhir adalah 2
    println!("Mengambil index {i}...");
    println!("{}", nilai[i]);
    println!("Baris ini tidak akan pernah dicetak");
}
```
Output:
```
Mengambil index 3...

thread 'main' (12345) panicked at src/main.rs:5:20:
index out of bounds: the len is 3 but the index is 3
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
(Angka di dalam kurung setelah `'main'` bisa berbeda di komputermu.)

Ini kesalahan klasik yang disebut **off-by-one** (meleset satu): lupa bahwa index terakhir adalah `len() - 1`.

> 💡 Panic memang terlihat menakutkan, tapi ini **perlindungan**. Di beberapa bahasa lain, membaca di luar batas array bisa diam-diam mengambil data sampah dari memori dan menimbulkan bug yang sangat sulit dicari, bahkan celah keamanan. Rust memilih berhenti dan memberi tahu letak kesalahannya.

### Mengubah elemen array
Array bisa diubah isinya kalau memakai `mut`:
```rust
fn main() {
    let mut nilai = [80, 90, 75];
    println!("Sebelum remedial: {:?}", nilai);

    nilai[2] = 85; // nilai ketiga diperbaiki
    nilai[0] += 5; // nilai pertama ditambah 5
    println!("Sesudah remedial: {:?}", nilai);
}
```
Output:
```
Sebelum remedial: [80, 90, 75]
Sesudah remedial: [85, 90, 85]
```
Yang bisa diubah hanya **nilai elemennya**. **Jumlah elemen** tetap tidak bisa diubah. Kalau butuh daftar yang bisa bertambah panjang, nanti ada **Vec** (Day 12).

### Array 2 dimensi
Isi array boleh berupa array lain. Hasilnya seperti **tabel** atau **denah kursi** dengan baris dan kolom:
```rust
fn main() {
    // 3 baris, setiap baris 4 kursi. 1 = terisi, 0 = kosong
    let kursi = [
        [1, 1, 0, 1], // baris 0
        [0, 0, 1, 1], // baris 1
        [1, 0, 0, 0], // baris 2
    ];

    println!("Denah: {:?}", kursi);
    println!("Baris 0: {:?}", kursi[0]);
    println!("Baris 1, kursi 2: {}", kursi[1][2]);
    println!("Jumlah baris: {}", kursi.len());
    println!("Kursi per baris: {}", kursi[0].len());
}
```
Output:
```
Denah: [[1, 1, 0, 1], [0, 0, 1, 1], [1, 0, 0, 0]]
Baris 0: [1, 1, 0, 1]
Baris 1, kursi 2: 1
Jumlah baris: 3
Kursi per baris: 4
```
Cara membaca `kursi[1][2]`: ambil **baris** index 1, lalu dari baris itu ambil **kolom** index 2. Tipe array ini adalah `[[i32; 4]; 3]`: 3 baris, masing-masing berisi 4 angka.

### Method yang berguna
| Method | Fungsi | Hasil untuk `[80, 95, 70]` |
|---|---|---|
| `.len()` | Jumlah elemen | `3` |
| `.contains(&x)` | Apakah ada elemen `x`? | `.contains(&95)` = `true` |
| `.first()` | Elemen pertama | `Some(80)` |
| `.last()` | Elemen terakhir | `Some(70)` |
| `.iter().sum()` | Jumlah semua elemen | `245` |
| `.iter().max()` | Elemen terbesar | `Some(95)` |
| `.iter().min()` | Elemen terkecil | `Some(70)` |

```rust
fn main() {
    let nilai = [80, 95, 70];

    println!("Jumlah elemen: {}", nilai.len());
    println!("Ada nilai 95? {}", nilai.contains(&95));
    println!("Ada nilai 100? {}", nilai.contains(&100));
    println!("Pertama: {:?}", nilai.first());
    println!("Terakhir: {:?}", nilai.last());

    let total: i32 = nilai.iter().sum();
    println!("Total: {total}");
    println!("Tertinggi: {:?}", nilai.iter().max());
    println!("Terendah: {:?}", nilai.iter().min());
}
```
Output:
```
Jumlah elemen: 3
Ada nilai 95? true
Ada nilai 100? false
Pertama: Some(80)
Terakhir: Some(70)
Total: 245
Tertinggi: Some(95)
Terendah: Some(70)
```

Penjelasan singkat (cukup pahami garis besarnya):
- **`.contains(&95)`**: tanda `&` wajib ditulis. Artinya "pinjam nilai ini untuk dicek". Konsep "meminjam" dibahas lengkap di Day 7.
- **`Some(80)`**: `.first()`, `.last()`, `.max()`, dan `.min()` membungkus hasilnya dengan `Some(...)`. Kenapa? Karena array **bisa saja kosong**, dan dari array kosong tidak ada elemen pertama. `Some` artinya "ada hasilnya, ini dia". Detailnya di Day 10. Untuk sekarang, cetak saja dengan `{:?}`.
- **`.iter().sum()`**: `.iter()` artinya "jalan satu per satu ke setiap elemen", lalu `.sum()` menjumlahkan semuanya. Kamu **wajib** menuliskan tipe hasilnya (`let total: i32`), supaya Rust tahu hasil penjumlahannya bertipe apa. Iterator dibahas lengkap di Day 12.

### Membandingkan array
Array bisa dibandingkan dengan `==` kalau tipe dan jumlah elemennya sama:
```rust
fn main() {
    let kunci_jawaban = ['A', 'C', 'B', 'D'];
    let jawaban_budi = ['A', 'C', 'B', 'D'];
    let jawaban_komang = ['A', 'B', 'B', 'D'];

    println!("Budi benar semua? {}", jawaban_budi == kunci_jawaban);
    println!("Komang benar semua? {}", jawaban_komang == kunci_jawaban);
    println!(
        "Komang benar di soal 2? {}",
        jawaban_komang[1] == kunci_jawaban[1]
    );
}
```
Output:
```
Budi benar semua? true
Komang benar semua? false
Komang benar di soal 2? false
```

### Array vs Tuple
| | Tuple | Array |
|---|---|---|
| Tipe isi | **Boleh berbeda** | **Harus sama** |
| Jumlah isi | Tetap | Tetap |
| Ditulis dengan | `( )` | `[ ]` |
| Contoh | `("Budi", 17, 88.5)` | `[80, 95, 70]` |
| Contoh tipe | `(&str, i32, f64)` | `[i32; 3]` |
| Cara mengambil isi | Titik: `siswa.0` | Kurung siku: `nilai[0]` |
| Index boleh dihitung? | Tidak, harus angka langsung | Ya, boleh variable: `nilai[i]` |
| Analogi | Kotak bekal bersekat | Rak telur |
| Dipakai untuk | Beberapa data **berbeda jenis** tentang satu hal | **Banyak** data **sejenis** |

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `let a = [80, 2.5];` | `expected integer, found floating-point number` | Semua elemen harus satu tipe: `[80.0, 2.5]` |
| `let a: [i32; 3] = [80, 90];` | `expected an array with a size of 3, found one with a size of 2` | Samakan jumlah elemen dengan tipe |
| `println!("{}", nilai);` | `` `[{integer}; 3]` doesn't implement `std::fmt::Display` `` | Pakai `{:?}` |
| `nilai[0] = 100;` tanpa `mut` | `` cannot assign to `nilai[_]`, as `nilai` is not declared as mutable `` | `let mut nilai = ...` |
| `nilai[5]` (array 3 elemen) | `index out of bounds: the length is 3 but the index is 5` | Index terakhir = `len() - 1` |
| `nilai.contains(90)` | `` expected `&{integer}`, found integer `` | Tambahkan `&`: `nilai.contains(&90)` |
| `let total = nilai.iter().sum();` | `type annotations needed` | Tulis tipenya: `let total: i32 = ...` |

### ✍️ Latihan mini
1. Buat array `suhu` berisi suhu 7 hari (f64). Cetak suhu hari pertama, hari terakhir (pakai `len() - 1`), dan seluruh array.
2. Buat array `bulan` berisi nama 12 bulan. Cetak bulan kelahiranmu memakai index. Hati-hati: Januari ada di index berapa?
3. Buat `let mut stok = [10; 4];`. Kurangi stok barang ke-3 sebanyak 4, lalu cetak. Buat boolean `ada_yang_habis` memakai `.contains(&0)`.
4. Sengaja akses index 10 dari array 3 elemen. Baca errornya. Lalu coba versi `nilai[nilai.len()]` dan lihat bedanya.

---

## 7. Rangkuman

| Topik | Inti |
|---|---|
| `bool` | Hanya `true` atau `false`. 1 byte. `true as i32` = `1` |
| Comparison | `==` `!=` `<` `>` `<=` `>=`, hasilnya selalu `bool`. Tipe harus sama. Jangan `==` pada float |
| `=` vs `==` | `=` memberi nilai, `==` bertanya apakah sama |
| Boolean operator | `&&` (semua benar), `\|\|` (salah satu benar), `!` (membalik). `&&` dikerjakan sebelum `\|\|` |
| Short-circuit | `&&` berhenti di `false` pertama, `\|\|` berhenti di `true` pertama |
| `char` | Satu karakter Unicode, kutip **satu** `'a'`. 4 byte. `as u32` untuk nomor Unicode |
| Tuple | `( )`, isi boleh beda tipe, akses `.0`, bongkar dengan `let (a, b) = ...` |
| `{:?}` / `{:#?}` | Format Debug untuk mencetak tuple, array, dan lainnya |
| `()` | Unit, tuple kosong, artinya "tidak ada nilai" |
| Array | `[ ]`, isi harus satu tipe, jumlah tetap, tipe `[i32; 5]`, index mulai 0 |
| Out of bounds | Index terakhir = `len() - 1`. Lebih dari itu: error compile atau panic |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Apa hasil `7 >= 7` dan `7 > 7`?
2. Kenapa `0.1 + 0.2 == 0.3` menghasilkan `false`?
3. Apa hasil `true || false && false`? Kenapa?
4. Apa beda `'a'` dan `"a"`?
5. Bagaimana cara mengambil isi kedua dari tuple `t` dan dari array `a`?
6. Array `[10, 20, 30, 40]` punya index terakhir berapa?
7. Kapan memakai tuple, kapan memakai array?
8. Kenapa `nilai.first()` menghasilkan `Some(80)` dan bukan `80` saja?

<details>
<summary>Lihat jawaban</summary>

1. `7 >= 7` = `true`, `7 > 7` = `false`.
2. Karena komputer tidak bisa menyimpan `0.1` dan `0.2` dengan tepat dalam biner, sehingga hasilnya `0.30000000000000004`. Bandingkan selisihnya saja.
3. `true`. `&&` dikerjakan duluan: `false && false` = `false`, lalu `true || false` = `true`.
4. `'a'` adalah `char` (satu karakter). `"a"` adalah teks (`&str`).
5. Tuple: `t.1`. Array: `a[1]`. Keduanya mulai dari 0.
6. `3` (jumlah elemen 4, dikurangi 1).
7. Tuple untuk beberapa data **berbeda tipe** tentang satu hal (misalnya nama dan umur). Array untuk **banyak data sejenis** (misalnya 5 nilai ujian).
8. Karena array bisa saja kosong. `Some(...)` menandakan "ada hasilnya". Detailnya di Day 10.

</details>

---

## 8. Challenge

### 🟢 Rapor Mini
Buat project baru `rapor_mini` yang mencetak rapor seorang siswa.

**Data yang disimpan:**
- Tuple `siswa` berisi `(nama, kelas)`, misalnya `("Komang Apriana", "X IPA 2")`
- Array `mapel` berisi 5 nama mata pelajaran
- Array `nilai` berisi 5 nilai (`i32`), urutannya sesuai `mapel`

**Yang harus dihitung:**
- `total`: jumlah semua nilai
- `rata_rata`: total dibagi jumlah mapel, bertipe `f64` (pakai `as f64`), dicetak dengan 2 angka di belakang koma (`{:.2}`)
- `lulus`: `true` kalau rata-rata minimal `75.0`
- `semua_di_atas_60`: `true` kalau **setiap** nilai minimal 60 (gabungkan 5 perbandingan dengan `&&`)
- `ada_nilai_sempurna`: `true` kalau ada nilai `100` (pakai `.contains`)
- `jumlah_tuntas`: berapa mapel yang nilainya minimal 75 (petunjuk: `(nilai[0] >= 75) as i32 + ...`)

**Contoh output** (dengan nilai `[85, 78, 92, 70, 88]`):
```
==============================
          RAPOR MINI
==============================
Nama  : Komang Apriana
Kelas : X IPA 2
------------------------------
Matematika     : 85
Bahasa Inggris : 78
IPA            : 92
IPS            : 70
Seni Budaya    : 88
------------------------------
Total          : 413
Rata-rata      : 82.60
Mapel tuntas   : 4 dari 5
------------------------------
Lulus?                 true
Semua nilai >= 60?     true
Ada nilai sempurna?    false
==============================
```

**Syarat:**
- Ambil nilai dan nama mapel dari array memakai index (`mapel[0]`, `nilai[0]`, dan seterusnya)
- Bongkar tuple `siswa` dengan destructuring: `let (nama, kelas) = siswa;`
- Minimal **3 unit test**, misalnya:
  - total dari `[85, 78, 92, 70, 88]` adalah `413`
  - rata-rata `413 as f64 / 5.0` lebih besar atau sama dengan `75.0`
  - `semua_di_atas_60` bernilai `false` kalau salah satu nilai `55`
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**
- `cargo test` harus lulus semua

> 💡 Supaya titik dua sejajar, kamu boleh menambah spasi secara manual di dalam teks, misalnya `println!("IPA            : {}", nilai[2]);`. Atau pakai `{:<15}` yang artinya "cetak dengan lebar 15 karakter, rata kiri": `println!("{:<15}: {}", mapel[2], nilai[2]);`.

**Bonus:**
- Cetak nilai tertinggi dan terendah memakai `.iter().max()` dan `.iter().min()` (dicetak dengan `{:?}`)
- Ganti salah satu nilai menjadi `55`. Apakah `semua_di_atas_60` berubah menjadi `false`? Apakah siswa masih lulus?

<details>
<summary>Lihat contoh jawaban (coba sendiri dulu!)</summary>

```rust
fn main() {
    let siswa = ("Komang Apriana", "X IPA 2");
    let mapel = ["Matematika", "Bahasa Inggris", "IPA", "IPS", "Seni Budaya"];
    let nilai = [85, 78, 92, 70, 88];

    let (nama, kelas) = siswa;

    let total: i32 = nilai.iter().sum();
    let rata_rata = total as f64 / nilai.len() as f64;
    let lulus = rata_rata >= 75.0;
    let semua_di_atas_60 =
        nilai[0] >= 60 && nilai[1] >= 60 && nilai[2] >= 60 && nilai[3] >= 60 && nilai[4] >= 60;
    let ada_nilai_sempurna = nilai.contains(&100);
    let jumlah_tuntas = (nilai[0] >= 75) as i32
        + (nilai[1] >= 75) as i32
        + (nilai[2] >= 75) as i32
        + (nilai[3] >= 75) as i32
        + (nilai[4] >= 75) as i32;

    println!("==============================");
    println!("          RAPOR MINI");
    println!("==============================");
    println!("Nama  : {nama}");
    println!("Kelas : {kelas}");
    println!("------------------------------");
    println!("{:<15}: {}", mapel[0], nilai[0]);
    println!("{:<15}: {}", mapel[1], nilai[1]);
    println!("{:<15}: {}", mapel[2], nilai[2]);
    println!("{:<15}: {}", mapel[3], nilai[3]);
    println!("{:<15}: {}", mapel[4], nilai[4]);
    println!("------------------------------");
    println!("Total          : {total}");
    println!("Rata-rata      : {rata_rata:.2}");
    println!("Mapel tuntas   : {jumlah_tuntas} dari {}", nilai.len());
    println!("------------------------------");
    println!("Lulus?                 {lulus}");
    println!("Semua nilai >= 60?     {semua_di_atas_60}");
    println!("Ada nilai sempurna?    {ada_nilai_sempurna}");
    println!("==============================");
}

#[test]
fn test_total() {
    let nilai = [85, 78, 92, 70, 88];
    let total: i32 = nilai.iter().sum();
    assert_eq!(total, 413);
}

#[test]
fn test_rata_rata_lulus() {
    let nilai = [85, 78, 92, 70, 88];
    let total: i32 = nilai.iter().sum();
    let rata_rata = total as f64 / nilai.len() as f64;
    assert!(rata_rata >= 75.0);
    assert!((rata_rata - 82.6).abs() < 0.000001);
}

#[test]
fn test_ada_nilai_di_bawah_60() {
    let nilai = [85, 55, 92, 70, 88];
    let semua_di_atas_60 =
        nilai[0] >= 60 && nilai[1] >= 60 && nilai[2] >= 60 && nilai[3] >= 60 && nilai[4] >= 60;
    assert!(!semua_di_atas_60);
}

#[test]
fn test_jumlah_tuntas() {
    let nilai = [85, 78, 92, 70, 88];
    let jumlah_tuntas = (nilai[0] >= 75) as i32
        + (nilai[1] >= 75) as i32
        + (nilai[2] >= 75) as i32
        + (nilai[3] >= 75) as i32
        + (nilai[4] >= 75) as i32;
    assert_eq!(jumlah_tuntas, 4);
}
```

Output `cargo test`:
```
running 4 tests
test test_ada_nilai_di_bawah_60 ... ok
test test_jumlah_tuntas ... ok
test test_rata_rata_lulus ... ok
test test_total ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

Perhatikan: di test kita menulis ulang perhitungannya. Ini agak merepotkan. Di Day 6 kamu akan belajar **function**, sehingga perhitungan cukup ditulis sekali lalu dipakai di `main` dan di test.

</details>

---

⬅️ **Sebelumnya: [Day 02: Variable & Number](../D02-Variable-Number/README.md)**

➡️ **Selanjutnya: [Day 04: Constant, Scope & String](../D04-Scope-String/README.md)**
