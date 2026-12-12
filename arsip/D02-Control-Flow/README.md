# 🦀 Day 02: Control Flow (If Else & Looping)

> **Target hari ini:** bisa mengatur alur program dengan percabangan (`if`, `else`, `match`) dan perulangan (`loop`, `while`, `for`).

## 📌 Recap Day 02

Ringkasan semua control flow di Rust. Penjelasan lengkap tiap bagian ada di bawah.

### A. Percabangan

| Jenis | Bentuk | Kapan dipakai |
|---|---|---|
| **If** | `if kondisi { ... }` | Jalankan kode hanya jika kondisi `true` |
| **If Else** | `if kondisi { ... } else { ... }` | Dua kemungkinan |
| **Else If** | `if a { } else if b { } else { }` | Banyak kemungkinan, dicek berurutan dari atas |
| **Nested If** | `if a { if b { } }` | Kondisi di dalam kondisi (maksimal 2 tingkat agar mudah dibaca) |
| **If Expression** | `let x = if a { 1 } else { 2 };` | Pengganti ternary `? :`. Wajib ada `else` dan semua cabang bertipe sama |
| **If Let** | `if let Ok(n) = s.parse::<i32>() { }` | Cek satu pola (`Option`/`Result`) |
| **Match** | `match x { 1 => .., 2 \| 3 => .., _ => .. }` | Satu nilai dibandingkan dengan banyak pola. Wajib mencakup semua kemungkinan |
| **Match Guard** | `match x { n if n < 0 => .., _ => .. }` | Pola + kondisi tambahan |

```rust
let nilai = 85;

// If Else If
if nilai >= 90 { println!("A"); }
else if nilai >= 80 { println!("B"); }
else { println!("C"); }

// If Expression
let status = if nilai >= 75 { "lulus" } else { "remedial" };

// Match
let grade = match nilai {
    90..=100 => 'A',
    80..=89 => 'B',
    _ => 'C',
};
```

### B. Perulangan

| Jenis | Kondisi dicek | Minimal jalan | Berhenti saat | `break nilai` | Cocok untuk |
|---|---|---|---|---|---|
| **`loop`** | – | 1 kali | Ada `break` | ✅ | Menu, input ulang, retry |
| **`while`** | **Awal** putaran | 0 kali | Kondisi `false` | ❌ | Selama kondisi benar, jumlah putaran tidak pasti |
| **`while let`** | Awal putaran | 0 kali | Pola tidak cocok | ❌ | Ambil isi sampai habis (`pop()`) |
| **Do While** ⚠️ | **Akhir** putaran | **1 kali** | Kondisi `false` | ✅ | Pasti jalan dulu, baru dicek |
| **`for`** | – | 0 kali | Elemen habis | ❌ | Range, array, Vec, string (**paling sering dipakai**) |

#### `loop`
```rust
let mut n = 0;
let hasil = loop {
    n += 1;
    if n == 5 { break n * 10; }   // loop bisa mengembalikan nilai
};                                // hasil = 50
```

#### `while`
```rust
let mut n = 3;
while n > 0 {                     // dicek sebelum jalan
    println!("{n}");
    n -= 1;
}
```

#### ⚠️ Do While: tidak ada di Rust
Rust **tidak punya** `do { } while (kondisi);` seperti C, Java, JavaScript, atau PHP. Penggantinya adalah **`loop` dengan `break` di akhir**:
```rust
let mut x = 10;
loop {
    println!("x = {x}");          // tetap jalan 1 kali walaupun x sudah 10
    x += 1;
    if x >= 5 { break; }          // kondisi dicek di AKHIR
}
```
Bandingkan dengan `while`:
```rust
let mut y = 10;
while y < 5 {                     // dicek di AWAL → langsung false
    println!("y = {y}");          // tidak pernah jalan
    y += 1;
}
```

> 📝 Function `do_while()` di `control.rs` sebenarnya adalah **`while` biasa**, karena kondisi `index < data.len()` dicek di awal. Untuk mengulang array, cara paling idiomatik adalah `for d in data { ... }`.

#### `for`
```rust
for i in 1..=5 { }                          // 1 sampai 5
for i in (1..=5).rev() { }                  // 5 sampai 1
for i in (0..=10).step_by(2) { }            // 0 2 4 6 8 10
for b in &buah { }                          // isi array/Vec (pinjam)
for (i, b) in buah.iter().enumerate() { }   // index + isi
for x in &mut angka { *x += 1; }            // ubah isi
for c in "Halo".chars() { }                 // per huruf
for _ in 0..3 { }                           // ulang 3 kali
```

### C. Lompatan

| Kata kunci | Fungsi |
|---|---|
| `break` | Hentikan loop |
| `break nilai` | Hentikan `loop` sambil mengembalikan nilai (hanya `loop`) |
| `continue` | Lewati sisa kode, lanjut ke putaran berikutnya |
| `'label: for ...` + `break 'label` | Keluar dari loop luar pada loop bersarang |
| `return` | Keluar dari function (ikut keluar dari semua loop) |

### D. Range

| Range | Isi | Keterangan |
|---|---|---|
| `1..5` | 1 2 3 4 | Angka akhir **tidak** ikut |
| `1..=5` | 1 2 3 4 5 | Angka akhir **ikut** |
| `(1..=5).rev()` | 5 4 3 2 1 | Mundur |
| `(0..10).step_by(3)` | 0 3 6 9 | Lompat |
| `'a'..='e'` | a b c d e | Range huruf |
| `5..1` | *(kosong)* | Bukan mundur, pakai `.rev()` |

### E. Perbandingan dengan bahasa lain

| | Rust | C / Java / JS / PHP |
|---|---|---|
| Kurung kondisi `if (x)` | ❌ Tidak perlu | Wajib |
| Kurung kurawal `{}` | **Wajib** | Opsional untuk 1 baris |
| Kondisi harus `bool` | ✅ (`if 1 {}` error) | Tidak (`if (1)` boleh) |
| Ternary `a ? b : c` | ❌ → `if a { b } else { c }` | ✅ |
| `switch` | ❌ → `match` | ✅ |
| `for (i = 0; i < n; i++)` | ❌ → `for i in 0..n` | ✅ |
| `do { } while ()` | ❌ → `loop` + `break` | ✅ |
| `loop` tanpa kondisi | ✅ `loop { }` | `while (true) { }` |
| Loop mengembalikan nilai | ✅ `break nilai` | ❌ |

### F. Latihan yang sudah dikerjakan (`src/control.rs`)

| Function | Konsep | Catatan |
|---|---|---|
| `input()` | Membaca input + `trim()` | ✅ |
| `number_input()` | `loop` + `match` untuk input ulang | ✅ Pola do while yang benar |
| `ifelse()` | `if` + `const` | 💡 Tambahkan `else` untuk nilai di bawah `MINIMUM` |
| `even_odd()` | If expression | ✅ |
| `do_while()` | `while` + index | ⚠️ Sebenarnya `while`, bukan do while |
| `looping()` | `for` + `else if` (FizzBuzz) | 💡 `1..count + 1` → `1..=count`. FizzBuzz standar memakai kelipatan 3 & 5 |
| `triangle()` | Nested `for` | 💡 `.rev()` tidak berpengaruh, bisa diganti `"*".repeat(i as usize)` |
| `time_table()` | `for` + range | 💡 Masih di-comment. `1..11` → `1..=10` |

**Hasil `cargo clippy`:**
- `unneeded unit return type` (3×): hapus `-> ()`
- `unneeded return statement` di `new_input()`: hapus `return` dan `;`
- `function is never used`: function yang tidak dipanggil di `main.rs`

---

## Daftar Isi
1. [Apa itu Control Flow?](#1-apa-itu-control-flow)
2. [Operator Perbandingan & Logika](#2-operator-perbandingan--logika)
3. [If Else](#3-if-else)
4. [Match (alternatif if else)](#4-match-alternatif-if-else)
   - [4b. Match Lebih Dalam](#4b-match-lebih-dalam)
5. [Looping: Gambaran Umum](#5-looping-gambaran-umum)
6. [loop](#6-loop)
7. [while](#7-while)
8. [for](#8-for)
9. [break, continue & Label](#9-break-continue--label)
   - [9b. Input dari User](#9b-input-dari-user)
10. [Error yang Sering Muncul](#10-error-yang-sering-muncul)
11. [Rangkuman](#11-rangkuman)
12. [Challenge](#12-challenge)

---

## 1. Apa itu Control Flow?

### Definisi
**Control flow** (alur kontrol) adalah cara mengatur **urutan eksekusi kode**. Secara default kode dijalankan dari atas ke bawah. Dengan control flow, program bisa:

| Jenis | Fungsi | Kata kunci |
|---|---|---|
| **Percabangan** | Memilih kode mana yang dijalankan berdasarkan kondisi | `if`, `else`, `match` |
| **Perulangan** | Menjalankan kode yang sama berkali-kali | `loop`, `while`, `for` |
| **Lompatan** | Menghentikan atau melewati perulangan | `break`, `continue`, `return` |

---

## 2. Operator Perbandingan & Logika

Kondisi dalam control flow selalu menghasilkan **`bool`** (`true` / `false`).

### Perbandingan
| Operator | Arti | Contoh | Hasil |
|---|---|---|---|
| `==` | Sama dengan | `5 == 5` | `true` |
| `!=` | Tidak sama dengan | `5 != 3` | `true` |
| `>` | Lebih besar | `5 > 3` | `true` |
| `<` | Lebih kecil | `5 < 3` | `false` |
| `>=` | Lebih besar atau sama | `5 >= 5` | `true` |
| `<=` | Lebih kecil atau sama | `3 <= 5` | `true` |

### Logika
| Operator | Arti | Contoh | Hasil |
|---|---|---|---|
| `&&` | AND: semua harus `true` | `true && false` | `false` |
| `\|\|` | OR: minimal satu `true` | `true \|\| false` | `true` |
| `!` | NOT: membalik nilai | `!true` | `false` |

> 💡 `&&` dan `||` bersifat **short-circuit**: di `a && b`, kalau `a` sudah `false`, maka `b` tidak dicek lagi.

> ⚠️ Kedua sisi perbandingan **harus bertipe sama**. `5_i32 == 5.0` error, karena `i32` tidak bisa dibandingkan dengan `f64`.

---

## 3. If Else

### Definisi
`if` menjalankan sebuah blok kode **hanya jika** kondisinya `true`.

### 3.1 `if` saja
```rust
let nilai = 85;

if nilai >= 70 {
    println!("Lulus");
}
```

### 3.2 `if` + `else`
```rust
if nilai >= 70 {
    println!("Lulus");
} else {
    println!("Tidak lulus");
}
```

### 3.3 `if` + `else if` + `else`
Kondisi dicek **berurutan dari atas**. Begitu ada yang `true`, sisanya dilewati.
```rust
if nilai >= 90 {
    println!("A");
} else if nilai >= 80 {
    println!("B");      // ← 85 masuk di sini, cabang di bawahnya tidak dicek lagi
} else if nilai >= 70 {
    println!("C");
} else {
    println!("D");
}
```

> ⚠️ **Urutan penting.** Kalau `nilai >= 70` ditulis paling atas, nilai 95 akan masuk ke cabang "C".

### 3.4 Menggabungkan kondisi
```rust
let umur = 20;
let punya_sim = true;

if umur >= 17 && punya_sim {
    println!("Boleh menyetir");
}

if umur < 13 || umur > 60 {
    println!("Dapat diskon");
} else {
    println!("Harga normal");
}

if !punya_sim {
    println!("Buat SIM dulu");
}
```

### 3.5 If bersarang (nested)
```rust
let angka = 15;

if angka > 0 {
    if angka % 2 == 0 {
        println!("Positif genap");
    } else {
        println!("Positif ganjil");
    }
} else {
    println!("Nol atau negatif");
}
```
> 💡 Kalau sudah bersarang lebih dari 2 tingkat, kode jadi sulit dibaca. Pertimbangkan `&&`, `match`, atau *early return*.

### 3.6 ⭐ `if` sebagai expression
Di Rust, `if` **menghasilkan nilai**, sehingga bisa langsung disimpan ke variabel. Ini pengganti operator ternary `kondisi ? a : b` yang tidak ada di Rust.

```rust
let status = if nilai >= 75 { "lulus" } else { "remedial" };
let jenis = if angka % 2 == 0 { "genap" } else { "ganjil" };
let terbesar = if a > b { a } else { b };

println!("{}", if angka % 2 == 0 { "Even" } else { "Odd" });
```

**Aturan if sebagai expression:**
1. **Wajib ada `else`**, karena nilainya harus selalu ada
2. **Semua cabang harus bertipe sama**
3. Nilai terakhir di setiap blok **tidak** diberi `;`

```rust
let s = if x > 1 { "a" };              // ❌ E0317: `if` may be missing an `else` clause
let s = if x > 1 { 1 } else { "a" };   // ❌ E0308: `if` and `else` have incompatible types
```

### 3.7 `if` sebagai return function
```rust
fn grade(n: i32) -> char {
    if n >= 90 {
        'A'
    } else if n >= 80 {
        'B'
    } else if n >= 70 {
        'C'
    } else {
        'D'
    }
}
```

### 3.8 Early return
Keluar dari function lebih awal untuk menghindari `if` bersarang:
```rust
fn cek_umur(umur: i32) {
    if umur < 0 {
        println!("Umur tidak valid");
        return;               // langsung keluar dari function
    }
    println!("Umur: {umur}");
}
```

### 3.9 Sekilas: `if let`
Cara singkat untuk mengecek **satu pola** saja. Biasanya dipakai dengan `Option` atau `Result` (Fase 3).
```rust
let input = "42";

if let Ok(n) = input.parse::<i32>() {
    println!("Angka: {n}");
} else {
    println!("Bukan angka");
}
```

### Perbedaan `if` di Rust dengan bahasa lain
| | Rust | JavaScript / PHP / C |
|---|---|---|
| Kurung di kondisi | Tidak perlu: `if x > 5 {` | Wajib: `if (x > 5) {` |
| Kurung kurawal `{}` | **Wajib**, walaupun isinya 1 baris | Opsional untuk 1 baris |
| Kondisi | **Harus `bool`** | Angka atau string juga bisa (`if (1)`, `if ("a")`) |
| Ternary `? :` | Tidak ada, pakai `if` expression | Ada |

---

## 4. Match (alternatif if else)

`match` membandingkan sebuah nilai dengan beberapa **pola**. Cocok sebagai pengganti `if else if` yang panjang.

```rust
let angka = 3;

match angka {
    1 => println!("satu"),
    2 | 3 => println!("dua atau tiga"),     // | = atau
    4..=9 => println!("empat sampai sembilan"),
    _ => println!("lainnya"),               // _ = semua sisanya (wajib kalau belum semua tercakup)
}
```

### Match juga expression
```rust
let suhu = 30;
let kondisi = match suhu {
    ..=0 => "beku",
    1..=25 => "sejuk",
    _ => "panas",
};
```

### Match dengan kondisi tambahan (guard)
```rust
let teks = match angka {
    n if n < 0 => "negatif",
    0 => "nol",
    1..=9 => "satuan",
    _ => "puluhan ke atas",
};
```

### Kapan pakai `if` atau `match`?
| Situasi | Pakai |
|---|---|
| 1–2 kondisi sederhana | `if` / `else` |
| Kondisi berupa rentang atau gabungan (`&&`, `\|\|`) dari beberapa variabel | `if` / `else if` |
| Membandingkan **satu nilai** dengan banyak kemungkinan | `match` |
| Bekerja dengan `enum`, `Option`, `Result` | `match` |

> 💡 `match` wajib **exhaustive** (mencakup semua kemungkinan). Compiler akan error kalau ada kasus yang terlewat, sehingga bug karena lupa satu kondisi bisa dicegah.

---

## 4b. Match Lebih Dalam

### Definisi
**`match`** membandingkan sebuah nilai dengan **beberapa pola**, lalu menjalankan kode dari **pola pertama yang cocok**.

> 📦 **Analogi: mesin sortir paket.** Petugas kantor pos memilah paket berdasarkan alamat: Jakarta → rak A, Bali → rak B, Surabaya → rak C, lainnya → rak "Lain-lain".

```rust
match kota {
    "Jakarta" => println!("Rak A"),
    "Bali" => println!("Rak B"),
    "Surabaya" => println!("Rak C"),
    _ => println!("Rak Lain-lain"),
}
```

### Anatomi
```rust
match nilai {
    pola_1 => kode_1,
    pola_2 => kode_2,
    _ => kode_lainnya,
}
```

| Bagian | Arti |
|---|---|
| `match nilai` | Nilai yang mau dicek |
| `pola => kode` | Disebut **arm** (cabang): kalau cocok dengan pola ini, jalankan kode ini |
| `=>` | Panah: "maka" |
| `,` | Pemisah antar arm |
| `_` | **Wildcard**: cocok dengan apa saja ("selain itu") |

**Cara kerjanya:**
1. Pola dicek **dari atas ke bawah**
2. Begitu ada yang cocok, kodenya dijalankan dan **sisanya dilewati**
3. Tidak perlu `break` seperti `switch`, karena tidak ada "jatuh" ke cabang berikutnya

### Dua aturan penting

**1. Wajib exhaustive (mencakup semua kemungkinan)**
```rust
let x = 3;
match x {
    1 => println!("satu"),
    2 => println!("dua"),
}   // ❌ error[E0004]: non-exhaustive patterns: `i32::MIN..=0_i32` and `3_i32..=i32::MAX` not covered
```
Solusinya, tambahkan `_ => ...`. Inilah kekuatan utama `match`: **tidak mungkin ada kasus yang terlupa**.

**2. Urutan penting**
```rust
match x {
    _ => println!("apa saja"),
    1 => println!("satu"),     // ⚠️ warning: unreachable pattern
}
```
Taruh pola yang **spesifik di atas**, dan `_` **selalu paling bawah**.

### Jenis-jenis pola
```rust
// 1. Beberapa nilai (|)
match n {
    1 | 3 | 5 | 7 | 9 => println!("ganjil kecil"),
    _ => println!("lainnya"),
}

// 2. Range (..=)
match nilai {
    90..=100 => 'A',
    80..=89 => 'B',
    _ => 'C',
}

// 3. Tangkap nilai + guard (if)
match x {
    n if n < 0 => println!("negatif {n}"),
    0 => println!("nol"),
    n => println!("positif {n}"),     // n = tangkap nilainya ke variabel
}

// 4. Tangkap nilai + range (@)
match umur {
    u @ 0..=12 => println!("anak, umur {u}"),
    u @ 13..=17 => println!("remaja, umur {u}"),
    u => println!("dewasa, umur {u}"),
}

// 5. String (String perlu .as_str())
match perintah.as_str() {
    "mulai" => println!("Go!"),
    "keluar" => println!("Bye!"),
    _ => println!("Perintah tidak dikenal"),
}

// 6. Char
match huruf {
    'a' | 'i' | 'u' | 'e' | 'o' => println!("vokal"),
    'a'..='z' => println!("konsonan"),
    _ => println!("bukan huruf kecil"),
}

// 7. Tuple
match titik {
    (0, 0) => println!("pusat"),
    (0, y) => println!("di sumbu y, y = {y}"),
    (x, 0) => println!("di sumbu x, x = {x}"),
    (x, y) => println!("({x}, {y})"),
}

// 8. Arm banyak baris
match n {
    7 => {
        println!("baris 1");
        println!("baris 2");
    }
    _ => (),        // () = tidak melakukan apa-apa
}
```

### FizzBuzz dengan match tuple
```rust
let hasil = match (i % 3, i % 5) {
    (0, 0) => "FizzBuzz".to_string(),
    (0, _) => "Fizz".to_string(),
    (_, 0) => "Buzz".to_string(),
    _ => i.to_string(),
};
```

### ⭐ Kegunaan utama: `Option` dan `Result`
```rust
// Option: ada atau tidak ada
match factorial(value) {
    Some(result) => println!("{value}! = {result}"),   // ambil isinya ke `result`
    None => println!("❌ terlalu besar"),
}

// Result: berhasil atau gagal (pola di number_input)
match text.parse::<i32>() {
    Ok(n) => return n,                              // ambil angkanya ke `n`
    Err(e) => println!("gagal: {e}"),               // gagal: invalid digit found in string
}
```
`Some(result)` dan `Ok(n)` tidak hanya mengecek, tapi juga **membongkar** isinya ke variabel baru (*destructuring*). Lupa menangani `None` → `error[E0004]: non-exhaustive patterns: None not covered`.

### `match` vs `switch`
```javascript
// JavaScript
switch (hari) {
    case 1: nama = "Senin"; break;
    case 2: nama = "Selasa"; break;
    default: nama = "Tidak valid";
}
```
```rust
// Rust
let nama = match hari {
    1 => "Senin",
    2 => "Selasa",
    _ => "Tidak valid",
};
```

| | `switch` (C/JS/PHP) | `match` (Rust) |
|---|---|---|
| `default` | `default:` | `_ =>` |
| Perlu `break` | ✅ Lupa `break` → jatuh ke case berikutnya | ❌ Tidak perlu |
| Wajib mencakup semua kasus | ❌ | ✅ Dicek oleh compiler |
| Range (`1..=9`) | ❌ | ✅ |
| Kondisi tambahan | ❌ | ✅ `n if n < 0 =>` |
| Bisa membongkar isi (`Some(x)`) | ❌ | ✅ |
| Menghasilkan nilai | ❌ | ✅ `let x = match ... ;` |

> 💡 **`match` = `switch` + tanpa `break` + wajib lengkap + bisa menghasilkan nilai + bisa membongkar isi.** Kemampuan membongkar isi ini disebut **pattern matching**.

### Ringkasan pola
| Pola | Contoh | Arti |
|---|---|---|
| Nilai | `1 =>` | Sama dengan 1 |
| Atau | `1 \| 2 =>` | 1 atau 2 |
| Range | `1..=9 =>` | 1 sampai 9 |
| Wildcard | `_ =>` | Selain itu (selalu paling bawah) |
| Tangkap nilai | `n =>` | Apa saja, simpan ke `n` |
| Guard | `n if n < 0 =>` | Pola + kondisi |
| Tangkap + range | `u @ 0..=12 =>` | Range, simpan ke `u` |
| Tuple | `(0, y) =>` | Elemen pertama 0, elemen kedua disimpan ke `y` |
| Option | `Some(x) =>` / `None =>` | Ada / tidak ada |
| Result | `Ok(x) =>` / `Err(e) =>` | Berhasil / gagal |

---

## 5. Looping: Gambaran Umum

Rust punya **3 jenis perulangan**:

| | `loop` | `while` | `for` |
|---|---|---|---|
| Berhenti saat | Ada `break` | Kondisi `false` | Elemen habis |
| Jumlah putaran | Belum pasti | Belum pasti | Sudah diketahui |
| Bisa mengembalikan nilai (`break nilai`) | ✅ | ❌ | ❌ |
| Risiko loop tanpa henti | Ada | Ada | Tidak ada |
| Paling cocok untuk | Menu, input ulang, retry | Selama kondisi benar | Range, array, string, Vec |

---

## 6. `loop`

### Definisi
`loop` mengulang **terus-menerus tanpa henti** sampai dihentikan dengan `break`.

```rust
loop {
    println!("Selamanya!");   // Ctrl+C untuk menghentikan
}
```

### 6.1 Berhenti dengan `break`
```rust
let mut hitung = 0;

loop {
    hitung += 1;
    println!("Putaran {hitung}");
    if hitung == 3 {
        break;
    }
}
```

### 6.2 ⭐ `loop` bisa mengembalikan nilai
```rust
let mut hitung = 0;

let hasil = loop {
    hitung += 1;
    if hitung == 5 {
        break hitung * 10;   // nilai setelah break menjadi hasil loop
    }
};

println!("{hasil}");         // 50
```

### 6.3 Contoh nyata: minta input sampai benar
Pola ini sudah dipakai di `control.rs`:
```rust
fn number_input(prompt: &str) -> i32 {
    loop {
        let text = input(prompt);
        match text.parse::<i32>() {
            Ok(n) => return n,                                  // keluar dari loop dan function
            Err(_) => println!("{text} is not a number. try again"),
        }
    }
}
```

### 6.4 Contoh: menu program
```rust
loop {
    let pilihan = input("1. Mulai  2. Keluar → ");
    match pilihan.as_str() {
        "1" => println!("Mulai!"),
        "2" => break,
        _ => println!("Pilihan tidak ada"),
    }
}
```

---

## 7. `while`

### Definisi
`while` mengulang **selama kondisinya `true`**. Kondisi dicek **sebelum** setiap putaran.

```rust
let mut n = 3;

while n > 0 {
    print!("{n}.. ");
    n -= 1;
}
println!("🚀");   // 3.. 2.. 1.. 🚀
```

> ⚠️ Pastikan kondisinya bisa menjadi `false`. Kalau lupa `n -= 1`, loop **tidak pernah berhenti**.

### 7.1 Contoh: jumlah putaran tidak diketahui
```rust
let mut saldo = 100;
let mut bulan = 0;

while saldo > 0 {
    saldo -= 30;
    bulan += 1;
}

println!("Saldo habis dalam {bulan} bulan");   // 4 bulan
```

### 7.2 Kalau kondisi sudah `false` sejak awal
```rust
let mut x = 10;
while x < 5 {
    println!("Tidak pernah jalan");
}
```

### 7.3 Sekilas: `while let`
Mengulang selama pola masih cocok:
```rust
let mut tumpukan = vec![1, 2, 3];

while let Some(x) = tumpukan.pop() {   // berhenti saat pop() menghasilkan None
    print!("{x} ");                     // 3 2 1
}
```

### `while` vs `loop`
```rust
// Sama persis:
while kondisi { /* ... */ }

loop {
    if !kondisi { break; }
    /* ... */
}
```
Pakai `while` kalau kondisinya bisa ditulis di awal, supaya lebih mudah dibaca.

---

## 8. `for`

### Definisi
`for` mengulang **setiap elemen** dari sesuatu yang bisa diulang (*iterable*): range, array, Vec, atau string.

```rust
for variabel in sesuatu_yang_bisa_diulang {
    // kode
}
```

> 💡 Rust **tidak punya** `for (i = 0; i < n; i++)` seperti C atau JavaScript. `for` di Rust selalu berbentuk `for ... in ...`, dan ini adalah perulangan yang paling sering dan paling aman dipakai.

### 8.1 Range (angka)
| Kode | Hasil | Keterangan |
|---|---|---|
| `for i in 1..4` | `1 2 3` | `..` → angka akhir **tidak** ikut |
| `for i in 1..=4` | `1 2 3 4` | `..=` → angka akhir **ikut** |
| `for i in (1..=4).rev()` | `4 3 2 1` | Mundur |
| `for i in (0..=10).step_by(3)` | `0 3 6 9` | Lompat per 3 |
| `for i in (0..=10).rev().step_by(5)` | `10 5 0` | Mundur sambil lompat |
| `for c in 'a'..='e'` | `a b c d e` | Range huruf |
| `for i in 0..n` | `0` sampai `n-1` | Batasnya boleh berupa variabel |
| `for i in 5..1` | *(tidak jalan)* | Awal > akhir → kosong, **bukan** mundur |

```rust
for i in 1..=5 {
    println!("Putaran ke-{i}");
}

for _ in 0..3 {         // `_` kalau variabelnya tidak dipakai
    println!("Hai");
}
```

### 8.2 Array / Vec
```rust
let buah = ["apel", "jeruk", "mangga"];

// Nilainya saja
for b in buah {
    println!("{b}");
}

// Index + nilai
for (i, b) in buah.iter().enumerate() {
    println!("{}. {}", i + 1, b);      // 1. apel, 2. jeruk, 3. mangga
}
```

> ⚠️ Hindari gaya C seperti ini:
> ```rust
> for i in 0..buah.len() { println!("{}", buah[i]); }   // jalan, tapi tidak idiomatik
> ```
> Pakai `for b in buah` atau `enumerate()`.

### 8.3 Mengubah isi saat diulang
```rust
let mut angka = [1, 2, 3];

for x in &mut angka {     // atau: angka.iter_mut()
    *x *= 10;             // * = ubah nilai yang ditunjuk
}

println!("{angka:?}");    // [10, 20, 30]
```

### 8.4 ⚠️ Jebakan: Vec "habis dipakai" setelah di-loop
```rust
let v = vec![String::from("a"), String::from("b")];

for s in v { }            // v DIPINDAHKAN ke dalam loop
println!("{}", v.len());  // ❌ error: borrow of moved value: `v`
```
Solusinya, **pinjam** dengan `&`:
```rust
for s in &v { }           // ✅ hanya meminjam
println!("{}", v.len());  // ✅ 2
```

| Cara | Tipe `x` | Bisa ubah isi? | Koleksi masih bisa dipakai? |
|---|---|---|---|
| `for x in v` | Nilai asli | – | ❌ (untuk Vec/String) |
| `for x in &v` / `v.iter()` | `&T` (pinjam) | ❌ | ✅ |
| `for x in &mut v` / `v.iter_mut()` | `&mut T` | ✅ | ✅ |

Penjelasan lengkapnya di Fase 2 (Ownership). Untuk sekarang: **kalau masih mau dipakai setelah loop, pakai `&`**.

### 8.5 String
```rust
for c in "Halo".chars() { }                        // per karakter: H a l o
for kata in "saya suka rust".split_whitespace() { } // per kata
for baris in "satu\ndua".lines() { }               // per baris
```
> ⚠️ `for c in "Halo"` tanpa `.chars()` akan error. Harus dipilih mau diulang per apa.

### 8.6 Loop bersarang
```rust
for i in 1..=3 {
    for j in 1..=3 {
        print!("{} ", i * j);
    }
    println!();
}
```
```
1 2 3
2 4 6
3 6 9
```

### 8.7 Sekilas: for + method iterator
```rust
// Dua array sekaligus
let nama = ["Ana", "Budi"];
let nilai = [90, 80];
for (n, s) in nama.iter().zip(nilai.iter()) {
    println!("{n}: {s}");
}

// Hanya yang memenuhi syarat
for x in (1..=10).filter(|x| x % 3 == 0) { }   // 3 6 9

// Ubah dulu sebelum diulang
for x in (1..=3).map(|x| x * x) { }            // 1 4 9

// Loop penjumlahan bisa diganti satu baris
let total: i32 = (1..=100).sum();              // 5050
```
`|x| ...` adalah **closure**, dipelajari di Fase 4.

---

## 9. `break`, `continue` & Label

| Kata kunci | Fungsi |
|---|---|
| `break` | Hentikan loop sepenuhnya |
| `break nilai` | Hentikan `loop` sambil mengembalikan nilai (**hanya untuk `loop`**) |
| `continue` | Lewati sisa kode, langsung ke putaran berikutnya |
| `return` | Keluar dari **function** (otomatis ikut keluar dari semua loop) |

```rust
for i in 1..=10 {
    if i % 2 == 0 { continue; }   // lewati angka genap
    if i > 7 { break; }            // berhenti
    print!("{i} ");                // 1 3 5 7
}
```

### Contoh: cari lalu berhenti
```rust
let arr = [3, 9, 2];
let mut posisi = None;

for (i, &x) in arr.iter().enumerate() {
    if x == 9 {
        posisi = Some(i);
        break;
    }
}
println!("{posisi:?}");   // Some(1)
```

### Label: keluar dari loop paling luar
Tanpa label, `break` hanya menghentikan loop yang **paling dalam**.
```rust
'luar: for i in 1..=3 {
    for j in 1..=3 {
        if i * j == 4 {
            println!("Ketemu {i} x {j}");
            break 'luar;          // hentikan loop 'luar
        }
    }
}
```
- Label diawali tanda kutip satu: `'luar`, `'cari`, `'baris`
- Bisa dipakai di `loop`, `while`, dan `for`
- `continue 'luar;` juga bisa

---

## 9b. Input dari User

Input dari keyboard dibaca lewat **`std::io::stdin()`**.

### Cara paling dasar
```rust
use std::io;

fn main() {
    println!("Siapa nama kamu?");

    let mut nama = String::new();          // 1. siapkan wadah kosong (harus mut)
    io::stdin()
        .read_line(&mut nama)              // 2. isi wadah dengan input user
        .expect("Gagal membaca input");    // 3. hentikan program kalau gagal membaca

    println!("Halo, {}!", nama.trim());    // 4. trim() untuk membuang "\n"
}
```

| Bagian | Arti |
|---|---|
| `use std::io;` | Ambil module input/output dari standard library |
| `String::new()` | Input selalu dibaca sebagai **teks**, jadi wadahnya `String` |
| `&mut nama` | `read_line` **meminjam** wadah dan **mengisinya**, makanya perlu `mut` |
| `.expect("...")` | `read_line` bisa gagal (hasilnya `Result`). Kalau gagal, program berhenti dengan pesan ini |

> ⚠️ **Jebakan 1: input membawa `\n` (Enter).** User mengetik `Apriana` + Enter → isinya `"Apriana\n"`. **Selalu pakai `.trim()`**.

> ⚠️ **Jebakan 2: `read_line` menambah isi, bukan mengganti.** Membaca dua kali ke variabel yang sama menghasilkan `"a\nb\n"`. Panggil `s.clear()` sebelum membaca lagi, atau buat `String::new()` baru di setiap putaran.

### Mengubah input menjadi angka
```rust
let umur: i32 = input.trim().parse().expect("Harus angka!");   // crash kalau user mengetik "abc"
```

**Versi aman dengan `match`:**
```rust
match input.trim().parse::<i32>() {
    Ok(umur) => println!("Umurmu {umur}"),
    Err(_) => println!("❌ Itu bukan angka"),
}
```

**Minta ulang sampai inputnya benar (pola do while):**
```rust
let umur: i32 = loop {
    println!("Umur:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Gagal membaca");

    match input.trim().parse() {
        Ok(n) => break n,                       // keluar dari loop sambil membawa nilai
        Err(_) => println!("❌ Harus angka, coba lagi."),
    }
};
```

Pesan error `parse` bisa ditampilkan dengan `Err(e) => println!("{e}")`:
- `"abc"` → `invalid digit found in string`
- `""` → `cannot parse integer from empty string`

### Prompt di baris yang sama
`print!` (tanpa `ln`) ditahan dulu di buffer. Paksa tampil dengan `flush()`:
```rust
use std::io::{self, Write};   // Write diperlukan untuk flush()

print!("Nama: ");
io::stdout().flush().unwrap();  // "Nama: " tampil sebelum user mengetik
```

### 💡 Function helper (yang dipakai di `control.rs`)
```rust
use std::io::{self, Write};

fn input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    s.trim().to_string()
}

fn input_angka(prompt: &str) -> i32 {
    loop {
        let teks = input(prompt);
        match teks.parse::<i32>() {
            Ok(n) => return n,
            Err(_) => println!("❌ '{teks}' bukan angka, coba lagi."),
        }
    }
}

fn main() {
    let nama = input("Nama: ");
    let umur = input_angka("Umur: ");
    println!("Halo {nama}, umurmu {umur} tahun.");
}
```
```
Nama: Apriana
Umur: abc
❌ 'abc' bukan angka, coba lagi.
Umur: 23
Halo Apriana, umurmu 23 tahun.
```

### Beberapa nilai dalam satu baris
```rust
let baris = input("Masukkan dua angka: ");     // user mengetik: 3 4
let angka: Vec<i32> = baris
    .split_whitespace()                         // pecah per spasi → "3", "4"
    .map(|x| x.parse().unwrap())                // ubah tiap bagian jadi angka
    .collect();                                 // kumpulkan jadi Vec

println!("Jumlah: {}", angka[0] + angka[1]);   // Jumlah: 7
```

### Membaca banyak baris
```rust
use std::io::{self, BufRead};

for baris in io::stdin().lock().lines() {
    let baris = baris.unwrap();
    if baris == "keluar" { break; }
    println!("> {baris}");
}
```
`read_line` mengembalikan jumlah byte yang dibaca. Kalau hasilnya **0**, input sudah habis (Ctrl+D).

### Ringkasan
| Kebutuhan | Kode |
|---|---|
| Baca satu baris | `io::stdin().read_line(&mut s)` |
| Buang Enter dan spasi | `s.trim()` |
| Teks → angka | `s.trim().parse::<i32>()` |
| Tangani input salah | `match ... { Ok(n) => ..., Err(_) => ... }` |
| Minta ulang | `loop { ... break n; }` |
| Prompt di baris yang sama | `print!` + `io::stdout().flush()` |
| Kosongkan wadah | `s.clear()` |
| Beberapa nilai di satu baris | `split_whitespace()` + `parse()` |

> 📝 `unwrap()` dan `expect()` boleh dipakai untuk sekarang. Di Fase 3 kamu akan belajar menangani error tanpa keduanya.

---

## 10. Error yang Sering Muncul

| Error | Penyebab | Solusi |
|---|---|---|
| `E0308: mismatched types, expected bool` | `if x { }` dengan `x` berupa angka | Tulis kondisinya: `if x != 0 { }` |
| `E0317: if may be missing an else clause` | `if` dipakai sebagai nilai tapi tidak ada `else` | Tambahkan `else` |
| `E0308: if and else have incompatible types` | Cabang `if` dan `else` bertipe berbeda | Samakan tipenya |
| `E0571: break with value from a for loop` | `break nilai` di dalam `for` atau `while` | Pakai `loop`, atau simpan ke variabel `mut` |
| `E0004: non-exhaustive patterns` | `match` belum mencakup semua kemungkinan | Tambahkan `_ => ...` |
| `borrow of moved value` | Vec/String dipakai setelah `for x in v` | Pakai `for x in &v` |
| Program tidak berhenti | Kondisi `while` selalu `true` atau `loop` tanpa `break` | Pastikan variabel kondisinya berubah. Tekan Ctrl+C untuk menghentikan |

---

## 11. Rangkuman

- [ ] Kondisi `if` **harus `bool`** dan tidak perlu kurung `()`
- [ ] Kurung kurawal `{}` **wajib**, walaupun isinya 1 baris
- [ ] `else if` dicek berurutan dari atas, jadi urutannya penting
- [ ] `if` adalah expression: `let x = if a { 1 } else { 2 };`
- [ ] If expression wajib punya `else`, dan semua cabangnya bertipe sama
- [ ] `match` untuk membandingkan satu nilai dengan banyak pola, wajib exhaustive
- [ ] `loop` mengulang tanpa henti sampai `break`, dan bisa `break nilai`
- [ ] `while` mengulang selama kondisinya `true`
- [ ] `for` mengulang setiap elemen dan paling aman
- [ ] `1..5` tidak termasuk 5, `1..=5` termasuk 5
- [ ] Pakai `for x in &v` kalau `v` masih mau dipakai setelah loop
- [ ] `continue` melewati putaran, `break` menghentikan loop
- [ ] Label `'nama:` untuk keluar dari loop bersarang

---

## 12. Challenge

### 🟢 1. Kalkulator Nilai
Input nilai 0–100, lalu tampilkan grade:
| Nilai | Grade |
|---|---|
| 90–100 | A |
| 80–89 | B |
| 70–79 | C |
| 60–69 | D |
| < 60 | E |

Nilai di luar 0–100 → tampilkan `Nilai tidak valid`. Buat **dua versi**: dengan `if else` dan dengan `match`.

### 🟢 2. Tabel Perkalian
Input sebuah angka, lalu cetak tabel perkalian 1 sampai 10 dengan `for`:
```
Angka: 7
7 x 1 = 7
7 x 2 = 14
...
7 x 10 = 70
```

### 🟢 3. Hitung Mundur
Input angka, lalu hitung mundur dengan **`while`** sampai 0, kemudian cetak `🚀 Meluncur!`

### 🟡 4. Segitiga Bintang
```
Tinggi: 4
*
**
***
****
```
⭐ Bonus: versi terbalik dan piramida rata tengah.

💡 Hint: `"*".repeat(i)`. Untuk piramida: `" ".repeat(tinggi - i)` + `"*".repeat(2 * i - 1)`.

### 🟡 5. Statistik Nilai
Dari `let nilai = [78, 92, 65, 88, 70, 95, 60];`, **pakai `for`** (jangan `.sum()` atau `.max()`) untuk menghitung:
- Total dan rata-rata (`f64`, 2 angka di belakang koma)
- Nilai tertinggi dan terendah
- Jumlah yang lulus (≥ 70)

### 🟡 6. Hitung Huruf
Input sebuah kalimat, lalu hitung jumlah huruf vokal, konsonan, angka, dan spasi.

### 🔴 Boss: Menu Kalkulator
Program dengan menu yang **terus berulang** (pakai `loop`) sampai user memilih keluar:
```
=== KALKULATOR ===
1. Tambah
2. Kurang
3. Kali
4. Bagi
5. Keluar
Pilih: 4
Angka pertama: 10
Angka kedua: 0
❌ Tidak bisa membagi dengan nol
```
Syarat:
- Pilihan menu memakai `match`
- Input yang bukan angka **tidak boleh** membuat crash (pakai `number_input`)
- Pembagian dengan nol ditangani
- Saat keluar, tampilkan berapa kali kalkulator dipakai

### ✍️ Mini Quiz
1. Apa hasil `if 5 > 3 && 2 > 4 { "a" } else { "b" }`?
2. Kenapa `let x = if true { 1 };` error?
3. Berapa kali `println!` dijalankan pada `for i in 3..3 { println!("{i}"); }`?
4. Apa beda `break` di `loop` dengan `break` di `for`?
5. Apa isi variabel `hasil`?
   ```rust
   let mut n = 1;
   let hasil = loop {
       n *= 2;
       if n > 20 { break n; }
   };
   ```

**Jawaban:**
> 1. _..._
> 2. _..._
> 3. _..._
> 4. _..._
> 5. _..._
