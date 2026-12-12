# 🦀 Day 05: Control Flow (If & Looping)

> **Target hari ini:** programmu bisa **mengambil keputusan** sendiri (`if`) dan **mengulang pekerjaan** tanpa kamu menulis kode yang sama berkali-kali (`loop`, `while`, `for`). Di akhir hari, kamu bisa membuat FizzBuzz, segitiga bintang, dan program yang bertanya langsung ke pengguna lewat keyboard.
>
> ⏱️ Perkiraan waktu: 3–4 jam. Ini salah satu hari terpenting di seluruh kurikulum. Jangan cuma dibaca: **ketik ulang setiap contoh** dan jalankan dengan `cargo run`.

## Daftar Isi
1. [Apa itu Control Flow?](#1-apa-itu-control-flow)
2. [If Expression](#2-if-expression)
3. [Loop](#3-loop)
4. [While Loop](#4-while-loop)
5. [For Loop](#5-for-loop)
6. [Kapan Pakai loop, while, atau for?](#6-kapan-pakai-loop-while-atau-for)
7. [Bonus: Input dari User](#7-bonus-input-dari-user)
8. [Rangkuman](#8-rangkuman)
9. [Challenge](#9-challenge)

---

## 1. Apa itu Control Flow?

### 🤔 Apa itu?
Sampai Day 4, semua program kita berjalan **lurus**: dari baris paling atas sampai paling bawah, setiap baris dijalankan **tepat satu kali**.

Program sungguhan tidak sesederhana itu. Program perlu:
- **Memilih** jalan: "kalau saldo cukup, proses pembayaran. Kalau tidak, tampilkan pesan gagal."
- **Mengulang** pekerjaan: "kirim email ke **setiap** pelanggan", "tanya password **terus** sampai benar."

**Control flow** (alur kontrol) adalah cara kita mengatur **baris mana yang dijalankan** dan **berapa kali** baris itu dijalankan.

### Analogi 1: Percabangan jalan
Budi naik motor ke kampus. Di sebuah pertigaan, dia berpikir:
```
Kalau hujan    → lewat jalan besar yang ada tempat berteduh
Kalau tidak    → lewat jalan pintas di sawah
```
Budi hanya lewat **satu** jalan, tergantung kondisi cuaca. Inilah **percabangan**. Di Rust, alatnya bernama `if`.

### Analogi 2: Mengulang tugas
Ibu menyuruh Komang menyapu 5 kamar. Langkahnya selalu sama: ambil sapu, sapu lantai, buang sampah. Langkah itu **diulang** 5 kali. Komang tidak butuh 5 lembar instruksi, cukup satu instruksi + "ulangi 5 kali".

Contoh lain: "aduk adonan **sampai** kalis". Kita tidak tahu berapa kali harus mengaduk, yang jelas terus diulang sampai kondisinya tercapai. Inilah **perulangan** (*looping*). Di Rust, alatnya adalah `loop`, `while`, dan `for`.

### Gambaran alurnya
```
 Tanpa control flow     Percabangan (if)            Perulangan (loop)

   langkah 1              cek kondisi                ┌──▶ kerjakan tugas
      │                  /          \                │         │
   langkah 2          true          false            │    sudah selesai?
      │                │              │              │     /        \
   langkah 3        jalan A        jalan B           └─ belum      sudah
                                                                     │
                                                               lanjut ke bawah
```

### Alat-alat hari ini
| Alat | Pertanyaan yang dijawab | Contoh sehari-hari |
|---|---|---|
| `if` | "Jalan yang mana?" | Kalau hujan, bawa payung |
| `loop` | "Ulangi terus, sampai aku bilang berhenti" | Main game terus sampai dipanggil makan |
| `while` | "Ulangi **selama** kondisinya masih benar" | Selama masih lapar, tambah nasi |
| `for` | "Ulangi **untuk setiap** item" atau "ulangi sekian kali" | Untuk setiap piring kotor, cuci piringnya |

### Istilah yang akan sering muncul
| Istilah | Arti sederhana |
|---|---|
| **Kondisi** (*condition*) | Pertanyaan ya/tidak. Hasilnya selalu `bool`: `true` atau `false` (Day 3) |
| **Cabang** (*branch*) | Salah satu jalan yang bisa dipilih di percabangan |
| **Perulangan** / **loop** | Kode yang dijalankan berulang-ulang |
| **Putaran** / **iterasi** | Satu kali isi loop dijalankan dari awal sampai akhir |
| **Body** | Isi di dalam kurung kurawal `{ }` milik `if` atau loop |
| **Counter** | Variabel penghitung, misalnya untuk mencatat "sudah putaran ke berapa" |

### ✍️ Latihan mini
1. Tulis satu contoh **percabangan** dari kegiatanmu hari ini dalam format "Kalau ..., maka ... . Kalau tidak, ... ."
2. Tulis satu contoh **perulangan** dalam format "Ulangi ... sampai ..." atau "Untuk setiap ..., lakukan ...".

---

## 2. If Expression

### 🤔 Apa itu?
`if` artinya **"kalau"**. Kode di dalam `if` hanya dijalankan **kalau kondisinya `true`**.

```rust
fn main() {
    let umur = 20;

    if umur >= 17 {
        println!("Boleh membuat KTP");
    }

    println!("Program selesai");
}
```
Output:
```
Boleh membuat KTP
Program selesai
```
Sekarang ubah `umur` menjadi `15`, lalu jalankan lagi. Output:
```
Program selesai
```
Baris `Boleh membuat KTP` dilewati karena `15 >= 17` hasilnya `false`. Baris `Program selesai` tetap jalan karena letaknya **di luar** `if`.

### Membedah kodenya
| Kode | Arti |
|---|---|
| `if` | Kata kunci "kalau" |
| `umur >= 17` | **Kondisi**. Hasilnya harus `bool` (`true`/`false`) |
| `{ ... }` | **Blok** (Day 4) yang dijalankan hanya kalau kondisinya `true` |

### `if` + `else`: dua pilihan
`else` artinya **"kalau tidak"**. Bagian ini dijalankan saat kondisinya `false`.

```rust
fn main() {
    let uang = 10_000;
    let harga_bakso = 15_000;

    if uang >= harga_bakso {
        println!("Komang beli bakso 🍜");
    } else {
        println!("Uang kurang, Komang makan di rumah saja");
    }
}
```
Output:
```
Uang kurang, Komang makan di rumah saja
```
Dengan `if` + `else`, **tepat satu** cabang yang dijalankan. Tidak mungkin dua-duanya, dan tidak mungkin tidak ada sama sekali.

### `else if`: banyak pilihan
Kalau pilihannya lebih dari dua, sambung dengan `else if` (artinya "kalau tidak, cek lagi apakah ...").

Contoh: mengubah nilai angka menjadi nilai huruf.
```rust
fn main() {
    let nilai = 78;

    if nilai >= 85 {
        println!("Nilai huruf: A");
    } else if nilai >= 70 {
        println!("Nilai huruf: B");
    } else if nilai >= 55 {
        println!("Nilai huruf: C");
    } else if nilai >= 40 {
        println!("Nilai huruf: D");
    } else {
        println!("Nilai huruf: E");
    }
}
```
Output:
```
Nilai huruf: B
```

Cara Rust mengecek untuk `nilai = 78`:
| Urutan | Kondisi | Hasil | Tindakan |
|---|---|---|---|
| 1 | `78 >= 85` | `false` | Lanjut cek berikutnya |
| 2 | `78 >= 70` | `true` | Cetak `B`, **lalu berhenti mengecek** |
| 3 | `78 >= 55` | *(tidak dicek)* | Dilewati |
| 4 | `78 >= 40` | *(tidak dicek)* | Dilewati |

Aturannya:
- Kondisi dicek **dari atas ke bawah**
- Begitu ada yang `true`, cabang itu dijalankan, **sisanya dilewati**
- `else` di paling bawah adalah "kalau semua kondisi di atas salah". `else` boleh tidak ditulis

> 💡 **Urutan itu penting!** Coba tukar urutannya menjadi `if nilai >= 40 { D } else if nilai >= 85 { A } ...`. Nilai `95` akan mendapat **D**, karena `95 >= 40` sudah `true` duluan. Rust tidak menganggap ini error, karena kodenya sah. Ini **bug**. Biasakan menulis kondisi dari yang **paling ketat** (angka terbesar) ke yang paling longgar.

### Kondisi harus `bool`
Di beberapa bahasa lain, `if 5` dianggap "benar". Rust **tidak** mengizinkan itu. Kondisi harus benar-benar bernilai `bool`.

```rust
fn main() {
    let angka = 5;
    if angka {
        println!("ada angka");
    }
}
```
Error:
```
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if angka {
  |        ^^^^^ expected `bool`, found integer
```
Artinya: "Aku butuh `bool`, tapi yang kamu beri adalah integer (bilangan bulat)." Perbaikannya, tulis pertanyaan yang jelas:
```rust
fn main() {
    let angka = 5;
    if angka != 0 {
        println!("angka bukan nol");
    }
}
```

Kesalahan yang mirip: memakai `=` (mengisi nilai) padahal maksudnya `==` (membandingkan).
```
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if umur = 17 {
  |        ^^^^^^^^^ expected `bool`, found `()`
  |
help: you might have meant to compare for equality
  |
3 |     if umur == 17 {
  |              +
```
Perhatikan baris `help:`. Rust bahkan menebak maksudmu dan memberi saran perbaikannya.

### Tanpa kurung biasa, tapi kurung kurawal wajib
Di bahasa lain seperti JavaScript atau Java, kondisi ditulis dalam kurung: `if (umur >= 17)`. Di Rust, kurung itu **tidak perlu**. Kalau tetap ditulis, programnya jalan, tapi Rust memberi **warning** (peringatan):
```
warning: unnecessary parentheses around `if` condition
 --> src/main.rs:3:8
  |
3 |     if (umur >= 17) {
  |        ^          ^
  |
help: remove these parentheses
```

Sebaliknya, **kurung kurawal `{ }` wajib ditulis**, walaupun isinya hanya satu baris:
```
error: expected `{`, found `println`
 --> src/main.rs:3:19
  |
3 |     if umur >= 17 println!("boleh");
  |                   ^^^^^^^ expected `{`
```

| ✅ Benar di Rust | ❌ Salah / tidak perlu |
|---|---|
| `if umur >= 17 { ... }` | `if (umur >= 17) { ... }` (warning) |
| `if umur >= 17 { println!("boleh"); }` | `if umur >= 17 println!("boleh");` (error) |
| `} else if nilai >= 60 {` | `} else nilai >= 60 {` (error) |

### Kondisi gabungan: `&&` dan `||`
Di Day 3 kamu sudah belajar operator logika. Sekarang kita pakai di `if`.

| Operator | Arti | `true` kalau ... |
|---|---|---|
| `&&` | **dan** | **semua** kondisi benar |
| `\|\|` | **atau** | **minimal satu** kondisi benar |
| `!` | **bukan** | kondisinya salah |

Contoh `||`: hari libur.
```rust
fn main() {
    let hari = "Minggu";

    if hari == "Sabtu" || hari == "Minggu" {
        println!("Libur! Budi main ke pantai 🏖️");
    } else {
        println!("Budi berangkat kerja");
    }
}
```
Output:
```
Libur! Budi main ke pantai 🏖️
```

### Nested if vs `&&`
**Nested if** artinya `if` di dalam `if` (bersarang). Contoh: syarat naik roller coaster adalah tinggi minimal 140 cm **dan** umur minimal 12 tahun.

Cara nested:
```rust
fn main() {
    let tinggi = 150;
    let umur = 13;

    if tinggi >= 140 {
        if umur >= 12 {
            println!("Boleh naik roller coaster 🎢");
        }
    }
}
```
Kode ini jalan, tapi `cargo clippy` akan memberi saran:
```
warning: this `if` statement can be collapsed
help: collapse nested if block
  |
5 ~     if tinggi >= 140
6 ~         && umur >= 12 {
```
Artinya, dua `if` itu bisa digabung dengan `&&`, sehingga lebih pendek dan mudah dibaca:
```rust
fn main() {
    let tinggi = 150;
    let umur = 13;

    if tinggi >= 140 && umur >= 12 {
        println!("Boleh naik roller coaster 🎢");
    }
}
```

Lalu kapan nested if **pantas** dipakai? Saat setiap kondisi butuh **pesan yang berbeda**:
```rust
fn main() {
    let tinggi = 150;
    let umur = 10;

    if tinggi >= 140 {
        if umur >= 12 {
            println!("Boleh naik roller coaster 🎢");
        } else {
            println!("Tinggimu cukup, tapi umurmu belum 12 tahun");
        }
    } else {
        println!("Maaf, tinggimu belum 140 cm");
    }
}
```
Output:
```
Tinggimu cukup, tapi umurmu belum 12 tahun
```

> 💡 Usahakan nested if **maksimal 2 tingkat**. Lebih dari itu, kode jadi seperti tangga yang menjorok ke kanan dan sulit dibaca.

### `if` sebagai expression (menghasilkan nilai)
Ingat Day 4: **blok adalah expression**, dan baris terakhir **tanpa titik koma** menjadi nilainya. Karena `if` memakai blok, `if` juga bisa **menghasilkan nilai** yang langsung disimpan ke variabel.

```rust
fn main() {
    let nilai = 80;

    let status = if nilai >= 75 { "lulus" } else { "remedial" };

    println!("Status Komang: {status}");
}
```
Output:
```
Status Komang: lulus
```
Bacanya: "`status` berisi `"lulus"` kalau nilai >= 75, kalau tidak berisi `"remedial"`."

> 💡 `{status}` di dalam `println!` artinya "cetak isi variabel `status` di sini". Sama dengan `println!("Status Komang: {}", status);`, hanya lebih pendek.

Bandingkan dengan cara panjang (tanpa if expression):
```rust
fn main() {
    let nilai = 80;
    let status;

    if nilai >= 75 {
        status = "lulus";
    } else {
        status = "remedial";
    }

    println!("Status Komang: {status}");
}
```
Hasilnya sama, tapi versi if expression lebih ringkas. Bahkan `cargo clippy` akan menegur versi panjang ini dengan pesan `unneeded late initialization` dan menyarankan versi if expression. Bahasa lain punya operator `kondisi ? a : b` (disebut *ternary*). Rust tidak punya, karena `if` sudah bisa melakukannya.

If expression juga bisa memakai `else if`:
```rust
fn main() {
    let nilai = 62;

    let huruf = if nilai >= 85 {
        'A'
    } else if nilai >= 70 {
        'B'
    } else if nilai >= 55 {
        'C'
    } else if nilai >= 40 {
        'D'
    } else {
        'E'
    };

    println!("Nilai {nilai} = {huruf}");
}
```
Output:
```
Nilai 62 = C
```

### 4 aturan if expression
| No | Aturan | Kalau dilanggar |
|---|---|---|
| 1 | Nilai di dalam cabang **tanpa** `;` | Cabang menghasilkan `()` (nilai kosong), bukan nilaimu |
| 2 | Setelah `}` paling akhir **pakai** `;` (karena ini perintah `let`) | `expected ;` |
| 3 | **Wajib** ada `else` | Error: `if` may be missing an `else` clause |
| 4 | Semua cabang harus menghasilkan **tipe yang sama** | Error: `if` and `else` have incompatible types |

Contoh pelanggaran aturan 3 (tidak ada `else`):
```rust
fn main() {
    let nilai = 80;
    let status = if nilai >= 75 { "lulus" };
    println!("{status}");
}
```
```
error[E0317]: `if` may be missing an `else` clause
 --> src/main.rs:3:18
  |
3 |     let status = if nilai >= 75 { "lulus" };
  |                  ^^^^^^^^^^^^^^^^^-------^^
  |                  |                |
  |                  |                found here
  |                  expected `&str`, found `()`
  |
  = note: `if` expressions without `else` evaluate to `()`
```
Masuk akal: kalau nilainya 60, `status` mau diisi apa? Rust tidak mau menebak, jadi kamu wajib menulis `else`.

Contoh pelanggaran aturan 4 (tipe berbeda):
```rust
fn main() {
    let nilai = 80;
    let status = if nilai >= 75 { "lulus" } else { 0 };
    println!("{status}");
}
```
```
error[E0308]: `if` and `else` have incompatible types
 --> src/main.rs:3:52
  |
3 |     let status = if nilai >= 75 { "lulus" } else { 0 };
  |                                   -------          ^ expected `&str`, found integer
  |                                   |
  |                                   expected because of this
```
Variabel di Rust hanya punya **satu tipe** (Day 2). Jadi `status` tidak bisa "kadang teks, kadang angka". Bahkan `10` dan `2.5` pun tidak boleh dicampur, karena integer dan float adalah tipe berbeda.

### Pola umum yang sering dipakai
**1. Genap atau ganjil**, memakai sisa bagi `%` (Day 2):
```rust
fn main() {
    let angka = 7;
    let jenis = if angka % 2 == 0 { "genap" } else { "ganjil" };
    println!("{angka} adalah bilangan {jenis}");
}
```
Output:
```
7 adalah bilangan ganjil
```

**2. Kategori umur:**
```rust
fn main() {
    let umur = 16;

    let kategori = if umur < 5 {
        "balita"
    } else if umur < 12 {
        "anak-anak"
    } else if umur < 18 {
        "remaja"
    } else if umur < 60 {
        "dewasa"
    } else {
        "lansia"
    };

    println!("Umur {umur} tahun termasuk {kategori}");
}
```
Output:
```
Umur 16 tahun termasuk remaja
```

**3. Mencari yang terbesar dari dua angka:**
```rust
fn main() {
    let a = 42;
    let b = 17;
    let terbesar = if a > b { a } else { b };
    println!("Yang terbesar: {terbesar}");
}
```
Output:
```
Yang terbesar: 42
```

### Mengetes if dengan unit test
Ingat Day 1: unit test mengecek apakah hasilnya sesuai harapan. Kita bisa mengetes if expression:
```rust
#[test]
fn test_genap() {
    let angka = 10;
    let jenis = if angka % 2 == 0 { "genap" } else { "ganjil" };
    assert_eq!(jenis, "genap");
}

#[test]
fn test_nilai_huruf() {
    let nilai = 90;
    let huruf = if nilai >= 85 { 'A' } else { 'B' };
    assert_eq!(huruf, 'A');
}
```
Jalankan dengan `cargo test`. Untuk sekarang test-nya masih menyalin kode yang sama. Di Day 6 kamu akan memasukkan kode itu ke dalam **function**, sehingga test cukup memanggilnya.

> 💡 **Intip masa depan:** Rust juga punya `match`, cara yang lebih rapi untuk membandingkan satu nilai dengan banyak kemungkinan. Kita bahas di Day 8.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `if angka { }` (angka adalah integer) | `expected bool, found integer` | Tulis kondisi yang jelas: `if angka != 0 { }` |
| `if umur = 17 { }` | `expected bool, found ()` | Untuk membandingkan, pakai `==` |
| `if umur >= 17 println!("boleh");` | `expected {, found println` | Kurung kurawal wajib: `if umur >= 17 { println!("boleh"); }` |
| `} else nilai >= 60 {` | `expected {, found nilai` | Pakai `else if`: `} else if nilai >= 60 {` |
| `let s = if a { "x" };` | `if may be missing an else clause` | Tambahkan `else { ... }` |
| `if a { "lulus" } else { 0 }` | `if and else have incompatible types` | Samakan tipe semua cabang |
| `if a { "genap"; } else { "ganjil"; }` | `() doesn't implement std::fmt::Display` (saat dicetak) | Hapus `;` di dalam cabang |
| Urutan `else if` dari yang paling longgar | Tidak ada error, tapi hasilnya salah (bug) | Urutkan dari kondisi paling ketat |

### ✍️ Latihan mini
1. Buat variabel `suhu`. Cetak `"Panas 🔥"` kalau di atas 30, `"Sejuk 🌤️"` kalau 20 sampai 30, dan `"Dingin 🥶"` kalau di bawah 20. Coba dengan suhu `35`, `25`, dan `10`.
2. Toko online memberi **gratis ongkir** kalau belanja minimal Rp100.000. Kalau kurang, ongkirnya Rp15.000. Pakai **if expression** untuk menghitung `ongkir`, lalu cetak total bayarnya. Coba dengan belanja `120_000` dan `80_000`.
3. **Tahun kabisat**: tahun yang habis dibagi 4, **kecuali** yang habis dibagi 100, **tapi** tetap kabisat kalau habis dibagi 400. Tulis kondisinya dengan `&&` dan `||`, lalu cek tahun `2024` (kabisat), `1900` (bukan), `2000` (kabisat), dan `2026` (bukan).
4. Buat satu unit test untuk latihan nomor 2, misalnya memastikan belanja `120_000` menghasilkan ongkir `0`.

---

## 3. Loop

### 🤔 Apa itu?
`loop` artinya **"ulangi terus, selamanya"**, sampai kamu menyuruhnya berhenti dengan `break`.

Analogi: lagu yang diputar dengan mode **repeat one**. Lagunya akan terus diulang sampai kamu menekan tombol stop.

```rust
fn main() {
    loop {
        println!("Halo lagi!");
    }
}
```
Output:
```
Halo lagi!
Halo lagi!
Halo lagi!
Halo lagi!
... (tidak pernah berhenti)
```
Ini disebut **infinite loop** (perulangan tanpa akhir). Untuk menghentikan program yang sedang berjalan, tekan **`Ctrl+C`** di terminal (di macOS juga `Ctrl`, bukan `Cmd`).

> 💡 Jangan takut kena infinite loop. Komputermu tidak rusak. Cukup tekan `Ctrl+C`, perbaiki kodenya, lalu jalankan lagi.

### `break`: berhenti
`break` artinya **"keluar dari loop sekarang juga"**. Biasanya `break` ditaruh di dalam `if`, supaya loop berhenti saat kondisi tertentu tercapai.

Pola paling dasar adalah **counter** (penghitung):
```rust
fn main() {
    let mut hitung = 0;

    loop {
        hitung += 1;
        println!("Putaran ke-{hitung}");

        if hitung == 5 {
            break;
        }
    }

    println!("Selesai setelah {hitung} putaran");
}
```
Output:
```
Putaran ke-1
Putaran ke-2
Putaran ke-3
Putaran ke-4
Putaran ke-5
Selesai setelah 5 putaran
```

Mari kita lacak (*trace*) apa yang terjadi di setiap putaran:
| Putaran | `hitung` setelah `+= 1` | `hitung == 5`? | Tindakan |
|---|---|---|---|
| 1 | 1 | `false` | Lanjut ke putaran berikutnya |
| 2 | 2 | `false` | Lanjut |
| 3 | 3 | `false` | Lanjut |
| 4 | 4 | `false` | Lanjut |
| 5 | 5 | `true` | `break`, keluar dari loop |

Hal penting tentang counter:
- Counter **harus `mut`**, karena nilainya berubah setiap putaran
- Counter dibuat **di luar** loop. Kalau dibuat di dalam, nilainya akan kembali ke `0` di setiap putaran (ingat scope di Day 4)

> 💡 **Cara melacak loop:** buat tabel seperti di atas di kertas. Ini cara terbaik untuk memahami loop, dan juga cara terbaik mencari bug di loop.

### `continue`: lewati sisa putaran ini
`continue` artinya **"lewati sisa kode di putaran ini, langsung lanjut ke putaran berikutnya"**.

Analogi: saat memutar playlist, `continue` itu seperti tombol **skip** (lewati lagu ini, lanjut lagu berikutnya), sedangkan `break` seperti tombol **stop** (matikan musiknya).

Contoh: cetak angka 1 sampai 10, tapi lewati kelipatan 3.
```rust
fn main() {
    let mut angka = 0;

    loop {
        angka += 1;

        if angka > 10 {
            break;
        }
        if angka % 3 == 0 {
            continue;
        }

        print!("{angka} ");
    }
    println!();
}
```
Output:
```
1 2 4 5 7 8 10 
```
Angka 3, 6, dan 9 dilewati karena `continue` membuat `print!` tidak sempat dijalankan.

> ⚠️ **Jebakan `continue`:** taruh perubahan counter (`angka += 1`) **sebelum** `continue`. Kalau ditaruh sesudahnya, saat `angka` bernilai 3, `continue` membuat `angka += 1` tidak pernah dijalankan lagi. `angka` terjebak di 3 selamanya, dan programmu menjadi infinite loop.
> ```
> loop {
>     if angka % 3 == 0 {
>         continue;      // angka = 3, langsung balik ke atas...
>     }
>     angka += 1;        // ...baris ini tidak pernah tercapai lagi
> }
> ```

### `break` dengan nilai
Ingat, di Rust banyak hal adalah **expression** (menghasilkan nilai). `loop` juga! Tulis nilainya setelah `break`, dan nilai itu menjadi hasil dari seluruh loop.

Contoh: Budi menabung Rp15.000 setiap hari. Berapa hari sampai tabungannya mencapai Rp100.000?
```rust
fn main() {
    let target = 100_000;
    let mut tabungan = 0;
    let mut hari = 0;

    let hari_dibutuhkan = loop {
        hari += 1;
        tabungan += 15_000;

        if tabungan >= target {
            break hari;
        }
    };

    println!("Budi butuh {hari_dibutuhkan} hari, tabungannya Rp{tabungan}");
}
```
Output:
```
Budi butuh 7 hari, tabungannya Rp105000
```
Perhatikan:
- `break hari;` artinya "berhenti, dan hasil loop ini adalah nilai `hari`"
- Ada `;` setelah `}` penutup loop, karena seluruhnya adalah perintah `let`

Contoh lain: mencari pangkat 2 pertama yang lebih dari 100.
```rust
fn main() {
    let mut n = 1;

    let hasil = loop {
        n *= 2;
        if n > 100 {
            break n;
        }
    };

    println!("Pangkat 2 pertama yang lebih dari 100: {hasil}");
}
```
Output:
```
Pangkat 2 pertama yang lebih dari 100: 128
```

> 💡 Hanya `loop` yang bisa `break` dengan nilai. `while` dan `for` tidak bisa (nanti kita lihat errornya di bagian 4).

### Loop bersarang dan label
Loop bisa diletakkan **di dalam** loop lain. Ini disebut **nested loop** (loop bersarang). Masalahnya: `break` biasa hanya menghentikan loop **yang paling dalam**.

Kalau ingin keluar dari loop luar sekaligus, beri loop luar sebuah **label**. Label ditulis dengan tanda kutip satu, nama, lalu titik dua: `'luar:`.

Analogi: kamu ada di dalam ruangan, di dalam gedung. `break` biasa = keluar dari **ruangan**. `break 'luar` = keluar dari **gedung**.

```rust
fn main() {
    let mut baris = 0;

    'luar: loop {
        baris += 1;
        let mut kolom = 0;

        loop {
            kolom += 1;
            println!("baris {baris}, kolom {kolom}");

            if baris == 2 && kolom == 2 {
                break 'luar; // keluar dari DUA loop sekaligus
            }
            if kolom == 3 {
                break; // keluar dari loop dalam saja
            }
        }
    }

    println!("Selesai");
}
```
Output:
```
baris 1, kolom 1
baris 1, kolom 2
baris 1, kolom 3
baris 2, kolom 1
baris 2, kolom 2
Selesai
```
Di baris 1, `break` biasa (saat kolom 3) hanya keluar dari loop dalam, lalu loop luar lanjut ke baris 2. Di baris 2 kolom 2, `break 'luar` langsung keluar dari keduanya.

Aturan label:
- Diawali tanda kutip satu: `'luar`, `'cari`, `'baris`
- Bisa dipakai di `loop`, `while`, dan `for`
- `continue 'luar;` juga bisa, artinya "lanjut ke putaran berikutnya dari loop luar"
- Kalau labelnya tidak pernah dipakai, Rust memberi warning `unused label`

### Meniru "do-while"
Beberapa bahasa lain punya **do-while**: kerjakan dulu, **baru** cek kondisinya. Akibatnya isi loop **pasti jalan minimal sekali**. Rust tidak punya do-while, tapi kita bisa menirunya dengan `loop` + `break` di **akhir**:
```rust
fn main() {
    let mut x = 10;

    loop {
        println!("x = {x}");
        x += 1;

        if x >= 5 {
            break; // kondisi dicek di AKHIR
        }
    }
}
```
Output:
```
x = 10
```
Walaupun `x` sejak awal sudah lebih dari 5, isi loop tetap jalan **satu kali**. Pola ini berguna untuk menu: tampilkan menu dulu, baru tanya user mau keluar atau tidak.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / gejala | Perbaikan |
|---|---|---|
| `loop` tanpa `break` | Program tidak pernah berhenti | Tekan `Ctrl+C`, lalu tambahkan `if ... { break; }` |
| `continue` sebelum counter naik | Program tidak pernah berhenti | Pindahkan `hitung += 1` ke atas, sebelum `continue` |
| `let hitung = 0;` lalu `hitung += 1` di loop | `cannot assign twice to immutable variable` | `let mut hitung = 0;` |
| `break;` di dalam `if` tapi di luar loop | `break outside of a loop or labeled block` | `break` hanya boleh di dalam loop |
| `break 'luar;` tanpa label `'luar:` | `use of undeclared label 'luar` | Tulis label di depan loop: `'luar: loop {` |
| `let x = loop { ... }` tanpa `;` di akhir | `expected ;, found println` | Tambahkan `;` setelah `}` penutup loop |

### ✍️ Latihan mini
1. Buat **hitung mundur roket** dari 10 sampai 1 memakai `loop` dan `break`, lalu cetak `"🚀 Meluncur!"`.
2. Pakai `break` dengan nilai untuk mencari bilangan pertama yang **lebih dari 1000** dan **habis dibagi 37**. (Cek jawabanmu: hasilnya `1036`.)
3. Mulai dari `let mut n = 1000;`. Bagi `n` dengan 2 terus-menerus (`n /= 2`) sampai `n` menjadi 0. Berapa kali pembagian yang terjadi? Gunakan counter.
4. Ubah contoh `continue` di atas supaya yang dilewati adalah **bilangan genap**.

---

## 4. While Loop

### 🤔 Apa itu?
`while` artinya **"selama"**. Loop ini terus mengulang **selama kondisinya `true`**, dan berhenti sendiri saat kondisinya menjadi `false`.

Analogi: "**Selama** masih ada piring kotor, cuci satu piring." Kamu mengecek tumpukan piring **sebelum** mencuci. Kalau sejak awal tidak ada piring kotor, kamu tidak mencuci sama sekali.

```rust
fn main() {
    let mut detik = 5;

    while detik > 0 {
        println!("{detik}...");
        detik -= 1;
    }

    println!("🚀 Meluncur!");
}
```
Output:
```
5...
4...
3...
2...
1...
🚀 Meluncur!
```

Lacak setiap putarannya:
| Cek ke- | `detik` | `detik > 0`? | Tindakan |
|---|---|---|---|
| 1 | 5 | `true` | Cetak `5...`, detik jadi 4 |
| 2 | 4 | `true` | Cetak `4...`, detik jadi 3 |
| 3 | 3 | `true` | Cetak `3...`, detik jadi 2 |
| 4 | 2 | `true` | Cetak `2...`, detik jadi 1 |
| 5 | 1 | `true` | Cetak `1...`, detik jadi 0 |
| 6 | 0 | `false` | Keluar dari loop |

Perhatikan: kondisinya dicek **6 kali**, tapi isinya hanya jalan **5 kali**. Pengecekan terakhir yang menghentikan loop.

Sekarang ubah `let mut detik = 5;` menjadi `let mut detik = 0;`. Output:
```
🚀 Meluncur!
```
Isi loop **tidak jalan sama sekali**, karena kondisi `0 > 0` sudah `false` sejak pengecekan pertama.

### `while` = `loop` + `if` + `break`
Sebenarnya `while` adalah bentuk singkat dari pola yang sudah kamu kenal. Dua kode ini sama persis hasilnya:

```rust
fn main() {
    // Versi while
    let mut a = 1;
    while a <= 3 {
        println!("while: {a}");
        a += 1;
    }

    // Versi loop
    let mut b = 1;
    loop {
        if b > 3 {
            break;
        }
        println!("loop: {b}");
        b += 1;
    }
}
```
Output:
```
while: 1
while: 2
while: 3
loop: 1
loop: 2
loop: 3
```
Perhatikan: kondisi `while` adalah **kapan terus jalan** (`a <= 3`), sedangkan kondisi `break` adalah **kapan berhenti** (`b > 3`). Keduanya saling berlawanan.

### `while` vs `loop`
| | `loop` | `while` |
|---|---|---|
| Kondisi berhenti | Ditulis sendiri dengan `if` + `break` | Ditulis di awal: `while kondisi` |
| Kapan dicek | Bebas (awal, tengah, atau akhir) | Selalu di **awal** setiap putaran |
| Minimal jalan | Tergantung letak `break` (bisa pasti 1 kali) | Bisa **0 kali** |
| `break` dengan nilai | ✅ Bisa | ❌ Tidak bisa |
| Cocok untuk | Menu, "ulangi sampai berhasil", berhenti di tengah | "Selama kondisi ini benar, terus kerjakan" |

Kalau mencoba `break` dengan nilai di `while`:
```
error[E0571]: `break` with value from a `while` loop
 --> src/main.rs:5:9
  |
3 |     let x = while i < 5 {
  |             ----------- you can't `break` with a value in a `while` loop
4 |         i += 1;
5 |         break i;
  |         ^^^^^^^ can only break with a value inside `loop` or breakable block
```

### Contoh: kondisi yang bukan sekadar counter
`while` paling cocok saat kita **tidak tahu** berapa kali harus mengulang. Contoh: uang saku Budi Rp50.000, setiap hari dia jajan Rp7.000. Berapa hari uangnya cukup?
```rust
fn main() {
    let mut uang = 50_000;
    let jajan = 7_000;
    let mut hari = 0;

    while uang >= jajan {
        uang -= jajan;
        hari += 1;
    }

    println!("Budi bisa jajan {hari} hari, sisa uang Rp{uang}");
}
```
Output:
```
Budi bisa jajan 7 hari, sisa uang Rp1000
```
Bacanya hampir seperti kalimat biasa: "selama uang masih cukup untuk jajan, kurangi uang dan tambah hari."

### Jebakan: infinite while
Kesalahan paling sering: **lupa mengubah variabel** yang dipakai di kondisi.
```rust
fn main() {
    let mut i = 1;
    while i <= 5 {
        println!("{i}");
        // lupa menulis: i += 1;
    }
}
```
Output:
```
1
1
1
... (selamanya, tekan Ctrl+C)
```
Karena `i` tidak pernah berubah, `i <= 5` selalu `true`. Untungnya, Rust memberi petunjuk lewat warning:
```
warning: variable does not need to be mutable
 --> src/main.rs:2:9
  |
2 |     let mut i = 1;
  |         ----^
  |         |
  |         help: remove this `mut`
```
"Variabel ini tidak perlu `mut`" artinya **kamu tidak pernah mengubahnya**. Di dalam `while`, warning ini sering menjadi tanda ada yang lupa ditulis. `cargo clippy` bahkan lebih tegas, ia menolak kode ini dengan error:
```
error: variables in the condition are not mutated in the loop body
 --> src/main.rs:3:11
  |
3 |     while i <= 5 {
  |           ^^^^^^
  |
  = note: this may lead to an infinite or to a never running loop
```

> 💡 Sebelum menjalankan `while`, tanyakan pada dirimu: **"Apa yang membuat kondisi ini suatu saat menjadi `false`?"** Kalau tidak bisa menjawab, kemungkinan besar itu infinite loop.

### Mengulang isi array dengan index
Ingat Day 3: isi array diakses dengan **index** (nomor urut) yang dimulai dari **0**, dan `.len()` memberi jumlah isinya. Dengan `while`, kita bisa mengunjungi setiap isi array satu per satu.
```rust
fn main() {
    let buah = ["apel", "jeruk", "mangga"];
    let mut i = 0;

    while i < buah.len() {
        println!("Index {i}: {}", buah[i]);
        i += 1;
    }
}
```
Output:
```
Index 0: apel
Index 1: jeruk
Index 2: mangga
```
Array berisi 3 item, index-nya `0`, `1`, `2`. Jadi kondisinya `i < 3`, **bukan** `i <= 3`.

Kalau salah menulis `<=`:
```rust
fn main() {
    let nilai = [80, 75, 90];
    let mut i = 0;
    while i <= nilai.len() {
        println!("{}", nilai[i]);
        i += 1;
    }
}
```
Output:
```
80
75
90

thread 'main' (12345) panicked at src/main.rs:5:24:
index out of bounds: the len is 3 but the index is 3
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
Program sempat mencetak 3 nilai, lalu **crash** (berhenti paksa, Rust menyebutnya *panic*) saat mencoba mengambil `nilai[3]` yang tidak ada. Angka di dalam kurung setelah `'main'` bisa berbeda di komputermu.

Contoh berguna: menghitung total dan rata-rata nilai.
```rust
fn main() {
    let nilai = [80, 75, 90, 65];
    let mut total = 0;
    let mut i = 0;

    while i < nilai.len() {
        total += nilai[i];
        i += 1;
    }

    let rata_rata = total as f64 / nilai.len() as f64;
    println!("Total: {total}");
    println!("Rata-rata: {rata_rata}");
}
```
Output:
```
Total: 310
Rata-rata: 77.5
```
`as f64` (Day 2) dipakai supaya pembagiannya menghasilkan angka desimal.

> 💡 Cara ini berhasil, tapi ada cara yang **lebih aman dan lebih pendek** untuk mengulang array: `for`. Kita bahas di bagian berikutnya.

### Mengetes hasil loop
Kamu bisa menaruh loop di dalam unit test, lalu mengecek hasil akhirnya:
```rust
#[test]
fn test_jumlah_1_sampai_100() {
    let mut total = 0;
    let mut i = 1;
    while i <= 100 {
        total += i;
        i += 1;
    }
    assert_eq!(total, 5050);
}
```

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / gejala | Perbaikan |
|---|---|---|
| Lupa `i += 1` di dalam `while` | Program tidak pernah berhenti + warning `variable does not need to be mutable` | Tambahkan perubahan variabel di dalam loop |
| `while i <= arr.len()` | `index out of bounds: the len is 3 but the index is 3` | Pakai `<`: `while i < arr.len()` |
| Arah perubahan salah (`i -= 1` padahal kondisinya `i <= 5`) | Program (hampir) tidak pernah berhenti | Pastikan perubahan **mendekatkan** kondisi ke `false` |
| `let x = while ... { break nilai; }` | `break with value from a while loop` | Pakai `loop` kalau butuh `break` dengan nilai |
| `let i = 0;` lalu `i += 1` | `cannot assign twice to immutable variable` | `let mut i = 0;` |

### ✍️ Latihan mini
1. Cetak semua bilangan genap dari 2 sampai 20 memakai `while`.
2. Hitung `1 + 2 + 3 + ... + 100` memakai `while`, lalu salin test `test_jumlah_1_sampai_100` di atas dan pastikan lulus.
3. Diberi `let suhu = [28, 31, 27, 35, 30];`. Pakai `while` dan index untuk mencari **suhu tertinggi**. (Petunjuk: simpan `tertinggi = suhu[0]`, lalu bandingkan dengan isi lainnya memakai `if`.)
4. Sengaja buat infinite while, jalankan, lalu hentikan dengan `Ctrl+C`. Perhatikan warning yang muncul saat compile.

---

## 5. For Loop

### 🤔 Apa itu?
`for` artinya **"untuk setiap"**. Loop ini mengambil item dari sebuah kumpulan **satu per satu**, dan berhenti sendiri saat itemnya habis.

Analogi: guru yang mengabsen murid. "**Untuk setiap** nama di daftar absen, panggil namanya." Guru tidak perlu menghitung "sekarang murid ke berapa" atau mengecek "apakah daftarnya sudah habis". Begitu nama terakhir dipanggil, absen selesai.

```rust
fn main() {
    let murid = ["Komang", "Budi", "Sari"];

    for nama in murid {
        println!("Hadir: {nama}");
    }
}
```
Output:
```
Hadir: Komang
Hadir: Budi
Hadir: Sari
```

### Membedah kodenya
| Kode | Arti |
|---|---|
| `for` | Kata kunci "untuk setiap" |
| `nama` | Variabel baru yang berisi **item saat ini**. Namanya bebas kamu tentukan |
| `in` | "di dalam" |
| `murid` | Kumpulan yang diulang (array, range, dan lain-lain) |
| `{ ... }` | Dijalankan sekali untuk setiap item |

Di putaran pertama `nama` berisi `"Komang"`, putaran kedua `"Budi"`, putaran ketiga `"Sari"`. Tidak ada counter, tidak ada `i += 1`, tidak ada kemungkinan lupa.

### Range: `1..5` vs `1..=5`
**Range** adalah deretan angka berurutan. Ini cara paling umum untuk "ulangi sekian kali".

```rust
fn main() {
    for i in 1..5 {
        print!("{i} ");
    }
    println!();

    for i in 1..=5 {
        print!("{i} ");
    }
    println!();
}
```
Output:
```
1 2 3 4 
1 2 3 4 5 
```

| Range | Bacanya | Isinya |
|---|---|---|
| `1..5` | dari 1 **sampai sebelum** 5 | 1 2 3 4 |
| `1..=5` | dari 1 **sampai dengan** 5 | 1 2 3 4 5 |
| `0..3` | dari 0 sampai sebelum 3 | 0 1 2 (tepat 3 angka) |
| `'a'..='e'` | huruf a sampai e | a b c d e |

> 💡 Cara mengingat: tanda `=` di `..=` artinya angka terakhir **ikut**. `0..n` selalu berisi tepat `n` angka, jadi sangat cocok untuk "ulangi n kali".

Kalau kamu tidak butuh angkanya, cukup ulangi sekian kali, pakai garis bawah `_` sebagai nama variabel:
```rust
fn main() {
    for _ in 0..3 {
        println!("Hip hip hore! 🎉");
    }
}
```
Output:
```
Hip hip hore! 🎉
Hip hip hore! 🎉
Hip hip hore! 🎉
```
Kalau kamu menulis `for i in 0..3` tapi `i` tidak pernah dipakai, Rust memberi warning `unused variable: i` dan menyarankan memakai `_`.

Batas range juga boleh berupa variabel:
```rust
fn main() {
    let jumlah_tamu = 4;

    for nomor in 1..=jumlah_tamu {
        println!("Tamu nomor {nomor} silakan masuk");
    }
}
```
Output:
```
Tamu nomor 1 silakan masuk
Tamu nomor 2 silakan masuk
Tamu nomor 3 silakan masuk
Tamu nomor 4 silakan masuk
```

### `.rev()`: mundur
Range seperti `5..1` **bukan** hitungan mundur. Isinya **kosong**, karena 5 sudah lebih besar dari 1, jadi loop tidak jalan sama sekali. Untuk mundur, pakai `.rev()` (singkatan *reverse*, membalik urutan):
```rust
fn main() {
    for i in (1..=5).rev() {
        print!("{i} ");
    }
    println!("🚀");
}
```
Output:
```
5 4 3 2 1 🚀
```
Range harus diberi **kurung** sebelum memanggil `.rev()`. Kalau lupa:
```
error[E0689]: can't call method `rev` on type `{integer}`
 --> src/main.rs:2:20
  |
2 |     for i in 1..=5.rev() {
  |                    ^^^ can't call method `rev` on type `{integer}`
  |
help: you must surround the range in parentheses to call its `rev` function
  |
2 |     for i in (1..=5).rev() {
  |              +     +
```
Tanpa kurung, Rust membacanya sebagai `1..=(5.rev())`, seolah-olah kamu menyuruh angka `5` untuk berbalik.

Dan kalau kamu menulis `for i in 5..1`, programnya diam saja tanpa output, tanpa error. `cargo clippy` yang akan menangkapnya:
```
error: this range is empty so it will yield no values
 --> src/main.rs:2:14
  |
2 |     for i in 5..1 {
  |              ^^^^
  |
help: consider using the following if you are attempting to iterate over this range in reverse
  |
2 -     for i in 5..1 {
2 +     for i in (1..5).rev() {
```

### `.step_by()`: lompat
`.step_by(n)` mengambil setiap angka ke-n, alias **melompat** sebanyak `n`.
```rust
fn main() {
    for i in (0..=10).step_by(2) {
        print!("{i} ");
    }
    println!();

    for i in (1..10).step_by(3) {
        print!("{i} ");
    }
    println!();

    for i in (0..=20).rev().step_by(5) {
        print!("{i} ");
    }
    println!();
}
```
Output:
```
0 2 4 6 8 10 
1 4 7 
20 15 10 5 0 
```
Baris terakhir menggabungkan keduanya: mundur dulu, lalu lompat 5.

> ⚠️ `step_by(0)` membuat program **panic** dengan pesan `assertion failed: step != 0`. Melompat 0 langkah artinya tidak pernah maju, jadi Rust menolaknya.

### Mengulang array secara langsung
Ini contoh yang tadi kita buat dengan `while`, sekarang dengan `for`:
```rust
fn main() {
    let nilai = [80, 75, 90, 65];
    let mut total = 0;

    for n in nilai {
        total += n;
    }

    println!("Total: {total}");
}
```
Output:
```
Total: 310
```
Bandingkan dengan versi `while`: tidak ada `let mut i`, tidak ada `i += 1`, tidak ada `nilai[i]`. Lebih pendek, dan **tidak mungkin** salah index.

### `.iter().enumerate()`: index + isi sekaligus
Kadang kita butuh **nomor urut** dan **isinya** sekaligus. Pakai `.iter().enumerate()`:
```rust
fn main() {
    let antrean = ["Komang", "Budi", "Sari"];

    for (i, nama) in antrean.iter().enumerate() {
        println!("Index {i}: {nama}");
    }
}
```
Output:
```
Index 0: Komang
Index 1: Budi
Index 2: Sari
```
| Bagian | Arti |
|---|---|
| `.iter()` | Mengubah array menjadi "antrean" yang bisa diambil isinya satu per satu. Detailnya di Day 12 |
| `.enumerate()` | Menempelkan nomor urut (mulai dari 0) ke setiap item |
| `(i, nama)` | Setiap putaran menghasilkan **tuple** (Day 3) berisi 2 nilai, yang langsung kita pecah ke `i` dan `nama` |

Index selalu mulai dari 0. Kalau ingin nomor urut yang dimulai dari 1 (lebih ramah untuk manusia), tulis `i + 1`:
```rust
fn main() {
    let antrean = ["Komang", "Budi", "Sari"];

    for (i, nama) in antrean.iter().enumerate() {
        println!("Antrean ke-{}: {nama}", i + 1);
    }
}
```
Output:
```
Antrean ke-1: Komang
Antrean ke-2: Budi
Antrean ke-3: Sari
```

### Mengulang huruf di dalam String
Ingat Day 4: `.chars()` memecah teks menjadi huruf-huruf (`char`). Hasilnya bisa langsung diulang dengan `for`:
```rust
fn main() {
    let nama = String::from("Budi");

    for huruf in nama.chars() {
        println!("Huruf: {huruf}");
    }
}
```
Output:
```
Huruf: B
Huruf: u
Huruf: d
Huruf: i
```

Contoh berguna: menghitung huruf vokal.
```rust
fn main() {
    let kalimat = String::from("Komang Apriana");
    let mut jumlah_vokal = 0;

    for huruf in kalimat.chars() {
        if "aiueoAIUEO".contains(huruf) {
            jumlah_vokal += 1;
        }
    }

    println!("Jumlah vokal di \"{kalimat}\": {jumlah_vokal}");
}
```
Output:
```
Jumlah vokal di "Komang Apriana": 6
```
`"aiueoAIUEO".contains(huruf)` artinya "apakah `huruf` termasuk salah satu vokal di teks ini?".

Kalau lupa `.chars()`:
```
error[E0277]: `String` is not an iterator
 --> src/main.rs:3:14
  |
3 |     for c in nama {
  |              ^^^^ `String` is not an iterator; try calling `.chars()` or `.bytes()`
```
Rust tidak tahu kamu mau mengulang per huruf atau per apa, jadi kamu harus menyebutkannya dengan `.chars()`.

### Nested for: tabel perkalian
`for` di dalam `for` sangat berguna untuk membuat **tabel** (baris dan kolom).
```rust
fn main() {
    for baris in 1..=5 {
        for kolom in 1..=5 {
            print!("{:4}", baris * kolom);
        }
        println!();
    }
}
```
Output:
```
   1   2   3   4   5
   2   4   6   8  10
   3   6   9  12  15
   4   8  12  16  20
   5  10  15  20  25
```
- `{:4}` artinya "cetak dengan lebar 4 karakter", supaya kolomnya rata
- Loop luar jalan 5 kali. **Setiap** putaran loop luar, loop dalam jalan 5 kali. Total `print!` dijalankan 5 × 5 = **25 kali**
- `println!()` di akhir loop luar membuat baris baru setelah satu baris tabel selesai

### Nested for: segitiga bintang
Kuncinya: **jumlah bintang di setiap baris sama dengan nomor barisnya**.
```rust
fn main() {
    let tinggi = 4;

    for baris in 1..=tinggi {
        for _ in 0..baris {
            print!("*");
        }
        println!();
    }
}
```
Output:
```
*
**
***
****
```
| `baris` | Loop dalam `0..baris` jalan | Yang dicetak |
|---|---|---|
| 1 | 1 kali | `*` |
| 2 | 2 kali | `**` |
| 3 | 3 kali | `***` |
| 4 | 4 kali | `****` |

### `break`, `continue`, dan label di `for`
Semua yang kamu pelajari di `loop` juga berlaku di `for`.

Mencari nama di daftar, lalu berhenti begitu ketemu:
```rust
fn main() {
    let daftar = ["Sari", "Wayan", "Budi", "Komang"];
    let dicari = "Budi";
    let mut ketemu = false;

    for nama in daftar {
        println!("Mengecek {nama}...");
        if nama == dicari {
            ketemu = true;
            break;
        }
    }

    if ketemu {
        println!("{dicari} ada di daftar ✅");
    } else {
        println!("{dicari} tidak ada di daftar ❌");
    }
}
```
Output:
```
Mengecek Sari...
Mengecek Wayan...
Mengecek Budi...
Budi ada di daftar ✅
```
`Komang` tidak pernah dicek, karena `break` sudah menghentikan loop. Ini menghemat waktu kalau daftarnya panjang.

Label di nested `for`:
```rust
fn main() {
    'luar: for i in 1..=3 {
        for j in 1..=3 {
            if i * j == 4 {
                println!("Ketemu: {i} x {j} = 4");
                break 'luar;
            }
        }
    }
}
```
Output:
```
Ketemu: 2 x 2 = 4
```

### Kenapa `for` lebih disukai daripada `while` + index?
| | `while` + index | `for` |
|---|---|---|
| Perlu counter `let mut i` | Ya | Tidak |
| Bisa lupa `i += 1` (infinite loop) | Ya | Tidak mungkin |
| Bisa salah `<=` (panic out of bounds) | Ya | Tidak mungkin |
| Panjang kode | Lebih panjang | Lebih pendek |
| Kecepatan | Rust harus mengecek index di setiap akses | Sama cepat atau lebih cepat |

Bahkan kalau kamu menulis `for` tapi masih memakai index, clippy akan menegur:
```rust
fn main() {
    let nilai = [80, 75, 90];
    for i in 0..nilai.len() {
        println!("{}", nilai[i]);
    }
}
```
```
warning: the loop variable `i` is only used to index `nilai`
help: consider using an iterator
   |
3 -     for i in 0..nilai.len() {
3 +     for <item> in &nilai {
```
Artinya: "Kamu hanya memakai `i` untuk mengambil isi array. Langsung saja ulangi isinya." (Tanda `&` di saran itu akan kita pelajari di Day 7. Untuk sekarang, `for n in nilai` sudah cukup.)

> 💡 **Aturan praktis:** kalau mengulang isi sebuah kumpulan (array, huruf di String) atau mengulang sejumlah kali yang sudah diketahui, **selalu pakai `for`**.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / gejala | Perbaikan |
|---|---|---|
| `for c in nama` (nama adalah String) | `String is not an iterator` | `for c in nama.chars()` |
| `for i in 5..1` | Tidak ada output (clippy: `this range is empty`) | `for i in (1..=5).rev()` |
| `for i in 1..=5.rev()` | `can't call method rev on type {integer}` | Beri kurung: `(1..=5).rev()` |
| `for i in 1..5` padahal ingin sampai 5 | Angka 5 tidak tercetak (bug) | `1..=5` |
| `for i in 0..3` tapi `i` tidak dipakai | Warning `unused variable: i` | `for _ in 0..3` |
| `(0..10).step_by(0)` | Panic: `assertion failed: step != 0` | Lompatan minimal 1 |
| `for i in 0..arr.len()` lalu `arr[i]` | Clippy: `the loop variable i is only used to index` | `for x in arr` |

### ✍️ Latihan mini
1. Cetak angka 10 sampai 1 (mundur) dalam satu baris, memakai `for` dan `.rev()`.
2. Pakai `.step_by(2)` untuk menjumlahkan semua bilangan **ganjil** dari 1 sampai 99. (Cek jawabanmu: `2500`.)
3. Hitung berapa kali huruf `'a'` muncul di kalimat `"Komang suka makan nasi campur"`.
4. Cetak tabel perkalian 7, dari `7 x 1 = 7` sampai `7 x 10 = 70`.
5. Buat **segitiga terbalik** (baris pertama 4 bintang, baris terakhir 1 bintang). Petunjuk: `.rev()`.
6. Tulis unit test yang menjumlahkan bilangan genap dari 1 sampai 10 memakai `for`, lalu pastikan hasilnya `30`.

---

## 6. Kapan Pakai loop, while, atau for?

### 🤔 Apa itu?
Ketiga loop bisa saling menggantikan. Tugas yang sama bisa ditulis dengan ketiganya. Tapi masing-masing punya "bidang keahlian". Memilih yang tepat membuat kodemu **lebih pendek** dan **lebih sedikit bug**.

### Satu tugas, tiga cara
Tugas: cetak angka 1 sampai 3.
```rust
fn main() {
    // 1. loop
    let mut a = 1;
    loop {
        if a > 3 {
            break;
        }
        println!("loop {a}");
        a += 1;
    }

    // 2. while
    let mut b = 1;
    while b <= 3 {
        println!("while {b}");
        b += 1;
    }

    // 3. for
    for c in 1..=3 {
        println!("for {c}");
    }
}
```
Output:
```
loop 1
loop 2
loop 3
while 1
while 2
while 3
for 1
for 2
for 3
```
Untuk tugas ini, `for` jelas pemenangnya: **satu baris**, tanpa counter manual.

### Tabel perbandingan
| | `loop` | `while` | `for` |
|---|---|---|---|
| Bentuk | `loop { }` | `while kondisi { }` | `for x in kumpulan { }` |
| Berhenti saat | Ketemu `break` | Kondisi `false` | Item habis |
| Kondisi dicek | Di mana saja kamu taruh `if` | Awal setiap putaran | Tidak ada kondisi |
| Minimal jalan | Bisa dibuat pasti 1 kali | 0 kali | 0 kali (kalau kumpulannya kosong) |
| `break` dengan nilai | ✅ | ❌ | ❌ |
| Risiko infinite loop | Tinggi (lupa `break`) | Sedang (lupa ubah variabel) | Hampir tidak ada |
| Paling cocok untuk | Menu, "ulangi sampai berhasil", mencari lalu mengembalikan nilai | Jumlah putaran tidak diketahui, tergantung kondisi | Range, array, huruf di String, "ulangi n kali" |

### Cara memilih
```
Apakah kamu mengulang isi kumpulan (array, huruf)
atau sejumlah kali yang sudah diketahui?
   │
   ├── Ya ──▶ for
   │
   └── Tidak ──▶ Apakah ada kondisi jelas "selama ... masih benar"?
                    │
                    ├── Ya ──▶ while
                    │
                    └── Tidak / butuh berhenti di tengah / butuh nilai hasil ──▶ loop
```

### Contoh kasus
| Kasus | Pilihan | Alasan |
|---|---|---|
| Cetak semua nama di daftar absen | `for` | Mengulang isi array |
| Ulangi 10 kali | `for _ in 0..10` | Jumlahnya sudah diketahui |
| Kurangi saldo selama masih cukup | `while saldo >= harga` | Kondisi jelas, jumlah putaran tidak diketahui |
| Tanya password sampai benar | `loop` + `break` | Pasti tanya minimal sekali, berhenti saat benar |
| Cari angka pertama yang memenuhi syarat, lalu simpan | `loop` + `break nilai` | Butuh nilai hasil dari loop |
| Menu program yang tampil terus sampai user memilih "keluar" | `loop` | Berhenti di tengah berdasarkan input |

### ✍️ Latihan mini
1. Tulis program "cetak bilangan genap dari 2 sampai 10" dengan **ketiga** jenis loop. Mana yang paling pendek?
2. Untuk setiap kasus berikut, pilih loop yang paling cocok dan jelaskan alasannya: (a) mencetak setiap huruf di nama kamu, (b) menggandakan angka 1 sampai melewati 1.000.000, (c) mencari bilangan pertama di atas 500 yang habis dibagi 13 lalu menyimpannya ke variabel.

---

## 7. Bonus: Input dari User

### 🤔 Apa itu?
Sampai sekarang, semua data kita tulis langsung di dalam kode (`let umur = 20;`). Kalau ingin mengganti umurnya, kita harus mengubah kode lalu compile ulang. Tidak praktis!

Program sungguhan **bertanya** kepada penggunanya. Data yang diketik pengguna lewat keyboard disebut **input**, dan saluran untuk membacanya disebut **standard input** (`stdin`).

Analogi: kasir yang bertanya "Mau pesan apa?", lalu **menunggu** sampai kamu menjawab, baru melanjutkan pekerjaannya.

### Program pertama yang bertanya
```rust
use std::io;

fn main() {
    println!("Siapa nama kamu?");

    let mut nama = String::new();
    io::stdin()
        .read_line(&mut nama)
        .expect("Gagal membaca input");

    println!("Halo, {}!", nama.trim());
}
```
Jalankan dengan `cargo run`. Program akan berhenti dan menunggu. Ketik namamu, lalu tekan **Enter**:
```
Siapa nama kamu?
Komang
Halo, Komang!
```
Baris `Komang` adalah yang **kamu ketik**, bukan dicetak oleh program.

### Membedah kodenya, baris per baris
| Kode | Arti |
|---|---|
| `use std::io;` | "Aku mau memakai bagian `io` (*input/output*) dari *standard library*" (kumpulan alat bawaan Rust). Ditulis di **paling atas** file, di luar `fn main` |
| `String::new()` | Membuat String **kosong**, sama seperti `String::from("")`. Ini wadah untuk menampung ketikan user |
| `let mut nama` | Harus `mut`, karena isi wadah akan diubah oleh `read_line` |
| `io::stdin()` | Ambil saluran input dari keyboard |
| `.read_line(&mut nama)` | Baca **satu baris** ketikan user (sampai Enter), lalu masukkan ke `nama` |
| `&mut nama` | Artinya "aku izinkan `read_line` mengubah isi `nama`". Detail tanda `&` akan dibahas di Day 7 |
| `.expect("...")` | Membaca input bisa saja gagal (jarang terjadi). Kalau gagal, program berhenti dengan pesan ini. Cara yang lebih baik untuk menangani kegagalan ada di Day 8 dan Day 13 |
| `nama.trim()` | Membuang spasi dan Enter di awal dan akhir teks (Day 4) |

> 💡 **Tips mengetes cepat:** daripada mengetik manual setiap kali, kamu bisa "menyuapi" input lewat terminal: `echo "Komang" | cargo run`. Teks `Komang` dikirim seolah-olah kamu yang mengetiknya.

### Jebakan 1: Enter ikut terbawa
Saat kamu mengetik `Komang` lalu menekan Enter, tombol Enter itu **ikut masuk** ke dalam String sebagai karakter `\n` (baris baru). Kita bisa melihatnya dengan `{:?}`:
```rust
use std::io;

fn main() {
    let mut nama = String::new();
    io::stdin()
        .read_line(&mut nama)
        .expect("Gagal membaca input");

    println!("Isi sebenarnya: {:?}", nama);
    println!("Halo, {nama}!");
    println!("Halo, {}!", nama.trim());
}
```
Output (setelah mengetik `Komang`):
```
Isi sebenarnya: "Komang\n"
Halo, Komang
!
Halo, Komang!
```
Tanpa `.trim()`, tanda `!` terlempar ke baris berikutnya. Jadi **selalu pakai `.trim()`** setelah membaca input. (Di Windows, Enter bahkan menjadi dua karakter: `\r\n`. `.trim()` membuang keduanya.)

### Jebakan 2: String terus bertambah
`read_line` **menambahkan** ketikan baru ke **belakang** isi yang sudah ada, bukan mengganti isinya.
```rust
use std::io;

fn main() {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Gagal membaca input");
    println!("Setelah baca pertama: {:?}", input);

    io::stdin()
        .read_line(&mut input)
        .expect("Gagal membaca input");
    println!("Setelah baca kedua: {:?}", input);
}
```
Output (setelah mengetik `Komang`, lalu `Budi`):
```
Setelah baca pertama: "Komang\n"
Setelah baca kedua: "Komang\nBudi\n"
```
Solusinya: kosongkan dulu dengan `.clear()` sebelum membaca lagi.
```rust
use std::io;

fn main() {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Gagal membaca input");
    println!("Setelah baca pertama: {:?}", input);

    input.clear(); // kosongkan wadahnya
    io::stdin()
        .read_line(&mut input)
        .expect("Gagal membaca input");
    println!("Setelah baca kedua: {:?}", input);
}
```
Output:
```
Setelah baca pertama: "Komang\n"
Setelah baca kedua: "Budi\n"
```
Cara lain: buat `String::new()` baru untuk setiap pertanyaan.

### Mengubah input menjadi angka
Input **selalu** berupa teks. Walaupun user mengetik `20`, isinya adalah teks `"20\n"`, bukan angka `20`. Teks tidak bisa dihitung (`"20" + 1` tidak masuk akal). Kita harus mengubahnya dulu dengan **`.parse()`**.
```rust
use std::io;

fn main() {
    println!("Berapa umurmu?");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Gagal membaca input");

    let umur: i32 = input.trim().parse().expect("Umur harus berupa angka!");

    println!("Tahun depan umurmu {} tahun", umur + 1);
}
```
Output (setelah mengetik `20`):
```
Berapa umurmu?
20
Tahun depan umurmu 21 tahun
```
| Bagian | Arti |
|---|---|
| `input.trim()` | Buang `\n` dulu. Wajib! |
| `.parse()` | Ubah teks menjadi angka |
| `let umur: i32` | Memberi tahu `parse` mau diubah menjadi tipe apa. Tanpa ini, Rust tidak tahu mau jadi `i32`, `u8`, `f64`, atau yang lain |
| `.expect("...")` | Kalau teksnya bukan angka, program berhenti dengan pesan ini |

Cara lain menyebut tipenya adalah langsung di `parse`, dengan tanda `::<>`:
```rust
fn main() {
    let input = String::from("42\n");
    let angka = input.trim().parse::<i32>().expect("Harus angka!");
    println!("{}", angka * 2);
}
```
Output:
```
84
```
Tanda `::<i32>` dijuluki **turbofish** 🐟 oleh Rustacean, karena bentuknya mirip ikan.

Kalau user mengetik `abc`, program berhenti (panic):
```
thread 'main' (12345) panicked at src/main.rs:11:42:
Umur harus berupa angka!: ParseIntError { kind: InvalidDigit }
```
`InvalidDigit` artinya "ada karakter yang bukan angka". Kalau kamu **lupa `.trim()`**, error yang sama muncul walaupun user mengetik `20`, karena `\n` juga bukan angka!

> 💡 Untuk sekarang, program yang berhenti saat input salah sudah cukup. Di Day 8 dan Day 13 kamu akan belajar cara meminta ulang input dengan sopan tanpa membuat program crash.

### Prompt di baris yang sama: `print!` + `flush`
Kadang kita ingin user mengetik **di baris yang sama** dengan pertanyaannya, seperti ini:
```
Nama: Komang
```
Kamu mungkin berpikir cukup ganti `println!` dengan `print!`. Masalahnya, `print!` tidak langsung menampilkan teks. Teksnya **ditahan dulu** di "ruang tunggu" (disebut **buffer**) sampai ada baris baru. Akibatnya, pertanyaan bisa saja belum muncul saat program sudah menunggu ketikan user.

Solusinya: paksa isi ruang tunggu itu keluar dengan **`flush()`**.
```rust
use std::io;
use std::io::Write;

fn main() {
    print!("Nama: ");
    io::stdout().flush().expect("Gagal menampilkan teks");

    let mut nama = String::new();
    io::stdin()
        .read_line(&mut nama)
        .expect("Gagal membaca input");

    println!("Halo, {}!", nama.trim());
}
```
Output (setelah mengetik `Komang`):
```
Nama: Komang
Halo, Komang!
```
| Bagian | Arti |
|---|---|
| `use std::io::Write;` | Wajib ditulis supaya `.flush()` bisa dipakai |
| `io::stdout()` | Saluran output ke layar (*standard output*), pasangan dari `stdin` |
| `.flush()` | "Keluarkan semua teks yang masih ditahan, sekarang juga" |

Kalau lupa `use std::io::Write;`, Rust memberi tahu caranya:
```
error[E0599]: no method named `flush` found for struct `Stdout` in the current scope
...
help: trait `Write` which provides `flush` is implemented but not in scope; perhaps you want to import it
    |
  1 + use std::io::Write;
```

### Contoh lengkap: kenalan dengan program
Mari gabungkan input, `if`, dan `for` dalam satu program:
```rust
use std::io;
use std::io::Write;

fn main() {
    print!("Nama: ");
    io::stdout().flush().expect("Gagal menampilkan teks");
    let mut nama = String::new();
    io::stdin()
        .read_line(&mut nama)
        .expect("Gagal membaca input");
    let nama = nama.trim();

    print!("Umur: ");
    io::stdout().flush().expect("Gagal menampilkan teks");
    let mut input_umur = String::new();
    io::stdin()
        .read_line(&mut input_umur)
        .expect("Gagal membaca input");
    let umur: i32 = input_umur.trim().parse().expect("Umur harus berupa angka!");

    println!();
    println!("Halo, {nama}! 👋");

    let kategori = if umur < 12 {
        "anak-anak"
    } else if umur < 18 {
        "remaja"
    } else {
        "dewasa"
    };
    println!("Kamu termasuk {kategori}.");

    print!("Namamu dieja: ");
    for huruf in nama.to_uppercase().chars() {
        print!("{huruf} ");
    }
    println!();

    println!("Hitung mundur ulang tahun berikutnya:");
    for tahun in (umur + 1..=umur + 3).rev() {
        println!("  umur {tahun}");
    }
}
```
Output (setelah mengetik `Komang` dan `20`):
```
Nama: Komang
Umur: 20

Halo, Komang! 👋
Kamu termasuk dewasa.
Namamu dieja: K O M A N G 
Hitung mundur ulang tahun berikutnya:
  umur 23
  umur 22
  umur 21
```
Perhatikan `let nama = nama.trim();`. Ini **shadowing** (Day 2): kita membuat variabel `nama` baru yang sudah bersih dari `\n`, supaya tidak perlu menulis `.trim()` berulang-ulang.

### Input di dalam loop
`loop` + input sangat cocok untuk program yang terus bertanya sampai user ingin berhenti:
```rust
use std::io;
use std::io::Write;

fn main() {
    let mut input = String::new();

    loop {
        print!("Ketik sesuatu (atau 'keluar'): ");
        io::stdout().flush().expect("Gagal menampilkan teks");

        input.clear();
        io::stdin()
            .read_line(&mut input)
            .expect("Gagal membaca input");
        let teks = input.trim();

        if teks == "keluar" {
            println!("Sampai jumpa! 👋");
            break;
        }

        println!("Kamu berteriak: {}!", teks.to_uppercase());
    }
}
```
Output (setelah mengetik `halo`, `rust`, lalu `keluar`):
```
Ketik sesuatu (atau 'keluar'): halo
Kamu berteriak: HALO!
Ketik sesuatu (atau 'keluar'): rust
Kamu berteriak: RUST!
Ketik sesuatu (atau 'keluar'): keluar
Sampai jumpa! 👋
```
Perhatikan `input.clear()` di setiap putaran. Tanpa itu, isi `input` akan menumpuk (Jebakan 2), dan `teks` tidak akan pernah sama dengan `"keluar"`.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / gejala | Perbaikan |
|---|---|---|
| Lupa `use std::io;` | `cannot find module or crate io in this scope` | Tambahkan `use std::io;` di paling atas |
| `let nama = String::new();` (tanpa `mut`) | `cannot borrow nama as mutable, as it is not declared as mutable` | `let mut nama = String::new();` |
| `input.parse()` tanpa `.trim()` | Panic `ParseIntError { kind: InvalidDigit }` walaupun user mengetik angka | `input.trim().parse()` |
| `let umur = input.trim().parse().expect(..);` (tanpa tipe) | `type annotations needed` | `let umur: i32 = ...` atau `parse::<i32>()` |
| `print!` lalu langsung `read_line` | Pertanyaan tidak muncul atau muncul terlambat | Tambahkan `io::stdout().flush()` |
| `.flush()` tanpa `use std::io::Write;` | `no method named flush found` | Tambahkan `use std::io::Write;` |
| Memakai ulang String tanpa `.clear()` | Isinya menumpuk: `"Komang\nBudi\n"` | Panggil `input.clear()` sebelum `read_line` |

### ✍️ Latihan mini
1. Minta user mengetik dua angka (dua kali `read_line`), lalu cetak hasil penjumlahan, pengurangan, dan perkaliannya.
2. Minta user mengetik angka `n`, lalu cetak angka 1 sampai `n` memakai `for`.
3. Buat permainan **kata rahasia**: pakai `loop` untuk terus bertanya sampai user mengetik `"ferris"`. Hitung berapa kali user mencoba, lalu cetak `"Benar! Kamu menebak dalam X kali percobaan"`.
4. Minta user mengetik sebuah kalimat, lalu hitung jumlah huruf vokalnya (gabungkan dengan contoh di bagian 5).

---

## 8. Rangkuman

| Topik | Inti |
|---|---|
| Control flow | Mengatur baris mana yang dijalankan dan berapa kali |
| `if` / `else if` / `else` | Pilih satu cabang. Dicek dari atas, berhenti di kondisi pertama yang `true` |
| Kondisi | Harus `bool`. Tanpa kurung biasa, kurung kurawal wajib |
| `&&` / `\|\|` | Gabungkan kondisi. Lebih rapi daripada nested if |
| If expression | `let x = if a { 1 } else { 2 };` Wajib ada `else`, semua cabang bertipe sama |
| `loop` | Ulangi selamanya sampai `break`. Bisa `break nilai` |
| `break` / `continue` | Keluar dari loop / lewati sisa putaran ini |
| Label | `'luar: loop { ... break 'luar; }` untuk keluar dari loop bersarang |
| `while` | Ulangi selama kondisi `true`. Dicek di awal, bisa jalan 0 kali |
| `for` | Ulangi untuk setiap item. Paling aman, paling sering dipakai |
| Range | `1..5` = 1–4, `1..=5` = 1–5, `.rev()` mundur, `.step_by(n)` lompat |
| `.iter().enumerate()` | Dapat index dan isi sekaligus |
| `.chars()` | Mengulang huruf di String |
| Input | `io::stdin().read_line(&mut s)`, lalu `.trim()`, lalu `.parse()` kalau butuh angka |
| `print!` + `flush` | Pertanyaan dan jawaban di baris yang sama (`use std::io::Write;`) |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Kenapa `if 1 { }` error di Rust?
2. Apa yang salah dari `let status = if lulus { "ya" };`?
3. Apa beda `break` dan `continue`?
4. Loop jenis apa yang bisa `break` dengan nilai?
5. Berapa kali `println!` dijalankan di `for i in 0..5`? Bagaimana dengan `for i in 1..=5`?
6. Kenapa `while i <= arr.len()` menyebabkan panic?
7. Bagaimana cara mencetak angka 10 sampai 1 dengan `for`?
8. Setelah user mengetik `20` dan menekan Enter, apa isi String hasil `read_line`? Kenapa harus di-`trim()` sebelum `parse()`?

<details>
<summary>Lihat jawaban</summary>

1. Karena kondisi `if` harus bertipe `bool`. `1` adalah integer. Tulis kondisi yang jelas, misalnya `if angka != 0`.
2. Tidak ada `else`. Kalau `lulus` bernilai `false`, `status` tidak punya nilai. If expression wajib punya `else`.
3. `break` menghentikan seluruh loop. `continue` hanya melewati sisa putaran saat ini, lalu lanjut ke putaran berikutnya.
4. Hanya `loop`.
5. Sama-sama 5 kali. `0..5` berisi 0 1 2 3 4, sedangkan `1..=5` berisi 1 2 3 4 5.
6. Index array mulai dari 0, jadi index terakhir adalah `len - 1`. Dengan `<=`, loop mencoba mengakses index `len` yang tidak ada.
7. `for i in (1..=10).rev() { ... }`
8. Isinya `"20\n"`. Karakter `\n` (Enter) bukan angka, jadi `parse()` akan gagal kalau tidak dibuang dulu dengan `trim()`.

</details>

---

## 9. Challenge

Buat project baru untuk setiap challenge (`cargo new fizzbuzz` dan `cargo new segitiga`).

**Syarat umum:**
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**
- `cargo test` harus lulus semua
- Ketik sendiri, jangan menyalin. Kalau buntu, baca lagi bagian yang berhubungan

### 🟡 A. FizzBuzz
FizzBuzz adalah soal klasik yang sering dipakai saat wawancara kerja programmer. Cetak angka **1 sampai 100**, dengan aturan:
- Kalau angkanya habis dibagi **3 dan 5**, cetak `FizzBuzz`
- Kalau hanya habis dibagi **3**, cetak `Fizz`
- Kalau hanya habis dibagi **5**, cetak `Buzz`
- Selain itu, cetak angkanya

Output yang diharapkan (15 baris pertama, lanjutkan sampai 100):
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
...
98
Fizz
Buzz
```

**Petunjuk:**
- Pakai `for` dengan range `1..=100`
- "Habis dibagi 3" artinya `i % 3 == 0`
- Ingat jebakan urutan `else if` di bagian 2! Kalau kamu mengecek `% 3` lebih dulu, angka 15 akan tercetak `Fizz`, bukan `FizzBuzz`. Kondisi mana yang harus dicek pertama?

**Bonus 1:** hitung berapa kali setiap kata muncul, lalu cetak ringkasannya di akhir. Output yang diharapkan:
```
Fizz: 27
Buzz: 14
FizzBuzz: 6
Angka biasa: 53
```

**Bonus 2:** cetak semuanya dalam **satu baris** dipisah koma: `1, 2, Fizz, 4, Buzz, ...` (tanpa koma setelah item terakhir).

**Unit test.** Contoh test yang menghitung jumlah `FizzBuzz` memakai loop di dalam test:
```rust
#[test]
fn test_jumlah_fizzbuzz() {
    let mut jumlah = 0;
    for i in 1..=100 {
        if i % 3 == 0 && i % 5 == 0 {
            jumlah += 1;
        }
    }
    assert_eq!(jumlah, 6);
}
```
Tambahkan sendiri test untuk jumlah `Fizz` (harus `27`) dan `Buzz` (harus `14`). Hati-hati: angka 15 dihitung sebagai `FizzBuzz`, **bukan** `Fizz`.

### 🟡 B. Segitiga Bintang
Minta user mengetik **tinggi** segitiga, lalu cetak dua bentuk: segitiga siku-siku dan piramida.

Output yang diharapkan (setelah mengetik `5`):
```
Tinggi segitiga: 5

Segitiga siku-siku:
*
**
***
****
*****

Piramida:
    *
   ***
  *****
 *******
*********
```

**Petunjuk:**
- Pertanyaan dan jawaban di baris yang sama: pakai `print!` + `flush` (bagian 7)
- Ubah input menjadi angka dengan `.trim().parse()`
- Segitiga siku-siku sudah kamu pelajari di bagian 5
- Untuk piramida, setiap baris terdiri dari **spasi dulu, baru bintang**. Perhatikan polanya untuk tinggi 5:

| Baris | Spasi | Bintang |
|---|---|---|
| 1 | 4 | 1 |
| 2 | 3 | 3 |
| 3 | 2 | 5 |
| 4 | 1 | 7 |
| 5 | 0 | 9 |

  Coba temukan rumusnya dari `tinggi` dan `baris`. (Jawaban ada di bawah, tapi coba dulu!)

<details>
<summary>Lihat rumus</summary>

- Spasi = `tinggi - baris`
- Bintang = `2 * baris - 1`

</details>

**Unit test.** Total bintang di piramida setinggi 5 adalah 1 + 3 + 5 + 7 + 9 = 25:
```rust
#[test]
fn test_total_bintang_piramida() {
    let tinggi = 5;
    let mut total = 0;
    for baris in 1..=tinggi {
        total += 2 * baris - 1;
    }
    assert_eq!(total, 25);
}
```
Tambahkan test serupa untuk segitiga siku-siku setinggi 5 (total bintangnya harus `15`).

**Bonus 1:** kalau tinggi yang diketik kurang dari 1 atau lebih dari 20, cetak `"Tinggi harus antara 1 dan 20"` dan jangan gambar apa pun.

**Bonus 2:** gambar **belah ketupat** (piramida, lalu piramida terbalik di bawahnya tanpa mengulang baris tengah):
```
    *
   ***
  *****
 *******
*********
 *******
  *****
   ***
    *
```

---

⬅️ **Sebelumnya: [Day 04: Scope & String](../D04-Scope-String/README.md)**

➡️ **Selanjutnya: [Day 06: Function & Ownership](../D06-Function-Ownership/README.md)**
