# 🦀 Day 11: String Manipulation, Formatting & Closure

> **Target hari ini:** kamu bisa membongkar, mencari, mengubah, dan menyusun teks dengan lancar, bisa mencetak data dalam bentuk tabel yang rapi (struk, rapor, laporan), dan paham **closure**: function kecil tanpa nama yang bisa membawa "bekal" dari sekitarnya.
>
> ⏱️ Perkiraan waktu: 4–5 jam. Hari ini sedang (🟡), tapi materinya banyak. Kalau capek, pecah jadi 2 hari: bagian 1–2 hari ini, bagian 3 dan challenge besok.

## Daftar Isi
1. [String Manipulation](#1-string-manipulation)
2. [Formatting](#2-formatting)
3. [Closure](#3-closure)
4. [Rangkuman](#4-rangkuman)
5. [Challenge](#5-challenge)

---

## 1. String Manipulation

### 🤔 Apa itu?
**String manipulation** artinya **mengolah teks**: memecah, mencari, mengganti, memotong, membalik, dan menyusun ulang teks.

Di Day 4 kamu sudah kenal dasar-dasarnya: `String` vs `&str`, `push_str`, `format!`, `trim`, `contains`, `replace`, `to_uppercase`, dan jebakan `len()` (byte) vs `chars().count()` (huruf). Di Day 7 kamu belajar memotong teks dengan slice `&teks[0..3]`. Hari ini kita masuk lebih dalam.

Bayangkan teks sebagai **untaian manik-manik** di seutas tali:
```
 K   a   f   é   🦀
[■] [■] [■] [■■] [■■■■]   ← tiap manik (huruf) ukurannya bisa beda
```
- Kadang kamu ingin melihat **manik satu per satu** (huruf).
- Kadang kamu ingin **memotong talinya** di tempat tertentu (split).
- Kadang kamu ingin **mencari** manik berwarna tertentu (find).
- Kadang kamu ingin **merangkai ulang** (replace, reverse, join).

Semua itu ada method-nya. Kuncinya satu: ingat bahwa satu huruf bisa memakai **lebih dari 1 byte** (UTF-8, Day 4). Banyak jebakan hari ini berasal dari situ.

> 💡 Hampir semua method di bagian ini bisa dipakai pada `&str` **maupun** `String`. Method yang **mengubah isi** (seperti `insert`, `pop`, `clear`) hanya bisa dipakai pada `String` yang `mut`.

### 1.1 Melihat isi teks satu per satu: `chars`, `bytes`, `char_indices`

#### `chars()`: huruf demi huruf
```rust
fn main() {
    let kata = "Kafé🦀";

    for c in kata.chars() {
        println!("{c}");
    }
}
```
Output:
```
K
a
f
é
🦀
```
`chars()` memberikan teks **satu karakter (`char`) setiap kali**. Sesuatu yang memberikan isi satu per satu seperti ini disebut **iterator**. Anggap saja iterator itu seperti **petugas loket** yang memanggil antrean: "nomor berikutnya... berikutnya...". Iterator akan dibahas tuntas di Day 12. Hari ini cukup tahu bahwa iterator bisa dipakai di `for`, dan punya beberapa method berguna seperti `.count()` (menghitung) dan `.rev()` (membalik urutan).

#### `bytes()`: byte demi byte
```rust
fn main() {
    let kata = "Kafé🦀";

    for b in kata.bytes() {
        print!("{b} ");
    }
    println!();
    println!("Jumlah byte: {}", kata.len());
}
```
Output:
```
75 97 102 195 169 240 159 166 128 
Jumlah byte: 9
```
Setiap byte adalah angka `u8` (0 sampai 255). Huruf `K`, `a`, `f` masing-masing 1 byte (`75`, `97`, `102`). Huruf `é` butuh 2 byte (`195 169`), dan 🦀 butuh 4 byte (`240 159 166 128`).

Kapan memakai `bytes()`? Jarang, biasanya hanya kalau kamu yakin teksnya ASCII (huruf Inggris biasa, angka, tanda baca) dan butuh kecepatan. Untuk teks dari manusia, pakai `chars()`.

#### `char_indices()`: huruf beserta posisinya
```rust
fn main() {
    let kata = "Kafé🦀!";

    for (posisi, c) in kata.char_indices() {
        println!("byte ke-{posisi}: {c}");
    }
}
```
Output:
```
byte ke-0: K
byte ke-1: a
byte ke-2: f
byte ke-3: é
byte ke-5: 🦀
byte ke-9: !
```
Perhatikan lompatannya: setelah `é` di byte ke-3, huruf berikutnya ada di byte ke-**5** (karena `é` makan 2 byte), lalu `!` di byte ke-**9** (karena 🦀 makan 4 byte).

Setiap putaran memberikan **tuple** `(posisi, huruf)` (tuple dari Day 3), yang langsung kita bongkar menjadi dua variable di `for (posisi, c) in ...`. Posisi ini adalah **posisi byte**, jadi aman dipakai untuk slice `&kata[..posisi]`.

| Method | Memberikan | Tipe tiap isi | Cocok untuk |
|---|---|---|---|
| `chars()` | Huruf demi huruf | `char` | Hampir semua kebutuhan |
| `bytes()` | Byte demi byte | `u8` | Data ASCII, kebutuhan teknis |
| `char_indices()` | Posisi byte dan huruf | `(usize, char)` | Butuh posisi untuk memotong teks |

#### Contoh: menghitung jenis karakter
`char` punya banyak method untuk mengecek jenisnya:
```rust
fn main() {
    let kalimat = "Rust 2024 itu Seru!";
    let mut huruf = 0;
    let mut angka = 0;
    let mut spasi = 0;
    let mut kapital = 0;

    for c in kalimat.chars() {
        if c.is_alphabetic() {
            huruf += 1;
        }
        if c.is_ascii_digit() {
            angka += 1;
        }
        if c.is_whitespace() {
            spasi += 1;
        }
        if c.is_uppercase() {
            kapital += 1;
        }
    }

    println!("Huruf   : {huruf}");
    println!("Angka   : {angka}");
    println!("Spasi   : {spasi}");
    println!("Kapital : {kapital}");
}
```
Output:
```
Huruf   : 11
Angka   : 4
Spasi   : 3
Kapital : 2
```

| Method `char` | `true` kalau... |
|---|---|
| `is_alphabetic()` | Huruf (termasuk `é`) |
| `is_ascii_digit()` | Angka `0` sampai `9` |
| `is_alphanumeric()` | Huruf **atau** angka |
| `is_whitespace()` | Spasi, tab, atau baris baru |
| `is_uppercase()` / `is_lowercase()` | Huruf besar / huruf kecil |
| `is_ascii_punctuation()` | Tanda baca seperti `!`, `,`, `?` |

### 1.2 Memecah teks: `split`, `split_whitespace`, `lines`, `split_once`

#### `split`: potong di setiap pemisah
```rust
fn main() {
    let belanja = "telur,beras,gula,kopi";

    for barang in belanja.split(',') {
        println!("- {barang}");
    }
}
```
Output:
```
- telur
- beras
- gula
- kopi
```
Pemisahnya boleh satu `char` (`','`) atau teks (`", "`). Hasil setiap potongan adalah `&str` yang **meminjam** dari teks aslinya, jadi tidak ada teks baru yang dibuat.

#### ⚠️ `split(' ')` vs `split_whitespace()`
Ini jebakan yang sangat sering terjadi:
```rust
fn main() {
    let kalimat = "  saya   suka  rust ";

    println!("Pakai split(' '):");
    for potong in kalimat.split(' ') {
        println!("[{potong}]");
    }

    println!("Pakai split_whitespace():");
    for kata in kalimat.split_whitespace() {
        println!("[{kata}]");
    }

    println!("Jumlah kata: {}", kalimat.split_whitespace().count());
}
```
Output:
```
Pakai split(' '):
[]
[]
[saya]
[]
[]
[suka]
[]
[rust]
[]
Pakai split_whitespace():
[saya]
[suka]
[rust]
Jumlah kata: 3
```
`split(' ')` memotong **tepat di setiap spasi**. Kalau ada dua spasi berdampingan, di antara keduanya ada potongan **kosong** `[]`. Sedangkan `split_whitespace()` menganggap spasi berapa pun (termasuk tab dan baris baru) sebagai satu pemisah, dan membuang potongan kosong.

> 💡 Untuk memecah kalimat menjadi kata, hampir selalu pakai `split_whitespace()`. Pakai `split(' ')` hanya kalau kamu yakin pemisahnya tepat satu spasi.

#### `lines`: potong per baris
```rust
fn main() {
    let catatan = "Beli kopi\n\nBayar listrik\nTelepon Budi";

    let mut terisi = 0;
    for baris in catatan.lines() {
        println!("> {baris}");
        if !baris.is_empty() {
            terisi += 1;
        }
    }
    println!("Total baris : {}", catatan.lines().count());
    println!("Baris terisi: {terisi}");
}
```
Output:
```
> Beli kopi
> 
> Bayar listrik
> Telepon Budi
Total baris : 4
Baris terisi: 3
```
`\n` adalah tanda "pindah baris" (Day 1). `lines()` memotong di setiap `\n` dan **membuang** `\n`-nya, jadi kamu tidak perlu `trim()` untuk itu. Baris kosong tetap dihitung sebagai satu baris.

#### `split_once`: potong jadi dua, di pemisah pertama
Sering kali data berbentuk `kunci=nilai` atau `jam:menit`. `split_once` memotong **hanya sekali**, dan hasilnya `Option` (Day 10), karena pemisahnya bisa saja tidak ada:
```rust
fn main() {
    let data = "nama=Komang Apriana";

    match data.split_once('=') {
        Some((kunci, nilai)) => {
            println!("Kunci: {kunci}");
            println!("Nilai: {nilai}");
        }
        None => println!("Tidak ada tanda ="),
    }

    let rusak = "nama Komang";
    println!("{:?}", rusak.split_once('='));

    let jam = "07:30:15";
    println!("{:?}", jam.split_once(':'));
}
```
Output:
```
Kunci: nama
Nilai: Komang Apriana
None
Some(("07", "30:15"))
```
Isinya `Some((kiri, kanan))`: tuple berisi bagian sebelum dan sesudah pemisah. Perhatikan `"07:30:15"`: yang dipotong hanya `:` **pertama**. Ada juga `rsplit_once` yang memotong di pemisah **terakhir** (huruf `r` = *reverse*, dari belakang), cocok untuk nama file: `"data.backup.csv".rsplit_once('.')` menghasilkan `Some(("data.backup", "csv"))`.

### 1.3 Mencari: `find`, `rfind`, `starts_with`, `ends_with`, `strip_prefix`, `strip_suffix`

#### `find` dan `rfind`: di mana letaknya?
`contains` (Day 4) hanya menjawab "ada atau tidak". `find` menjawab "ada di **posisi byte** berapa":
```rust
fn main() {
    let email = "komang.apriana@gmail.com";

    println!("{:?}", email.find('@'));
    println!("{:?}", email.find('.'));
    println!("{:?}", email.rfind('.'));
    println!("{:?}", email.find("gmail"));
    println!("{:?}", email.find('#'));
}
```
Output:
```
Some(14)
Some(6)
Some(20)
Some(15)
None
```
- `find` mencari dari **depan** dan memberi posisi kemunculan **pertama**.
- `rfind` mencari dari **belakang** dan memberi posisi kemunculan **terakhir**.
- Hasilnya `Option<usize>`: `Some(posisi)` kalau ketemu, `None` kalau tidak.

Karena hasilnya `Option`, kita bongkar dengan `match` (atau `if let`) sebelum dipakai:
```rust
fn main() {
    let email = "komang@gmail.com";

    match email.find('@') {
        Some(posisi) => {
            let nama = &email[..posisi];
            let domain = &email[posisi + 1..];
            println!("Nama  : {nama}");
            println!("Domain: {domain}");
        }
        None => println!("Email tidak valid"),
    }
}
```
Output:
```
Nama  : komang
Domain: gmail.com
```
`posisi + 1` dipakai supaya `@` tidak ikut masuk ke domain. Ini aman karena `@` pasti 1 byte.

#### `starts_with` dan `ends_with`
Sudah kamu kenal dari Day 4: menghasilkan `bool`. Contoh: `"laporan.pdf".ends_with(".pdf")` bernilai `true`.

#### `strip_prefix` dan `strip_suffix`: cek **sekaligus** buang
Sering kita ingin: "kalau teks diawali X, ambil sisanya". Daripada `starts_with` lalu memotong manual, pakai `strip_prefix`:
```rust
fn main() {
    let perintah = "/tambah beli kopi";

    if let Some(sisa) = perintah.strip_prefix("/tambah ") {
        println!("Menambah todo: {sisa}");
    }

    let file = "laporan.txt";
    println!("{:?}", file.strip_suffix(".txt"));
    println!("{:?}", file.strip_suffix(".pdf"));

    let harga = "Rp50000";
    let angka = harga.strip_prefix("Rp").unwrap_or(harga);
    println!("{angka}");
}
```
Output:
```
Menambah todo: beli kopi
Some("laporan")
None
50000
```
- `strip_prefix(x)`: kalau diawali `x`, hasilnya `Some(sisa)`. Kalau tidak, `None`.
- `strip_suffix(x)`: sama, tapi untuk **akhiran**.
- `unwrap_or(harga)` (Day 10): "kalau `None`, pakai teks aslinya saja".

> 💡 Pola `if let Some(sisa) = teks.strip_prefix("/perintah ")` akan sangat berguna di Day 13 (Parser Perintah) dan saat membuat aplikasi command line.

### 1.4 Mengubah teks: `replace`, `replacen`, kapital, `repeat`, membalik

Semua method di bagian ini **tidak mengubah** teks asli. Mereka membuat `String` **baru**.

#### `replace` vs `replacen`
```rust
fn main() {
    let teks = "ha ha ha ha";

    println!("{}", teks.replace("ha", "hi"));
    println!("{}", teks.replacen("ha", "hi", 1));
    println!("{}", teks.replacen("ha", "hi", 2));
    println!("{}", teks.replace(' ', ""));
}
```
Output:
```
hi hi hi hi
hi ha ha ha
hi hi ha ha
hahahaha
```
- `replace(a, b)`: ganti **semua** `a` dengan `b`.
- `replacen(a, b, n)`: ganti hanya `n` kemunculan **pertama**.
- Mengganti dengan `""` artinya **menghapus**. `replace(' ', "")` membuang semua spasi.

#### Huruf besar di awal kata (kapital)
`to_uppercase()` mengubah **semua** huruf. Bagaimana kalau hanya huruf **pertama**? Rust tidak punya method bawaan untuk ini, jadi kita buat sendiri:
```rust
fn kapital(kata: &str) -> String {
    let mut huruf = kata.chars();
    match huruf.next() {
        Some(pertama) => format!("{}{}", pertama.to_uppercase(), huruf.as_str()),
        None => String::new(),
    }
}

fn main() {
    println!("{}", kapital("komang"));
    println!("{}", kapital("ébé"));
    println!("{:?}", kapital(""));
    println!("{}", kapital("b"));
}
```
Output:
```
Komang
Ébé
""
B
```
Membedah kodenya:

| Kode | Arti |
|---|---|
| `let mut huruf = kata.chars();` | Siapkan "petugas loket" yang akan memberikan huruf satu per satu. Harus `mut` karena posisinya akan maju |
| `huruf.next()` | "Huruf berikutnya, tolong!" Hasilnya `Option<char>`: `Some(huruf)`, atau `None` kalau teks kosong |
| `pertama.to_uppercase()` | Huruf pertama dijadikan besar. Hasilnya bisa dicetak dengan `{}` |
| `huruf.as_str()` | **Sisa** teks yang belum diambil, sebagai `&str` |
| `None => String::new()` | Teks kosong tetap kosong, tidak panic |

> 💡 Kenapa `to_uppercase()` pada `char` tidak langsung menghasilkan `char`? Karena ada huruf yang kalau dibesarkan menjadi **dua** huruf. Contohnya huruf Jerman `ß` menjadi `SS`. Rust jujur soal ini, jadi hasilnya bisa lebih dari satu huruf.

#### `repeat`: ulangi teks
```rust
fn main() {
    let garis = "=".repeat(20);
    println!("{garis}");
    println!("{}", "ab".repeat(3));

    let kata = "kasur";
    let balik: String = kata.chars().rev().collect();
    println!("{kata} -> {balik}");

    let emoji = "Rust🦀";
    println!("{}", emoji.chars().rev().collect::<String>());

    let kata2 = "katak";
    let palindrom = kata2 == kata2.chars().rev().collect::<String>();
    println!("{kata2} palindrom? {palindrom}");
}
```
Output:
```
====================
ababab
kasur -> rusak
🦀tsuR
katak palindrom? true
```

#### Membalik teks: `chars().rev().collect()`
Baca rantai `kata.chars().rev().collect()` dari kiri ke kanan:

| Langkah | Arti |
|---|---|
| `kata.chars()` | Ambil huruf satu per satu: `k`, `a`, `s`, `u`, `r` |
| `.rev()` | Balik urutannya: `r`, `u`, `s`, `a`, `k` (*reverse*) |
| `.collect()` | Kumpulkan kembali menjadi satu wadah |

`collect()` bisa mengumpulkan ke banyak jenis wadah, jadi Rust perlu diberi tahu wadahnya apa. Ada dua cara (sama seperti `parse` di Day 5):
- Tulis tipe di variable: `let balik: String = ...collect();`
- Pakai turbofish 🐟: `...collect::<String>()`

Karena kita membalik **huruf** (bukan byte), emoji 🦀 tetap utuh.

> 💡 **Palindrom** adalah kata yang dibaca dari depan dan belakang sama: `katak`, `kodok`, `malam`. Cara mengeceknya cukup bandingkan teks dengan versi baliknya.

### 1.5 Mengedit `String`: `insert`, `insert_str`, `remove`, `pop`, `truncate`, `clear`
Method-method ini **mengubah isi `String` itu sendiri**, jadi variable-nya wajib `mut`.
```rust
fn main() {
    let mut s = String::from("Hal dunia");
    println!("{s}");

    s.insert(3, 'o');
    println!("{s}");

    s.insert_str(0, ">> ");
    println!("{s}");

    let dibuang = s.remove(0);
    println!("{s}   (yang dibuang: {dibuang:?})");

    let terakhir = s.pop();
    println!("{s}   (pop: {terakhir:?})");

    s.truncate(6);
    println!("{s:?}");

    s.clear();
    println!("{s:?} kosong? {}", s.is_empty());
    println!("{:?}", s.pop());
}
```
Output:
```
Hal dunia
Halo dunia
>> Halo dunia
> Halo dunia   (yang dibuang: '>')
> Halo duni   (pop: Some('a'))
"> Halo"
"" kosong? true
None
```

| Method | Fungsi | Hasil |
|---|---|---|
| `insert(i, c)` | Sisipkan satu `char` di posisi byte `i` | Tidak ada |
| `insert_str(i, "teks")` | Sisipkan teks di posisi byte `i` | Tidak ada |
| `remove(i)` | Buang huruf di posisi byte `i` | `char` yang dibuang |
| `pop()` | Buang huruf **terakhir** | `Option<char>` (`None` kalau kosong) |
| `truncate(n)` | Potong, sisakan `n` byte pertama | Tidak ada |
| `clear()` | Kosongkan semuanya | Tidak ada |

Bandingkan dengan `push` dan `push_str` (Day 4) yang menambah di **akhir**: `insert` dan `insert_str` bisa menambah di **mana saja**.

#### ⚠️ Posisi harus di batas huruf
Semua posisi di atas adalah posisi **byte**. Kalau posisinya jatuh di **tengah** huruf yang memakai beberapa byte, program **panic** (berhenti mendadak):
```rust
fn main() {
    let mut kata = String::from("Kafé");
    kata.remove(4);
    println!("{kata}");
}
```
Hasil `cargo run`:
```
thread 'main' (12345) panicked at src/main.rs:3:10:
start byte index 4 is not a char boundary; it is inside 'é' (bytes 3..5 of string)
```
`é` menempati byte 3 dan 4, jadi byte 4 adalah "tengah huruf". Pesan errornya sangat jelas: posisi 4 ada **di dalam** `é`. Kalau kamu butuh posisi yang aman, ambil dari `find` atau `char_indices`, jangan ditebak.

### 1.6 `capacity` vs `len`, dan `String::with_capacity`
Ingat Day 4: isi `String` disimpan di **heap**. Rust memesan tempat di heap **sedikit lebih besar** dari yang dibutuhkan, supaya saat kamu `push_str`, tidak perlu pindah tempat setiap kali.

Analogi: **memesan meja di restoran**. Kamu datang berdua, tapi memesan meja untuk 6 orang karena teman-temanmu akan menyusul. Jumlah orang yang sudah duduk adalah `len`, jumlah kursi yang dipesan adalah `capacity`. Selama kursi cukup, tidak perlu pindah meja. Kalau rombongan melebihi 6 orang, semua harus **pindah** ke meja yang lebih besar, dan itu merepotkan (lambat).

```rust
fn main() {
    let mut s = String::with_capacity(20);
    println!("len = {}, capacity = {}", s.len(), s.capacity());

    s.push_str("Halo Komang");
    println!("len = {}, capacity = {}", s.len(), s.capacity());

    s.push_str(", apa kabar?");
    println!("len = {}, cukup? {}", s.len(), s.capacity() >= s.len());
}
```
Output:
```
len = 0, capacity = 20
len = 11, capacity = 20
len = 23, cukup? true
```
- `String::with_capacity(20)`: buat `String` kosong yang **sudah memesan** 20 byte.
- Setelah `"Halo Komang"` (11 byte), kapasitas masih cukup, jadi tidak ada pindahan.
- Setelah total 23 byte, kapasitas 20 tidak cukup. Rust otomatis pindah ke tempat yang lebih besar. Berapa persisnya tidak dijamin, yang pasti selalu `capacity >= len`.

> 💡 `with_capacity` hanya soal **kecepatan**, bukan soal benar atau salah. Pakai kalau kamu sudah tahu kira-kira panjang akhirnya, misalnya saat menyusun laporan panjang di dalam loop. Untuk program kecil, `String::new()` sudah cukup.

### 1.7 Menggabungkan banyak teks: `join` dan `concat`
Kalau teksnya ada di dalam **array**, ada cara cepat untuk menggabungkannya:
```rust
fn main() {
    let buah = ["apel", "jeruk", "mangga"];

    println!("{}", buah.join(", "));
    println!("{}", buah.join(" | "));
    println!("{}", buah.concat());

    let tanggal = ["2026", "12", "12"];
    println!("{}", tanggal.join("-"));

    let nama = [String::from("Komang"), String::from("Apriana")];
    println!("{}", nama.join(" "));
}
```
Output:
```
apel, jeruk, mangga
apel | jeruk | mangga
apeljerukmangga
2026-12-12
Komang Apriana
```
- `join(pemisah)`: gabungkan, **sisipkan** pemisah di antara setiap isi (tidak di awal dan tidak di akhir).
- `concat()`: gabungkan **tanpa** pemisah.
- Bisa untuk array berisi `&str` maupun `String`.

`join` hanya bisa untuk array berisi **teks**. Untuk array angka seperti `[80, 90, 75]`, compiler menolak (`the method join exists for array ..., but its trait bounds were not satisfied`). Angkanya harus diubah menjadi teks dulu (Day 12 punya cara yang rapi untuk ini).

### 1.8 Angka ke teks dan teks ke angka: `to_string` dan `parse`
```rust
fn main() {
    let umur = 21;
    let teks = umur.to_string();
    println!("{teks} punya {} karakter", teks.len());

    let harga = 12.5;
    println!("{}", harga.to_string() + " ribu");

    let input = " 42 ";
    let angka: i32 = input.trim().parse().expect("harus angka");
    println!("{}", angka * 2);

    for coba in ["100", "-7", "3.5", "abc", ""] {
        match coba.parse::<i32>() {
            Ok(n) => println!("{coba:?} -> angka {n}"),
            Err(_) => println!("{coba:?} -> bukan i32"),
        }
    }

    let pecahan: f64 = "3.5".parse().expect("harus angka");
    println!("{pecahan}");
}
```
Output:
```
21 punya 2 karakter
12.5 ribu
84
"100" -> angka 100
"-7" -> angka -7
"3.5" -> bukan i32
"abc" -> bukan i32
"" -> bukan i32
3.5
```
- **Angka ke teks**: `.to_string()`. Semua tipe yang bisa dicetak dengan `{}` (punya trait `Display`, Day 9) otomatis punya `.to_string()`. Cara lain: `format!("{umur}")`.
- **Teks ke angka**: `.parse()`. Kamu sudah memakainya di Day 5 dengan `.expect(...)`.

`parse` bisa gagal (`"abc"` bukan angka), jadi hasilnya bukan langsung angka, melainkan **`Result`**. `Result` mirip `Option` (Day 10), bedanya:

| | Berhasil | Gagal |
|---|---|---|
| `Option` | `Some(nilai)` | `None` (tidak ada alasan) |
| `Result` | `Ok(nilai)` | `Err(alasan)` (ada keterangan kenapa gagal) |

Dengan `match` seperti contoh di atas, program **tidak panic** saat teksnya bukan angka. `Err(_)` artinya "gagal, alasannya tidak penting buat kita". `Result` akan dibahas tuntas di Day 13.

> 💡 Perhatikan `"3.5"` gagal di-`parse` menjadi `i32` (bilangan bulat), tapi berhasil menjadi `f64`. Tipe tujuannya menentukan teks apa yang dianggap sah.

### 1.9 Membandingkan tanpa peduli huruf besar/kecil
```rust
fn main() {
    let jawaban = "YA";

    println!("{}", jawaban == "ya");
    println!("{}", jawaban.eq_ignore_ascii_case("ya"));
    println!("{}", jawaban.to_lowercase() == "ya");
    println!("{}", "Rust".eq_ignore_ascii_case("RUST"));
}
```
Output:
```
false
true
true
true
```
- `==` membedakan huruf besar dan kecil: `"YA"` tidak sama dengan `"ya"`.
- `eq_ignore_ascii_case` menganggap keduanya sama, **tanpa** membuat `String` baru. Cocok untuk input user seperti "main lagi? (ya/tidak)".
- `to_lowercase() == ...` juga bisa, tapi membuat `String` baru dulu. Kelebihannya: bekerja juga untuk huruf non-ASCII seperti `É`.

### 1.10 Mengingat lagi: memotong dengan aman pakai `get`
Di Day 7 kamu memotong teks dengan `&teks[a..b]`. Kalau batasnya jatuh di tengah huruf, program **panic**:
```rust
fn main() {
    let kata = "Kafé";
    let potong = &kata[0..4];
    println!("{potong}");
}
```
Hasil `cargo run`:
```
thread 'main' (12345) panicked at src/main.rs:3:23:
end byte index 4 is not a char boundary; it is inside 'é' (bytes 3..5 of string)
```
Versi amannya adalah `get`, yang menghasilkan `Option`:
```rust
fn main() {
    let kata = "Kafé";

    println!("{:?}", kata.get(0..3));
    println!("{:?}", kata.get(0..4));
    println!("{:?}", kata.get(0..5));
    println!("{:?}", kata.get(0..10));

    let potong = kata.get(0..4).unwrap_or("?");
    println!("{potong}");
}
```
Output:
```
Some("Kaf")
None
Some("Kafé")
None
?
```
`get` memberi `None` kalau batasnya di tengah huruf **atau** melebihi panjang teks. Tidak ada panic.

> 💡 Aturan praktis: kalau posisi potongnya berasal dari `find`, `char_indices`, atau kamu yakin teksnya ASCII, `&teks[a..b]` aman. Kalau posisinya dari tempat lain (misalnya input user), pakai `get`.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / akibat | Perbaikan |
|---|---|---|
| `let (k, v) = data.split_once('=');` | `error[E0308]: mismatched types`, expected Option, found tuple | Hasilnya `Option`. Bongkar dengan `match` atau `if let Some((k, v)) = ...` |
| `let posisi = email.find('@');` lalu `&email[..posisi]` | `error[E0277]: the type str cannot be indexed by RangeTo<Option<usize>>` | `posisi` masih `Option`. Bongkar dulu dengan `match` |
| `let balik = kata.chars().rev().collect();` | `error[E0283]: type annotations needed` | Beri tipe: `let balik: String = ...` |
| `let angka = "42".parse().expect("..");` | `error[E0284]: type annotations needed` | `let angka: i32 = ...` atau `parse::<i32>()` |
| `s.insert(0, "Hai ");` | `error[E0308]: mismatched types`, expected char, found &str | `insert` untuk satu `char`. Untuk teks pakai `insert_str` |
| `[80, 90].join(", ")` | `error[E0599]: the method join exists ... but its trait bounds were not satisfied` | `join` hanya untuk array teks |
| `kata.remove(4)` pada `"Kafé"` | Panic: `byte index 4 is not a char boundary` | Ambil posisi dari `find` atau `char_indices` |
| `kalimat.split(' ')` untuk menghitung kata | Tidak error, tapi muncul potongan kosong dan jumlahnya salah | Pakai `split_whitespace()` |
| Mengira `replace` mengubah teks asli | Tidak error, tapi teks asli tidak berubah | Simpan hasilnya: `let baru = teks.replace(...)` |

Contoh pesan error lengkap untuk `split_once`:
```
error[E0308]: mismatched types
 --> src/main.rs:3:9
  |
3 |     let (kunci, nilai) = data.split_once('=');
  |         ^^^^^^^^^^^^^^   -------------------- this expression has type `Option<(&str, &str)>`
  |         |
  |         expected `Option<(&str, &str)>`, found `(_, _)`
  |
  = note: expected enum `Option<(&str, &str)>`
            found tuple `(_, _)`
help: try wrapping the pattern in `Some`
  |
3 |     let Some((kunci, nilai)) = data.split_once('=');
  |         +++++              +
```
Bagian `help` menyarankan `let Some(...) = ...`, tapi itu belum cukup: compiler akan minta kamu menulis apa yang terjadi kalau hasilnya `None`. Untuk sekarang, `match` atau `if let` adalah pilihan yang paling jelas.

### ✍️ Latihan mini
1. Dari `let kalimat = "Belajar Rust itu menyenangkan sekali";`, cetak setiap kata di baris sendiri beserta jumlah hurufnya, misalnya `Belajar (7)`.
2. Dari `let jam = "14:05";`, pakai `split_once` dan `parse` untuk mendapatkan jam dan menit sebagai angka `u32`, lalu cetak total menitnya sejak tengah malam (`845`).
3. Buat function `adalah_palindrom(kata: &str) -> bool` yang **tidak** peduli huruf besar/kecil (`"Katak"` dihitung palindrom). Tulis 3 unit test.
4. Dari `let nama_file = "foto_liburan.jpeg";`, cetak nama tanpa ekstensi dan ekstensinya saja, memakai `rsplit_once('.')`.
5. Mulai dari `String::from("Rust")`, pakai `insert_str`, `push`, dan `insert` sehingga hasilnya `"Aku suka Rust!"`.

---

## 2. Formatting

### 🤔 Apa itu?
**Formatting** adalah cara mengatur **tampilan** sebuah nilai saat diubah menjadi teks: lebarnya berapa, rata kiri atau kanan, berapa angka di belakang koma, ditulis dalam biner atau heksadesimal, dan sebagainya.

Bayangkan kamu **mengisi formulir kotak-kotak** di kantor kelurahan:
```
Nama  : [K][O][M][A][N][G][ ][ ][ ][ ]
NIK   : [0][0][0][1][2][3][4][5]
```
Setiap isian punya **jumlah kotak** tetap (lebar), tulisan dimulai dari kiri, dan angka yang pendek ditambahi `0` di depan. Formatting di Rust melakukan hal yang sama, dengan aturan singkat yang ditulis di dalam `{}`.

Semua aturan formatting ditulis di dalam kurung kurawal, setelah tanda titik dua:
```
{ nama_atau_posisi : aturan }
       │               │
       │               └── bagaimana menampilkannya (lebar, rata, presisi, ...)
       └── nilai yang mana (boleh kosong)
```
Contoh: `{:>8}`, `{harga:.2}`, `{0:08b}`. Aturan ini berlaku sama di `println!`, `format!`, `write!`, dan saudara-saudaranya.

### 2.1 Keluarga macro formatting
| Macro | Hasilnya ke mana | Pindah baris? |
|---|---|---|
| `print!` | Layar (output normal) | Tidak |
| `println!` | Layar (output normal) | Ya |
| `eprint!` | Layar (jalur **error**) | Tidak |
| `eprintln!` | Layar (jalur **error**) | Ya |
| `format!` | Menjadi `String` baru | Tidak |
| `write!` | Ditulis **ke dalam** sesuatu yang sudah ada (misalnya `String`) | Tidak |
| `writeln!` | Sama seperti `write!` | Ya |

#### `eprintln!`: jalur khusus untuk pesan error
Program punya dua "pipa" untuk mengeluarkan teks:
- **stdout** (*standard output*): output normal. Dipakai `print!` dan `println!`.
- **stderr** (*standard error*): pesan error dan peringatan. Dipakai `eprint!` dan `eprintln!`.

```rust
fn main() {
    println!("Ini output normal");
    eprintln!("Ini pesan error");
    print!("Tanpa ");
    println!("pindah baris");
    eprint!("Error juga ");
    eprintln!("bisa tanpa pindah baris");
}
```
Output:
```
Ini output normal
Ini pesan error
Tanpa pindah baris
Error juga bisa tanpa pindah baris
```
Di terminal keduanya terlihat sama. Bedanya terasa saat output disimpan ke file. Misalnya `cargo run > hasil.txt` hanya menyimpan **stdout** ke file, sedangkan pesan dari `eprintln!` tetap muncul di layar. Ini berguna supaya pesan error tidak bercampur dengan data hasil program.

> 💡 Kebiasaan yang baik: hasil program pakai `println!`, pesan error pakai `eprintln!`.

#### `write!`: menulis ke dalam `String`
`format!` selalu membuat `String` **baru**. Kalau kamu sedang menyusun satu `String` panjang sedikit demi sedikit (misalnya laporan), `write!` bisa menulis **langsung ke dalamnya**:
```rust
use std::fmt::Write;

fn main() {
    let mut laporan = String::new();

    writeln!(laporan, "LAPORAN HARIAN").unwrap();
    writeln!(laporan, "Pengunjung: {}", 120).unwrap();
    write!(laporan, "Penjualan : Rp{}", 450_000).unwrap();

    println!("{laporan}");
    println!("Panjang laporan: {} byte", laporan.len());
}
```
Output:
```
LAPORAN HARIAN
Pengunjung: 120
Penjualan : Rp450000
Panjang laporan: 51 byte
```

| Kode | Arti |
|---|---|
| `use std::fmt::Write;` | **Wajib.** `write!` butuh trait `Write` (Day 9). Tanpa baris ini, `String` tidak "tahu" cara ditulisi |
| `write!(laporan, ...)` | Argumen pertama adalah **tujuan** tulisan. Sisanya sama seperti `format!` |
| `.unwrap()` | `write!` mengembalikan `Result` (bisa berhasil, bisa gagal). Menulis ke `String` tidak pernah gagal, jadi aman di-`unwrap` |

Kalau lupa `use std::fmt::Write;`:
```
error[E0599]: cannot write into `String`
 --> src/main.rs:3:12
  |
3 |     write!(laporan, "Total: {}", 10).unwrap();
  |            ^^^^^^^
  |
  = help: items from traits can only be used if the trait is in scope
help: trait `Write` which provides `write_fmt` is implemented but not in scope; perhaps you want to import it
  |
1 + use std::fmt::Write;
  |
```
(Dipotong bagian pentingnya.) Compiler bahkan memberi tahu baris persis yang perlu ditambahkan.

Kalau lupa `.unwrap()`, program tetap jalan tapi muncul warning `unused Result that must be used`: Rust mengingatkan bahwa ada hasil yang bisa gagal tapi diabaikan.

### 2.2 Posisi dan nama: `{0}`, `{nama}`, `nama = ...`

#### Posisi `{0} {1}`
Secara bawaan, `{}` diisi **berurutan**. Kamu juga bisa menulis nomor urut argumen (mulai dari `0`), sehingga satu nilai bisa dipakai berkali-kali atau urutannya ditukar:
```rust
fn main() {
    let nama = "Komang";
    let minuman = "kopi";

    println!("{} beli {}", nama, minuman);
    println!("{0} beli {1}, {0} senang", nama, minuman);
    println!("{1} dibeli oleh {0}", nama, minuman);
}
```
Output:
```
Komang beli kopi
Komang beli kopi, Komang senang
kopi dibeli oleh Komang
```

#### Nama `{nama}` dan `nama = ...`
```rust
fn main() {
    let nama = "Budi";
    let umur = 20;

    println!("{nama} berumur {umur} tahun");
    println!("{n} berumur {u} tahun", n = nama, u = umur);
    println!("{nama} tahun depan berumur {besok}", besok = umur + 1);
}
```
Output:
```
Budi berumur 20 tahun
Budi berumur 20 tahun
Budi tahun depan berumur 21
```
- `{nama}` langsung mengambil **variable** bernama `nama` (sudah kamu pakai sejak Day 2).
- `{n}` dengan `n = nama` di belakang: memberi nama **sementara** khusus untuk format ini.
- `{besok}` dengan `besok = umur + 1`: berguna karena di dalam `{}` **tidak boleh** menulis perhitungan seperti `{umur + 1}`.

| Gaya | Contoh | Kapan dipakai |
|---|---|---|
| Berurutan | `"{} {}", a, b` | Nilai sedikit dan jelas |
| Posisi | `"{0} {1} {0}", a, b` | Satu nilai dipakai berkali-kali |
| Variable langsung | `"{nama}"` | Nilainya sudah ada di variable (paling mudah dibaca) |
| Nama sementara | `"{total}", total = a + b` | Nilainya hasil perhitungan atau method |

### 2.3 Lebar: `{:8}`
Angka setelah `:` adalah **lebar minimum**: berapa kotak yang disediakan.
```rust
fn main() {
    println!("[{:8}]", "kopi");
    println!("[{:8}]", 42);
    println!("[{:2}]", "panjang sekali");
}
```
Output:
```
[kopi    ]
[      42]
[panjang sekali]
```
Tiga hal penting:
1. **Teks** secara bawaan **rata kiri**, sisa kotak diisi spasi di kanan.
2. **Angka** secara bawaan **rata kanan**, seperti kolom angka di kalkulator.
3. Lebar adalah **minimum**. Kalau isinya lebih panjang, tidak dipotong, tapi ditampilkan utuh.

Tanda `[ ]` di contoh-contoh ini hanya bagian dari teks, supaya spasinya terlihat.

### 2.4 Rata kiri, tengah, kanan: `<`, `^`, `>`
```rust
fn main() {
    println!("[{:<10}]", "kiri");
    println!("[{:^10}]", "tengah");
    println!("[{:>10}]", "kanan");
    println!("[{:<10}]", 7);
    println!("[{:^10}]", 7);
    println!("[{:>10}]", 7);
}
```
Output:
```
[kiri      ]
[  tengah  ]
[     kanan]
[7         ]
[    7     ]
[         7]
```

| Tanda | Arti | Cara mengingat |
|---|---|---|
| `<` | Rata kiri | Panah menunjuk ke kiri |
| `^` | Rata tengah | Seperti puncak di tengah |
| `>` | Rata kanan | Panah menunjuk ke kanan |

Kalau sisa spasinya ganjil, rata tengah menaruh kelebihan satu spasi di **kanan**: `{:^7}` untuk `"ab"` menghasilkan `[  ab   ]`.

### 2.5 Karakter pengisi: `{:*^20}`
Secara bawaan, kotak kosong diisi spasi. Kamu bisa menggantinya dengan karakter lain, ditulis **sebelum** tanda rata:
```rust
fn main() {
    println!("{:*^20}", " MENU ");
    println!("{:-<20}", "");
    println!("{:.<15}{:.>5}", "Nasi goreng", 15);
    println!("{:.<15}{:.>5}", "Es teh", 5);
    println!("{:=^20}", "");
}
```
Output:
```
******* MENU *******
--------------------
Nasi goreng.......15
Es teh.............5
====================
```
Bacanya: `{:*^20}` = "isi dengan `*`, rata tengah, lebar 20".

> 💡 Trik membuat garis: `{:-<20}` dengan teks kosong `""` menghasilkan 20 tanda `-`. Hasilnya sama dengan `"-".repeat(20)`, tapi bisa langsung di dalam `println!`.

Karakter pengisi **wajib** diikuti tanda rata. `{:*20}` ditolak compiler (`invalid format string: expected }, found *`), tulis `{:*<20}` atau `{:*>20}`.

### 2.6 Nol di depan: `{:05}`
Untuk angka, `0` sebelum lebar artinya "isi kotak kosong dengan nol":
```rust
fn main() {
    println!("{:05}", 42);
    println!("{:05}", -42);
    println!("{:03}", 7);
    println!("{:03}", 12345);
    println!("INV-{:04}", 27);
    println!("{:02}:{:02}:{:02}", 7, 5, 9);
}
```
Output:
```
00042
-0042
007
12345
INV-0027
07:05:09
```
Bedanya dengan `{:0>5}` (pengisi `0`, rata kanan): `{:05}` paham tanda minus. `-42` menjadi `-0042` (minus tetap di depan), bukan `00-42`. Untuk angka, selalu pakai `{:05}`.

Sangat berguna untuk nomor invoice, jam digital, dan kode barang.

### 2.7 Presisi: `{:.2}`
Titik diikuti angka mengatur **berapa digit di belakang koma** untuk bilangan desimal (`f32`/`f64`):
```rust
fn main() {
    let rata_rata = 82.46875;

    println!("{}", rata_rata);
    println!("{:.2}", rata_rata);
    println!("{:.0}", rata_rata);
    println!("{:.1}", rata_rata);
    println!("{:.2}", 2.0);
    println!("[{:8.2}]", rata_rata);
    println!("[{:<8.2}]", rata_rata);
    println!("[{:08.2}]", rata_rata);
}
```
Output:
```
82.46875
82.47
82
82.5
2.00
[   82.47]
[82.47   ]
[00082.47]
```
- Angkanya **dibulatkan**, bukan dipotong: `82.46875` dengan `.2` menjadi `82.47`.
- Nilai aslinya **tidak berubah**. Hanya tampilannya.
- `{:.2}` pada `2.0` menghasilkan `2.00`. Cocok untuk harga dan nilai rata-rata.
- Lebar dan presisi bisa digabung: `{:8.2}` = "lebar 8, 2 digit di belakang koma". Lebar 8 itu **total**, termasuk titik dan angka di depan koma.

> 💡 Pembulatan bilangan desimal kadang tidak persis seperti di sekolah, karena komputer menyimpan desimal dalam bentuk biner. Contohnya `{:.1}` dari `0.25` menghasilkan `0.2`, bukan `0.3`. Untuk tampilan sehari-hari ini tidak masalah. Untuk uang sungguhan, biasanya dipakai bilangan bulat (misalnya rupiah tanpa sen).

Presisi pada bilangan **bulat** diabaikan: `{:.2}` untuk `5` tetap tercetak `5`.

#### Presisi pada teks = memotong
Pada teks, presisi artinya "ambil paling banyak sekian **huruf**":
```rust
fn main() {
    let judul = "Belajar Rust untuk Pemula";

    println!("{:.7}", judul);
    println!("[{:10.7}]", judul);
    println!("[{:>10.7}]", judul);
    println!("{:.3}", "Kafé🦀");
}
```
Output:
```
Belajar
[Belajar   ]
[   Belajar]
Kaf
```
Ini cara paling aman untuk memotong teks panjang di tabel: dihitung per **huruf** (bukan per byte), jadi tidak akan panic walaupun ada emoji atau huruf beraksen.

### 2.8 Tanda plus: `{:+}`
Secara bawaan, angka positif dicetak tanpa `+`. Kalau ingin selalu ada tandanya:
```rust
fn main() {
    println!("{:+}", 5);
    println!("{:+}", -5);
    println!("{:+}", 0);
    println!("{:+.1}", 2.75);
    println!("Suhu: {:+}°C", -3);
}
```
Output:
```
+5
-5
+0
+2.8
Suhu: -3°C
```
Berguna untuk menampilkan **perubahan**: naik `+5`, turun `-3`, misalnya perubahan harga saham atau selisih nilai ujian.

### 2.9 Basis bilangan: biner, oktal, heksadesimal
Kita biasa menulis angka dalam **desimal** (basis 10, angka `0` sampai `9`). Komputer sering memakai basis lain:

| Basis | Nama | Angka yang dipakai | Format | Awalan dengan `#` |
|---|---|---|---|---|
| 2 | Biner | `0` dan `1` | `{:b}` | `0b` |
| 8 | Oktal | `0` sampai `7` | `{:o}` | `0o` |
| 16 | Heksadesimal (hex) | `0` sampai `9` lalu `a` sampai `f` | `{:x}` atau `{:X}` | `0x` |

```rust
fn main() {
    let n = 255;

    println!("desimal : {}", n);
    println!("biner   : {:b}", n);
    println!("oktal   : {:o}", n);
    println!("hex     : {:x}", n);
    println!("HEX     : {:X}", n);
    println!("{:#b} {:#o} {:#x} {:#X}", n, n, n, n);
    println!("{:08b}", 5);
    println!("{:#010b}", 5);
    println!("#{:02X}{:02X}{:02X}", 255, 128, 0);
}
```
Output:
```
desimal : 255
biner   : 11111111
oktal   : 377
hex     : ff
HEX     : FF
0b11111111 0o377 0xff 0xFF
00000101
0b00000101
#FF8000
```
- `x` kecil menghasilkan huruf kecil (`ff`), `X` besar menghasilkan huruf besar (`FF`).
- `#` menambahkan awalan (`0b`, `0o`, `0x`), supaya pembaca tahu basisnya.
- `{:08b}`: biner selebar 8 digit dengan nol di depan, cocok untuk melihat isi satu byte.
- `{:#010b}`: lebar 10 **termasuk** awalan `0b`.
- Baris terakhir adalah **kode warna** yang biasa dipakai di desain web: merah `FF`, hijau `80`, biru `00` menjadi oranye `#FF8000`.

Format basis hanya untuk bilangan **bulat**. `{:x}` pada `2.5` ditolak compiler (`the trait bound {float}: LowerHex is not satisfied`).

### 2.10 Notasi ilmiah: `{:e}`
Untuk angka yang sangat besar atau sangat kecil:
```rust
fn main() {
    println!("{:e}", 1234.5);
    println!("{:E}", 1234.5);
    println!("{:e}", 0.00042);
    println!("{:.2e}", 6_020_000_000.0);
    println!("{:e}", 1500);
}
```
Output:
```
1.2345e3
1.2345E3
4.2e-4
6.02e9
1.5e3
```
`1.2345e3` artinya 1.2345 × 10³ = 1234.5. `4.2e-4` artinya 4.2 × 10⁻⁴ = 0.00042. Presisi tetap bisa dipakai: `{:.2e}`.

### 2.11 Lebar dan presisi dari variable: `{:>w$}` dan `{:.p$}`
Kadang lebar kolom baru diketahui saat program jalan. Tulis **nama variable diikuti `$`**:
```rust
fn main() {
    let lebar = 12;
    let presisi = 3;
    let nilai = 2.0 / 3.0;

    println!("[{:>lebar$}]", "kanan");
    println!("[{:^lebar$}]", "tengah");
    println!("[{:.presisi$}]", nilai);
    println!("[{:>lebar$.presisi$}]", nilai);
    println!("[{:>w$.p$}]", nilai, w = 8, p = 1);
    println!("[{:>1$}]", "abc", 6);
}
```
Output:
```
[       kanan]
[   tengah   ]
[0.667]
[       0.667]
[     0.7]
[   abc]
```
- `lebar$` = "ambil lebar dari variable `lebar`".
- `presisi$` = "ambil presisi dari variable `presisi`".
- `w = 8, p = 1` = nama sementara, seperti di bagian 2.2.
- `1$` = "ambil lebar dari argumen **nomor 1**" (di sini `6`). Jarang dipakai, tapi kadang kamu temukan di kode orang lain.

Tanda `$` **wajib**. Tanpa `$`, `{:>lebar}` dianggap salah tulis dan compiler mengeluh `unknown format trait lebar`.

### 2.12 Debug: `{:?}` dan `{:#?}`
`{}` memakai trait `Display`: tampilan rapi untuk **pengguna**. `{:?}` memakai trait `Debug`: tampilan lengkap untuk **programmer** yang sedang mencari bug.
```rust
#[derive(Debug)]
struct Siswa {
    nama: String,
    nilai: u32,
    lulus: bool,
}

fn main() {
    let s = Siswa {
        nama: String::from("Komang"),
        nilai: 88,
        lulus: true,
    };
    let teks = "halo\tdunia";
    let angka = [1, 2, 3];
    let kosong: Option<u32> = None;

    println!("{}", teks);
    println!("{:?}", teks);
    println!("{:?}", angka);
    println!("{:?} {:?}", Some(5), kosong);
    println!("{:?}", s);
    println!("{:#?}", s);
    println!("{s:?}");

    if s.lulus {
        println!("{} lulus dengan nilai {}", s.nama, s.nilai);
    }
}
```
Output:
```
halo	dunia
"halo\tdunia"
[1, 2, 3]
Some(5) None
Siswa { nama: "Komang", nilai: 88, lulus: true }
Siswa {
    nama: "Komang",
    nilai: 88,
    lulus: true,
}
Siswa { nama: "Komang", nilai: 88, lulus: true }
Komang lulus dengan nilai 88
```

| Format | Trait | Untuk siapa | Ciri |
|---|---|---|---|
| `{}` | `Display` | Pengguna | Rapi, kamu yang menentukan bentuknya (Day 9) |
| `{:?}` | `Debug` | Programmer | Teks diberi kutip, karakter khusus terlihat (`\t`), struct tampil lengkap |
| `{:#?}` | `Debug` | Programmer | Sama dengan `{:?}`, tapi dipecah per baris (*pretty print*). Enak untuk struct besar |

- `#[derive(Debug)]` di atas struct menyuruh Rust membuatkan `Debug` otomatis (Day 8). Tanpa itu, `{:?}` ditolak: `Siswa doesn't implement Debug`.
- Array, `Option`, `String`, angka, semuanya sudah punya `Debug`. Array dan `Option` **tidak** punya `Display`, jadi harus dicetak dengan `{:?}`.
- Variable langsung juga bisa: `{s:?}`.

### 2.13 Mencetak kurung kurawal: `{{` dan `}}`
Karena `{` dan `}` punya arti khusus, untuk mencetak kurung kurawal **asli** tulis dua kali:
```rust
fn main() {
    let nama = "Komang";

    println!("{{nama}}");
    println!("{{{nama}}}");
    println!("Struct ditulis: Titik {{ x: {}, y: {} }}", 1, 2);
    println!("{{}}");
}
```
Output:
```
{nama}
{Komang}
Struct ditulis: Titik { x: 1, y: 2 }
{}
```
- `{{` tercetak `{`, dan `}}` tercetak `}`.
- `{{{nama}}}` = `{{` + `{nama}` + `}}`, jadi hasilnya isi `nama` diapit kurung kurawal.

Kalau lupa menggandakan, compiler bingung: `invalid format string: expected }, found x`, lalu menyarankan `if you intended to print {, you can escape it using {{`.

### 2.14 `dbg!`: alat intip saat mencari bug
`dbg!` adalah macro khusus untuk **mengintip** nilai saat kamu mencari bug. Ia mencetak nama file, nomor baris, kode yang diintip, **dan** nilainya:
```rust
fn main() {
    let harga = 15_000;
    let jumlah = dbg!(harga * 3);
    let total = dbg!(jumlah + 2_000);

    let nama = String::from("Komang");
    dbg!(&nama);
    dbg!(total > 40_000, nama.len());

    println!("Total: {total}, nama: {nama}");
}
```
Output:
```
[src/main.rs:3:18] harga * 3 = 45000
[src/main.rs:4:17] jumlah + 2_000 = 47000
[src/main.rs:7:5] &nama = "Komang"
[src/main.rs:8:5] total > 40_000 = true
[src/main.rs:8:5] nama.len() = 6
Total: 47000, nama: Komang
```
Keistimewaan `dbg!`:
- Menunjukkan **lokasi** (`src/main.rs:3:18` = file, baris 3, kolom 18), jadi kamu tahu intipan yang mana.
- **Mengembalikan nilainya**, jadi bisa diselipkan di tengah perhitungan: `let jumlah = dbg!(harga * 3);` tetap mengisi `jumlah` dengan `45000`.
- Mencetak ke **stderr** (seperti `eprintln!`), bukan stdout.
- Memakai format `{:#?}`, jadi struct tampil rapi per baris.

> 💡 `dbg!` mengambil kepemilikan nilai (Day 6). Untuk `String` atau struct yang masih mau dipakai, tulis `dbg!(&nama)` dengan `&`, supaya hanya dipinjam. Untuk angka (`Copy`) tidak masalah.

> 💡 `dbg!` hanya untuk sementara. Setelah bug ketemu, **hapus** semua `dbg!` sebelum kode dianggap selesai.

### 2.15 `Display` buatan sendiri yang mendukung lebar dan rata
Di Day 9 kamu membuat `impl fmt::Display` dengan `write!(f, ...)`. Ada satu kejutan kecil: lebar dan rata dari luar **diabaikan**.
```rust
use std::fmt;

struct Rupiah(u64);

impl fmt::Display for Rupiah {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Rp{}", self.0)
    }
}

fn main() {
    let harga = Rupiah(25_000);
    println!("[{}]", harga);
    println!("[{:>12}]", harga);
}
```
Output:
```
[Rp25000]
[Rp25000]
```
`{:>12}` tidak berpengaruh! Kenapa? `write!(f, ...)` menulis langsung ke `f` dengan aturan formatnya sendiri (`"Rp{}"` tanpa lebar). Permintaan "lebar 12, rata kanan" dari luar tidak pernah dibaca.

Solusinya: susun teksnya dulu, lalu serahkan ke **`f.pad`**. `pad` adalah method yang **membaca** permintaan lebar, rata, pengisi, dan presisi dari luar, lalu menerapkannya:
```rust
use std::fmt;

struct Rupiah(u64);

impl fmt::Display for Rupiah {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let teks = format!("Rp{}", self.0);
        f.pad(&teks)
    }
}

fn main() {
    let harga = Rupiah(25_000);
    println!("[{}]", harga);
    println!("[{:>12}]", harga);
    println!("[{:<12}]", harga);
    println!("[{:*^12}]", harga);
}
```
Output:
```
[Rp25000]
[     Rp25000]
[Rp25000     ]
[**Rp25000***]
```

| Cara | Lebar/rata dari luar | Kapan dipakai |
|---|---|---|
| `write!(f, "...")` | Diabaikan | Tampilan selalu sama, tidak perlu masuk tabel |
| `f.pad(&teks)` | Dihormati | Tipe yang akan dicetak di kolom tabel |

> 💡 `Rupiah(u64)` adalah **tuple struct** (Day 8): struct tanpa nama field, isinya diakses dengan `self.0`. Pola "bungkus angka dalam struct supaya punya tampilan sendiri" seperti ini sering dipakai.

### 2.16 Contoh lengkap: mencetak struk belanja
Sekarang gabungkan semuanya. Kita cetak struk dengan kolom yang rapi, nama barang yang terlalu panjang dipotong, dan angka diberi pemisah ribuan.

Pertama, function pembantu untuk pemisah ribuan. Ini sekaligus latihan string manipulation dari bagian 1:
```rust
fn ribuan(angka: u64) -> String {
    let teks = angka.to_string();
    let panjang = teks.len();
    let mut hasil = String::new();

    for (i, c) in teks.char_indices() {
        if i > 0 && (panjang - i).is_multiple_of(3) {
            hasil.push('.');
        }
        hasil.push(c);
    }
    hasil
}

fn main() {
    for n in [7, 950, 1_000, 25_000, 1_234_567] {
        println!("{n} -> {}", ribuan(n));
    }
}
```
Output:
```
7 -> 7
950 -> 950
1000 -> 1.000
25000 -> 25.000
1234567 -> 1.234.567
```
Cara kerjanya: `panjang - i` adalah **sisa digit** dari posisi `i` sampai akhir. Kalau sisa digitnya kelipatan 3 (`is_multiple_of(3)`, sama dengan `% 3 == 0`), sisipkan titik sebelum digit itu. Contoh `25000`: di posisi 2 sisa digitnya 3 (`000`), jadi titik masuk di sana: `25.000`. Kita boleh memakai `char_indices` dengan aman karena digit angka pasti 1 byte.

Sekarang struknya:
```rust
struct Barang {
    nama: String,
    jumlah: u32,
    harga: u64,
}

fn ribuan(angka: u64) -> String {
    let teks = angka.to_string();
    let panjang = teks.len();
    let mut hasil = String::new();

    for (i, c) in teks.char_indices() {
        if i > 0 && (panjang - i).is_multiple_of(3) {
            hasil.push('.');
        }
        hasil.push(c);
    }
    hasil
}

fn main() {
    let belanja = [
        Barang {
            nama: String::from("Kopi susu"),
            jumlah: 2,
            harga: 18_000,
        },
        Barang {
            nama: String::from("Roti bakar cokelat keju"),
            jumlah: 1,
            harga: 25_000,
        },
        Barang {
            nama: String::from("Air mineral"),
            jumlah: 3,
            harga: 5_000,
        },
    ];
    let lebar = 40;

    println!("{:=^lebar$}", " WARUNG KOMANG ");
    println!(
        "{:<16}{:>4}{:>10}{:>10}",
        "Barang", "Qty", "Harga", "Subtotal"
    );
    println!("{:-<lebar$}", "");

    let mut total = 0;
    for b in &belanja {
        let subtotal = b.harga * b.jumlah as u64;
        total += subtotal;
        println!(
            "{:<16.15}{:>4}{:>10}{:>10}",
            b.nama,
            b.jumlah,
            ribuan(b.harga),
            ribuan(subtotal)
        );
    }

    println!("{:-<lebar$}", "");
    println!("{:<30}{:>10}", "TOTAL", ribuan(total));
    println!("{:<30}{:>10}", "PPN 11%", ribuan(total * 11 / 100));
    println!("{:=<lebar$}", "");
    println!("{:^lebar$}", "Terima kasih!");
}
```
Output:
```
============ WARUNG KOMANG =============
Barang           Qty     Harga  Subtotal
----------------------------------------
Kopi susu          2    18.000    36.000
Roti bakar coke    1    25.000    25.000
Air mineral        3     5.000    15.000
----------------------------------------
TOTAL                             76.000
PPN 11%                            8.360
========================================
             Terima kasih!              
```
Membedah bagian pentingnya:

| Kode | Arti |
|---|---|
| `{:=^lebar$}` | Judul di tengah, dikelilingi `=`, selebar 40 |
| `{:<16}{:>4}{:>10}{:>10}` | Empat kolom: nama rata kiri (16), angka rata kanan (4, 10, 10). Totalnya 40 |
| `{:<16.15}` | Lebar 16, tapi nama **dipotong** maksimal 15 huruf, supaya selalu ada minimal 1 spasi sebelum kolom berikutnya |
| `b.jumlah as u64` | `jumlah` bertipe `u32`, `harga` bertipe `u64`. Supaya bisa dikali, `jumlah` diubah dulu ke `u64` (Day 2) |
| `{:<30}{:>10}` | Baris total: label 30 kotak dan angka 10 kotak, juga total 40 |
| `println!(` dipecah beberapa baris | Hasil `cargo fmt` kalau barisnya terlalu panjang. Tidak mengubah arti |

> 💡 Rahasia tabel yang rapi: **jumlahkan lebar semua kolom** dan pastikan sama dengan lebar garis. Di sini 16 + 4 + 10 + 10 = 40, dan 30 + 10 = 40.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error / akibat | Perbaikan |
|---|---|---|
| `println!("{} beli {}", nama);` | `error: 2 positional arguments in format string, but there is 1 argument` | Jumlah `{}` harus sama dengan jumlah argumen |
| `println!("Halo {}", nama, umur);` | `error: argument never used` | Tambahkan `{}` atau hapus argumen yang tidak dipakai |
| `println!("{:?}", s);` tanpa derive | `error[E0277]: Siswa doesn't implement Debug` | Tambahkan `#[derive(Debug)]` di atas struct |
| `println!("{}", [1, 2, 3]);` | `error[E0277]: ... doesn't implement std::fmt::Display` | Pakai `{:?}` |
| `write!(laporan, ...)` tanpa `use` | `error[E0599]: cannot write into String` | Tambahkan `use std::fmt::Write;` |
| `write!(laporan, ...);` tanpa `.unwrap()` | `warning: unused Result that must be used` | Tambahkan `.unwrap()` |
| `println!("[{:>lebar}]", "abc");` | `error: unknown format trait lebar` | Tambahkan `$`: `{:>lebar$}` |
| `println!("{:x}", 2.5);` | `error[E0277]: the trait bound {float}: LowerHex is not satisfied` | Basis hanya untuk bilangan bulat |
| `println!("Titik { x: {} }", 1);` | `error: invalid format string: expected }, found x` | Gandakan: `{{ x: {} }}` |
| `println!("{umur + 1}");` | `error: invalid format string` (compiler mengira `+` adalah format tanda plus) | Hitung di luar `{}`: `println!("{besok}", besok = umur + 1);` |
| `impl Display` dengan `write!`, lalu `{:>12}` | Tidak error, tapi lebarnya diabaikan | Pakai `f.pad(&teks)` |
| Tabel miring | Tidak error, kolom tidak lurus | Cek jumlah lebar kolom, potong teks panjang dengan presisi `{:<16.15}` |

### ✍️ Latihan mini
1. Cetak jam digital dari `let detik_total = 3725;` dalam format `01:02:05` (jam:menit:detik) memakai `{:02}`.
2. Cetak angka 1 sampai 10 dalam tabel tiga kolom: desimal (lebar 4, rata kanan), biner (`{:08b}`), dan hex (`{:#04x}`).
3. Buat `rapor` untuk 3 siswa (array of struct `Siswa { nama, nilai: f64 }`) dengan kolom Nama (rata kiri, 10), Nilai (rata kanan, 2 digit di belakang koma, lebar 7), dan garis `=` di atas dan bawah. Hitung juga rata-ratanya.
4. Pakai `write!` dan `writeln!` untuk menyusun `String` berisi 5 baris `Baris ke-1` sampai `Baris ke-5` di dalam `for`, lalu cetak sekali saja di akhir.
5. Buat `struct Persen(f64)` dengan `impl Display` yang mencetak `12.5%`. Pastikan `{:>8}` bekerja (pakai `f.pad`).

---

## 3. Closure

### 🤔 Apa itu?
**Closure** adalah **function kecil tanpa nama** yang bisa kamu tulis langsung di tempat kamu membutuhkannya, disimpan di variable, atau dikirim ke function lain. Keistimewaannya: closure bisa **membawa "bekal"** dari sekitarnya, yaitu memakai variable yang ada di tempat ia dibuat.

Analogi: kamu menitipkan **catatan kecil** ke adikmu yang mau ke warung.
```
┌─────────────────────────────────┐
│ Kalau harganya di bawah budget, │
│ beli. Kalau tidak, jangan.      │
│                  (budget: 20rb) │  ← bekal dari rumah
└─────────────────────────────────┘
```
- Catatan itu **tidak punya nama**, cukup "catatan buat ke warung".
- Isinya **aturan** (seperti function): masukannya harga, hasilnya beli atau tidak.
- Catatan itu **membawa informasi dari rumah** (budget 20rb), walaupun budget-nya bukan bagian dari "masukan".

Function biasa (`fn`) tidak bisa melakukan poin terakhir: function **tidak bisa melihat** variable milik function lain (Day 6). Closure bisa.

Kenapa closure penting? Karena banyak method di Rust menerima **aturan** sebagai masukan. Misalnya "hitung huruf yang **memenuhi aturan ini**", "urutkan siswa **berdasarkan aturan ini**". Aturan itu ditulis sebagai closure. Besok (Day 12), hampir semua kode iterator memakai closure.

### 3.1 Bentuk dasar closure
Bandingkan function biasa dengan closure yang melakukan hal yang sama:
```rust
fn tambah_satu_fn(x: i32) -> i32 {
    x + 1
}

fn main() {
    let tambah_satu = |x| x + 1;

    println!("{}", tambah_satu_fn(5));
    println!("{}", tambah_satu(5));
    println!("{}", tambah_satu(10));
}
```
Output:
```
6
6
11
```

| Bagian | Function | Closure |
|---|---|---|
| Kata kunci | `fn` | Tidak ada |
| Nama | `tambah_satu_fn` | Tidak punya. Disimpan di variable `tambah_satu` |
| Parameter | `(x: i32)` di dalam kurung biasa | `x` di antara dua garis tegak (*pipe*) |
| Tipe parameter dan hasil | Wajib ditulis | Boleh tidak ditulis, Rust menebaknya |
| Isi | `{ x + 1 }` | `x + 1` (kurung kurawal boleh tidak ditulis kalau isinya satu ekspresi) |
| Cara memanggil | `tambah_satu_fn(5)` | `tambah_satu(5)` (sama persis) |

Garis tegak `|` ada di atas tombol Enter (tekan Shift + tombol garis miring terbalik).

#### Berbagai bentuk closure
```rust
fn main() {
    let sapa = || println!("Halo!");
    let kali = |a, b| a * b;
    let kuadrat = |x: i32| -> i32 { x * x };
    let nilai_huruf = |nilai: u32| {
        if nilai >= 85 {
            'A'
        } else if nilai >= 70 {
            'B'
        } else {
            'C'
        }
    };

    sapa();
    println!("{}", kali(3, 4));
    println!("{}", kuadrat(7));
    println!("{}", nilai_huruf(90));
    println!("{}", nilai_huruf(72));
}
```
Output:
```
Halo!
12
49
A
B
```

Membedah setiap bentuk:
- `sapa`: tanpa parameter, jadi dua garis tegaknya kosong.
- `kali`: dua parameter, dipisah koma.
- `kuadrat`: tipe parameter dan hasil ditulis lengkap. Kalau tipe hasil (`-> i32`) ditulis, kurung kurawal **wajib**.
- `nilai_huruf`: isinya beberapa baris, jadi pakai `{ }`. Baris terakhir tanpa `;` menjadi hasilnya (sama seperti function, Day 6).

### 3.2 Tebakan tipe: sekali ditebak, tidak bisa berubah
Rust menebak tipe parameter closure dari **pemakaian pertamanya**. Setelah itu tipenya **terkunci**:
```rust
fn main() {
    let cetak = |x| x;

    let a = cetak(5);
    let b = cetak("halo");
    println!("{a} {b}");
}
```
Hasil `cargo run`:
```
error[E0308]: mismatched types
 --> src/main.rs:5:19
  |
5 |     let b = cetak("halo");
  |             ----- ^^^^^^ expected integer, found `&str`
  |             |
  |             arguments to this function are incorrect
  |
note: expected because the closure was earlier called with an argument of type `{integer}`
 --> src/main.rs:4:19
  |
4 |     let a = cetak(5);
  |             ----- ^ expected because this argument is of type `{integer}`
  |             |
  |             in this closure call
note: closure parameter defined here
 --> src/main.rs:2:18
  |
2 |     let cetak = |x| x;
  |                  ^
```
Pesan `note` menjelaskan dengan jelas: "diharapkan angka, **karena** closure ini sebelumnya dipanggil dengan angka". Satu closure hanya punya **satu** tipe untuk setiap parameter. Kalau butuh yang bisa menerima banyak tipe, pakai function generic (Day 10).

### 3.3 Membawa bekal: closure meminjam variable di sekitarnya
Inilah kemampuan yang tidak dimiliki function biasa:
```rust
fn main() {
    let persen_diskon = 10;

    let harga_akhir = |harga: u32| harga - harga * persen_diskon / 100;

    println!("{}", harga_akhir(50_000));
    println!("{}", harga_akhir(120_000));
    println!("Diskon masih bisa dibaca: {persen_diskon}%");
}
```
Output:
```
45000
108000
Diskon masih bisa dibaca: 10%
```
`persen_diskon` **bukan** parameter closure, tapi closure bisa memakainya. Istilahnya: closure **menangkap** (*capture*) variable `persen_diskon` dari lingkungannya (*environment*).

Di sini closure hanya **membaca** `persen_diskon`, jadi ia cukup **meminjam** (`&`, Day 7). Karena hanya pinjaman baca, `persen_diskon` tetap bisa dipakai di luar.

### 3.4 Closure yang mengubah bekalnya: wajib `mut`
Kalau closure **mengubah** variable yang ditangkap, ia meminjam secara `&mut`. Closure-nya sendiri juga harus ditandai `mut`:
```rust
fn main() {
    let mut jumlah_klik = 0;

    let mut klik = || {
        jumlah_klik += 1;
        println!("Klik ke-{jumlah_klik}");
    };

    klik();
    klik();
    klik();

    println!("Total klik: {jumlah_klik}");
}
```
Output:
```
Klik ke-1
Klik ke-2
Klik ke-3
Total klik: 3
```
Kenapa `klik` harus `mut`? Karena setiap kali dipanggil, closure ini **mengubah sesuatu** (bekal di dalamnya berubah). Kalau lupa (di sini dengan versi singkat `let klik = || jumlah_klik += 1;`):
```
error[E0596]: cannot borrow `klik` as mutable, as it is not declared as mutable
 --> src/main.rs:4:9
  |
4 |     let klik = || jumlah_klik += 1;
  |         ^^^^      ----------- calling `klik` requires mutable binding due to mutable borrow of `jumlah_klik`
  |         |
  |         not mutable
5 |
6 |     klik();
  |     ---- cannot borrow as mutable
7 |     klik();
  |     ---- cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
4 |     let mut klik = || jumlah_klik += 1;
  |         +++
```

#### ⚠️ Selama closure `mut` masih dipakai, variable-nya "dikunci"
Ingat aturan peminjaman (Day 7): kalau ada peminjam `&mut`, tidak boleh ada peminjam lain. Closure `klik` memegang pinjaman `&mut` atas `jumlah_klik` **sampai pemakaian terakhirnya**:
```rust
fn main() {
    let mut jumlah_klik = 0;

    let mut klik = || jumlah_klik += 1;

    klik();
    println!("{jumlah_klik}");
    klik();
}
```
Hasil `cargo run`:
```
error[E0502]: cannot borrow `jumlah_klik` as immutable because it is also borrowed as mutable
 --> src/main.rs:7:16
  |
4 |     let mut klik = || jumlah_klik += 1;
  |                    -- ----------- first borrow occurs due to use of `jumlah_klik` in closure
  |                    |
  |                    mutable borrow occurs here
...
7 |     println!("{jumlah_klik}");
  |                ^^^^^^^^^^^ immutable borrow occurs here
8 |     klik();
  |     ---- mutable borrow later used here
```
Solusinya: baca `jumlah_klik` **setelah** pemakaian terakhir `klik`, seperti contoh sebelumnya.

### 3.5 `move`: closure membawa pergi bekalnya
Kata kunci `move` di depan closure artinya: "**pindahkan** kepemilikan semua bekal ke dalam closure" (ownership, Day 6). Bukan lagi meminjam, tapi memiliki.
```rust
fn main() {
    let nama = String::from("Komang");

    let sapa = move || println!("Halo, {nama}!");

    sapa();
    sapa();
}
```
Output:
```
Halo, Komang!
Halo, Komang!
```
Sekarang `nama` **milik** closure `sapa`. Kalau setelah itu kamu mencoba memakai `nama` di luar:
```
error[E0382]: borrow of moved value: `nama`
 --> src/main.rs:7:16
  |
2 |     let nama = String::from("Komang");
  |         ---- move occurs because `nama` has type `String`, which does not implement the `Copy` trait
3 |
4 |     let sapa = move || println!("Halo, {nama}!");
  |                -------                  ---- variable moved due to use in closure
  |                |
  |                value moved into closure here
...
7 |     println!("{nama}");
  |                ^^^^ value borrowed here after move
```
Ini error ownership yang sama dengan Day 6: nilainya sudah pindah tangan.

Untuk tipe `Copy` seperti angka, `move` **menyalin** nilainya, jadi variable aslinya tetap bisa dipakai:
```rust
fn main() {
    let umur = 21;

    let cetak = move || println!("Umur di dalam closure: {umur}");

    cetak();
    println!("Umur di luar: {umur}");
}
```
Output:
```
Umur di dalam closure: 21
Umur di luar: 21
```

Kapan butuh `move`? Saat closure harus **hidup lebih lama** dari tempat ia dibuat. Contoh paling umum: closure yang dikembalikan dari function (bagian 3.8), dan nanti saat bekerja dengan *thread* (program yang mengerjakan beberapa hal sekaligus).

### 3.6 Tiga jenis closure: `Fn`, `FnMut`, `FnOnce`
Berdasarkan **apa yang dilakukan closure terhadap bekalnya**, Rust membagi closure menjadi tiga jenis. Ketiganya adalah **trait** (Day 9) yang otomatis diberikan compiler, kamu tidak perlu menulis `impl` apa pun.

Analogi: kamu dititipi **sebuah buku** oleh temanmu.

| Trait | Yang dilakukan pada bekal | Bisa dipanggil | Analogi buku |
|---|---|---|---|
| `Fn` | Hanya **membaca** | Berkali-kali | Kamu hanya membaca bukunya. Bisa dibaca berulang-ulang |
| `FnMut` | **Mengubah** | Berkali-kali, tapi closure harus `mut` | Kamu menulis catatan di bukunya. Bisa berulang, tapi bukunya berubah |
| `FnOnce` | **Menghabiskan** atau memberikannya pergi | **Sekali** saja | Kamu memberikan bukunya ke orang lain. Setelah diberikan, tidak bisa diberikan lagi |

Contoh-contoh sebelumnya:
- `harga_akhir` (hanya membaca `persen_diskon`) adalah `Fn`.
- `klik` (mengubah `jumlah_klik`) adalah `FnMut`.
- `sapa` dengan `move` tetap `Fn`! `move` hanya mengatur **cara bekal masuk** (dipinjam atau dipindah). Jenis closure ditentukan oleh **apa yang dilakukan** pada bekal itu saat dipanggil. `sapa` hanya membaca `nama`, jadi `Fn`.

Contoh `FnOnce`: closure yang **memberikan** bekalnya sebagai hasil:
```rust
fn main() {
    let hadiah = String::from("sepeda");

    let berikan = move || {
        println!("Hadiah diberikan!");
        hadiah
    };

    let milik_budi = berikan();
    println!("Budi sekarang punya {milik_budi}");
}
```
Output:
```
Hadiah diberikan!
Budi sekarang punya sepeda
```
Baris terakhir closure adalah `hadiah` (tanpa `;`), artinya `String` itu **dikembalikan**, kepemilikannya pindah ke `milik_budi`. Setelah itu closure tidak punya apa-apa lagi untuk diberikan. Coba panggil dua kali:
```rust
fn main() {
    let hadiah = String::from("sepeda");

    let berikan = move || hadiah;

    let a = berikan();
    let b = berikan();
    println!("{a} {b}");
}
```
Hasil `cargo run`:
```
error[E0382]: use of moved value: `berikan`
 --> src/main.rs:7:13
  |
6 |     let a = berikan();
  |             --------- `berikan` moved due to this call
7 |     let b = berikan();
  |             ^^^^^^^ value used here after move
  |
note: closure cannot be invoked more than once because it moves the variable `hadiah` out of its environment
 --> src/main.rs:4:27
  |
4 |     let berikan = move || hadiah;
  |                           ^^^^^^
note: this value implements `FnOnce`, which causes it to be moved when called
 --> src/main.rs:6:13
  |
6 |     let a = berikan();
  |             ^^^^^^^
```
`closure cannot be invoked more than once`: closure ini hanya bisa dipanggil sekali, karena ia memindahkan `hadiah` keluar.

#### Hubungan ketiganya
```
┌──────────────── FnOnce (semua closure bisa dipanggil minimal sekali) ┐
│  ┌──────────── FnMut (bisa dipanggil berkali-kali) ─────────────┐    │
│  │  ┌──────── Fn (berkali-kali, tanpa mengubah apa pun) ──┐     │    │
│  │  └─────────────────────────────────────────────────────┘     │    │
│  └──────────────────────────────────────────────────────────────┘    │
└──────────────────────────────────────────────────────────────────────┘
```
- Closure `Fn` juga dihitung sebagai `FnMut` dan `FnOnce`.
- Closure `FnMut` juga dihitung sebagai `FnOnce`.
- Jadi: tempat yang meminta `FnOnce` menerima **semua** closure. Tempat yang meminta `Fn` paling **pilih-pilih**.

> 💡 Kamu tidak perlu memilih jenis closure saat **membuat** closure. Compiler yang menentukan. Kamu baru perlu memikirkannya saat **menulis function yang menerima closure** (bagian berikutnya).

### 3.7 Mengirim closure ke function
Function bisa menerima closure sebagai parameter. Tipenya ditulis dengan trait `Fn`, `FnMut`, atau `FnOnce`, lengkap dengan tipe parameter dan hasilnya:
```rust
fn terapkan(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn terapkan_dua_kali<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

fn kali_tiga(x: i32) -> i32 {
    x * 3
}

fn main() {
    let tambah = 5;

    println!("{}", terapkan(|x| x * 2, 10));
    println!("{}", terapkan(|x| x + tambah, 10));
    println!("{}", terapkan_dua_kali(|x| x * 2, 10));
    println!("{}", terapkan(kali_tiga, 10));
    println!("{}", terapkan_dua_kali(kali_tiga, 10));
}
```
Output:
```
20
15
40
30
90
```

| Kode | Arti |
|---|---|
| `f: impl Fn(i32) -> i32` | "`f` boleh closure apa saja yang bisa dipanggil berkali-kali, menerima `i32`, menghasilkan `i32`" |
| `<F: Fn(i32) -> i32>(f: F, ...)` | Arti yang sama, ditulis dengan gaya **generic** (Day 10) |
| `f(x)` | Memanggil closure yang diterima, seperti memanggil function biasa |
| `terapkan(kali_tiga, 10)` | Function biasa juga bisa dikirim! Function yang namanya ditulis tanpa `()` dianggap `Fn` juga |

`impl Fn` dan generic `F: Fn` hampir selalu bisa saling menggantikan. `impl Fn` lebih singkat. Gaya generic berguna kalau tipe `F` perlu disebut lebih dari sekali.

#### Memilih trait untuk parameter
Pilih yang **paling longgar** yang masih cukup untuk kebutuhan function-mu:
```rust
fn ulangi(kali: u32, mut aksi: impl FnMut()) {
    for _ in 0..kali {
        aksi();
    }
}

fn jalankan_sekali(aksi: impl FnOnce() -> String) -> String {
    aksi()
}

fn main() {
    let mut bintang = String::new();
    ulangi(5, || bintang.push('*'));
    println!("{bintang}");

    ulangi(2, || println!("Halo"));

    let pesan = String::from("rahasia");
    let hasil = jalankan_sekali(move || pesan + "!");
    println!("{hasil}");
}
```
Output:
```
*****
Halo
Halo
rahasia!
```
- `ulangi` memanggil `aksi` berkali-kali dan boleh mengubah bekal, jadi `FnMut`. Parameter `aksi` harus ditulis `mut aksi`, karena memanggil `FnMut` mengubah closure-nya.
- `ulangi(2, || println!("Halo"))` juga diterima, karena closure `Fn` boleh masuk ke tempat `FnMut`.
- `jalankan_sekali` hanya memanggil `aksi` **sekali**, jadi cukup `FnOnce`. Closure `move || pesan + "!"` memakai habis `pesan` (operator `+` mengambil kepemilikan `String`, Day 4), jadi ia `FnOnce`.

| Function-mu memanggil closure... | Tulis parameter sebagai |
|---|---|
| Sekali saja | `impl FnOnce(...)` |
| Berkali-kali, closure boleh mengubah bekal | `mut f: impl FnMut(...)` |
| Berkali-kali, closure hanya membaca | `impl Fn(...)` |

Kalau kamu meminta `Fn` tapi closure yang dikirim mengubah sesuatu, compiler menolak dan menyarankan perbaikan:
```
error[E0594]: cannot assign to `hitung`, as it is a captured variable in a `Fn` closure
 --> src/main.rs:7:17
  |
1 | fn terapkan(f: impl Fn()) {
  |                --------- change this to accept `FnMut` instead of `Fn`
...
6 |     let mut hitung = 0;
  |         ---------- `hitung` declared here, outside the closure
7 |     terapkan(|| hitung += 1);
  |     -------- -- ^^^^^^^^^^^ cannot assign
  |     |        |
  |     |        in this closure
  |     expects `Fn` instead of `FnMut`
```

### 3.8 Function yang menghasilkan closure: "pabrik" closure
Function juga bisa **mengembalikan** closure. Tipe hasilnya ditulis `impl Fn(...) -> ...`. Bayangkan sebuah **pabrik stempel diskon**: kamu memesan stempel "10%", pabrik membuatkan stempelnya, lalu stempel itu bisa kamu pakai berkali-kali.
```rust
fn pembuat_diskon(persen: u32) -> impl Fn(u32) -> u32 {
    move |harga| harga - harga * persen / 100
}

fn pembuat_sapaan(salam: &str) -> impl Fn(&str) -> String {
    let salam = salam.to_string();
    move |nama| format!("{salam}, {nama}!")
}

fn main() {
    let diskon_member = pembuat_diskon(10);
    let diskon_lebaran = pembuat_diskon(25);

    println!("{}", diskon_member(100_000));
    println!("{}", diskon_lebaran(100_000));
    println!("{}", diskon_member(40_000));

    let pagi = pembuat_sapaan("Selamat pagi");
    let bali = pembuat_sapaan("Om swastiastu");
    println!("{}", pagi("Komang"));
    println!("{}", bali("Budi"));
}
```
Output:
```
90000
75000
36000
Selamat pagi, Komang!
Om swastiastu, Budi!
```
- `pembuat_diskon(10)` menghasilkan closure yang **mengingat** `persen = 10`. `pembuat_diskon(25)` menghasilkan closure lain yang mengingat `25`. Keduanya hidup terpisah.
- `move` **wajib** di sini. `persen` adalah parameter `pembuat_diskon`, dan ia "mati" saat `pembuat_diskon` selesai. Closure yang dikembalikan masih hidup setelah itu, jadi ia harus **memiliki** salinannya sendiri, bukan meminjam.
- Di `pembuat_sapaan`, `salam` diubah dulu menjadi `String` (`to_string()`) supaya closure bisa memilikinya. `&str` yang dipinjam dari pemanggil tidak bisa dibawa pergi begitu saja (alasannya dibahas di Day 13, Lifetime).

Kalau lupa `move`, pesan errornya menjelaskan masalahnya dengan tepat:
```
error[E0373]: closure may outlive the current function, but it borrows `persen`, which is owned by the current function
 --> src/main.rs:2:5
  |
2 |     |harga| harga - harga * persen / 100
  |     ^^^^^^^                 ------ `persen` is borrowed here
  |     |
  |     may outlive borrowed value `persen`
  |
note: closure is returned here
 --> src/main.rs:2:5
  |
2 |     |harga| harga - harga * persen / 100
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: to force the closure to take ownership of `persen` (and any other referenced variables), use the `move` keyword
  |
2 |     move |harga| harga - harga * persen / 100
  |     ++++
```
`closure may outlive the current function` = "closure ini bisa hidup lebih lama dari function-nya", padahal ia meminjam `persen` yang akan mati.

### 3.9 Closure vs function: kapan pakai yang mana?
| | Function (`fn`) | Closure |
|---|---|---|
| Punya nama | Wajib | Tidak (boleh disimpan di variable) |
| Tipe parameter dan hasil | Wajib ditulis | Boleh ditebak compiler |
| Bisa memakai variable di sekitarnya | ❌ Tidak | ✅ Bisa (bekal) |
| Ditulis di mana | Biasanya di luar function lain | Di mana saja, sebagai ekspresi |
| Bisa diuji dengan unit test | ✅ Mudah | Sulit, karena tidak punya nama |
| Cocok untuk | Logika yang panjang, dipakai di banyak tempat, perlu dites | Logika pendek, sekali pakai, aturan yang dikirim ke method lain |

> 💡 Aturan praktis: kalau isinya lebih dari 3–5 baris atau dipakai di lebih dari satu tempat, jadikan function. Kalau hanya aturan singkat seperti `|c| c.is_ascii_digit()`, closure lebih enak dibaca. Ingat, function bernama juga bisa dikirim ke tempat yang meminta closure.

### 3.10 Closure bersama method teks (cicipan Day 12)
Banyak method teks dan iterator menerima closure sebagai **aturan**. Inilah tempat closure paling sering dipakai.

#### Menghitung dengan aturan: `filter`, `any`, `all`
```rust
fn main() {
    let kalimat = "Saya belajar Rust 2024!";

    let vokal = kalimat
        .chars()
        .filter(|c| "aiueoAIUEO".contains(*c))
        .count();
    let angka = kalimat.chars().filter(|c| c.is_ascii_digit()).count();
    let ada_kapital = kalimat.chars().any(|c| c.is_uppercase());
    let semua_huruf = "Rust".chars().all(|c| c.is_alphabetic());

    println!("Vokal       : {vokal}");
    println!("Angka       : {angka}");
    println!("Ada kapital : {ada_kapital}");
    println!("Semua huruf : {semua_huruf}");

    println!("{:?}", kalimat.find(|c: char| c.is_ascii_digit()));
    println!("{}", "***halo!!!".trim_matches(|c| c == '*' || c == '!'));
}
```
Output:
```
Vokal       : 6
Angka       : 4
Ada kapital : true
Semua huruf : true
Some(18)
halo
```

| Method | Arti | Hasil |
|---|---|---|
| `filter` | Hanya loloskan yang aturannya `true` | Iterator baru (lalu biasanya `.count()`) |
| `any` | Adakah **minimal satu** yang memenuhi? | `bool` |
| `all` | Apakah **semuanya** memenuhi? | `bool` |
| `find` dengan closure | Posisi huruf pertama yang memenuhi | `Option<usize>` |
| `trim_matches` | Buang huruf di awal dan akhir yang memenuhi | `&str` |

Tentang `*c` di `filter`: `filter` memberikan setiap huruf sebagai **pinjaman** (`&char`), bukan `char`. `contains` butuh `char`, jadi kita ambil isinya dengan `*` (*dereference*, dibahas tuntas di Day 14). Kalau lupa, compiler menyarankan sendiri: `help: consider dereferencing here`. Method seperti `c.is_ascii_digit()` tidak butuh `*`, karena Rust otomatis "membuka" pinjaman saat memanggil method.

Kenapa kadang tipe closure harus ditulis (`|c: char|`)? `find`, `split`, dan `trim_matches` bisa menerima banyak jenis pola (char, teks, closure), jadi kadang Rust tidak bisa menebak tipe `c`. Kalau muncul `error[E0282]: type annotations needed`, tulis tipenya: `|c: char|`.

#### Memecah teks dengan aturan
`split` juga bisa menerima closure. Contoh: pecah di **semua** karakter yang bukan huruf atau angka:
```rust
fn main() {
    let teks = "halo, apa kabar? baik-baik saja!";

    for kata in teks.split(|c: char| !c.is_alphanumeric()) {
        if !kata.is_empty() {
            println!("[{kata}]");
        }
    }

    let jumlah = teks
        .split(|c: char| !c.is_alphanumeric())
        .filter(|k| !k.is_empty())
        .count();
    println!("Jumlah kata: {jumlah}");
}
```
Output:
```
[halo]
[apa]
[kabar]
[baik]
[baik]
[saja]
Jumlah kata: 6
```
Tanda baca seperti `,`, `?`, `-`, dan `!` ikut menjadi pemisah. Potongan kosong (misalnya di antara `,` dan spasi) dibuang dengan `if !kata.is_empty()` atau `.filter(|k| !k.is_empty())`.

#### Mengurutkan array of struct: `sort_by_key` dan `sort_by`
Di Day 10 kamu mengurutkan array angka dengan `sort()`. Bagaimana mengurutkan array **struct**? Struct tidak tahu harus diurutkan berdasarkan apa (nama? nilai?). Kita beri tahu dengan closure:
```rust
use std::cmp::Reverse;

struct Siswa {
    nama: String,
    nilai: u32,
}

fn main() {
    let mut kelas = [
        Siswa {
            nama: String::from("Komang"),
            nilai: 88,
        },
        Siswa {
            nama: String::from("Budi"),
            nilai: 75,
        },
        Siswa {
            nama: String::from("Ayu"),
            nilai: 92,
        },
        Siswa {
            nama: String::from("Dewi"),
            nilai: 80,
        },
    ];

    kelas.sort_by_key(|s| s.nilai);
    println!("Nilai terkecil dulu:");
    for s in &kelas {
        println!("  {:<8}{:>3}", s.nama, s.nilai);
    }

    kelas.sort_by_key(|s| Reverse(s.nilai));
    println!("Nilai terbesar dulu:");
    for s in &kelas {
        println!("  {:<8}{:>3}", s.nama, s.nilai);
    }

    kelas.sort_by(|a, b| a.nama.cmp(&b.nama));
    println!("Urut nama:");
    for s in &kelas {
        println!("  {:<8}{:>3}", s.nama, s.nilai);
    }
}
```
Output:
```
Nilai terkecil dulu:
  Budi     75
  Dewi     80
  Komang   88
  Ayu      92
Nilai terbesar dulu:
  Ayu      92
  Komang   88
  Dewi     80
  Budi     75
Urut nama:
  Ayu      92
  Budi     75
  Dewi     80
  Komang   88
```

Membedah kodenya:
- `sort_by_key`: "urutkan berdasarkan **kunci** ini". Closure-nya menerima satu siswa dan mengembalikan nilai yang dibandingkan (`s.nilai`).
- `Reverse(s.nilai)`: pembungkus dari `std::cmp` yang **membalik** urutan, yang besar dianggap kecil. Hasilnya urutan dari besar ke kecil.
- `sort_by`: closure-nya menerima **dua** siswa (`a` dan `b`) dan memutuskan urutannya dengan `cmp` (Day 10). Cocok untuk kunci berupa `String`, supaya teksnya tidak perlu disalin.

> 💡 Semua contoh ini akan jauh lebih kuat besok. Di Day 12 kamu akan merangkai `filter`, `map`, dan kawan-kawannya pada `Vec`, dan closure adalah bahan bakar utamanya.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| Closure yang sama dipanggil dengan angka, lalu dengan teks | `error[E0308]: mismatched types` ... `expected because the closure was earlier called with an argument of type {integer}` | Satu closure, satu tipe. Buat dua closure atau function generic |
| Closure yang mengubah variable tidak ditandai `mut` | `error[E0596]: cannot borrow klik as mutable, as it is not declared as mutable` | `let mut klik = ...` |
| Membaca variable di antara dua panggilan closure `mut` | `error[E0502]: cannot borrow ... as immutable because it is also borrowed as mutable` | Baca variable-nya setelah pemakaian terakhir closure |
| Memakai variable setelah `move` ke closure | `error[E0382]: borrow of moved value` | Jangan pakai `move`, atau `clone()` dulu sebelum dipindah |
| Memanggil closure `FnOnce` dua kali | `error[E0382]: use of moved value` ... `closure cannot be invoked more than once` | Panggil sekali saja, atau kembalikan salinan (`hadiah.clone()`) |
| Mengembalikan closure tanpa `move` | `error[E0373]: closure may outlive the current function` | Tambahkan `move` |
| Parameter `impl Fn()` diberi closure yang mengubah variable | `error[E0594]: cannot assign to ..., as it is a captured variable in a Fn closure` | Ganti parameter menjadi `mut f: impl FnMut()` |
| `aksi: impl FnMut()` lalu `aksi()` | `error[E0596]: cannot borrow aksi as mutable` | Tulis `mut aksi: impl FnMut()` |
| Di dalam `filter`, menulis `contains(c)` tanpa `*` | `error[E0277]: the trait bound &char: Pattern is not satisfied` | Pakai `*c` |
| `split` dengan closure tanpa tipe parameter | `error[E0282]: type annotations needed` | Tulis tipenya, misalnya `c: char` |

### ✍️ Latihan mini
1. Buat closure `luas_persegi_panjang` dengan dua parameter `p` dan `l` (`f64`), lalu cetak hasilnya untuk `3.0 × 4.5` dengan 2 digit di belakang koma.
2. Buat `let mut tabungan = 0;` dan closure `mut setor` yang menerima jumlah uang dan menambahkannya ke `tabungan`. Panggil 3 kali, lalu cetak total tabungan.
3. Tulis function `hitung_jika(teks: &str, aturan: impl Fn(char) -> bool) -> usize` yang menghitung huruf yang memenuhi `aturan`. Panggil dengan aturan "huruf kapital", "angka", dan "bukan spasi".
4. Tulis function `pembuat_pengali(n: i32) -> impl Fn(i32) -> i32`. Buat `kali_dua` dan `kali_sepuluh`, lalu tulis unit test untuk keduanya.
5. Punya array `["mangga", "apel", "semangka", "jeruk"]`. Urutkan berdasarkan **panjang** kata dengan `sort_by_key`, lalu cetak dengan `join(", ")`.

---

## 4. Rangkuman

| Topik | Inti |
|---|---|
| `chars()` / `bytes()` / `char_indices()` | Huruf demi huruf, byte demi byte, atau huruf beserta posisi byte-nya |
| `split` vs `split_whitespace` | `split(' ')` bisa menghasilkan potongan kosong. Untuk kata, pakai `split_whitespace()` |
| `lines()`, `split_once` | Pecah per baris. Pecah jadi dua di pemisah pertama, hasilnya `Option` |
| `find` / `rfind` | Posisi byte kemunculan pertama/terakhir, hasilnya `Option<usize>` |
| `strip_prefix` / `strip_suffix` | Cek awalan/akhiran sekaligus buang, hasilnya `Option<&str>` |
| `replace`, `replacen`, `repeat` | Membuat `String` baru. Teks asli tidak berubah |
| Membalik | `chars().rev().collect::<String>()` |
| `insert`, `insert_str`, `remove`, `pop`, `truncate`, `clear` | Mengubah `String` yang `mut`. Posisi dalam byte, harus di batas huruf |
| `capacity` vs `len` | Kursi yang dipesan vs orang yang duduk. `with_capacity` untuk memesan di awal |
| `join` / `concat` | Gabungkan array teks, dengan atau tanpa pemisah |
| `to_string` / `parse` | Angka ke teks / teks ke angka (`parse` menghasilkan `Result`) |
| `eq_ignore_ascii_case` | Bandingkan tanpa peduli huruf besar/kecil |
| `get(a..b)` | Memotong dengan aman, hasilnya `Option` |
| Keluarga macro | `print!`, `println!`, `eprintln!` (stderr), `format!`, `write!` (perlu `use std::fmt::Write`) |
| Posisi dan nama | `{0}`, `{nama}`, `{n}` dengan `n = ...` |
| Lebar dan rata | `{:8}`, `{:<8}`, `{:^8}`, `{:>8}`. Teks bawaannya rata kiri, angka rata kanan |
| Pengisi dan nol | `{:*^20}`, `{:05}` |
| Presisi | `{:.2}` membulatkan desimal. Pada teks `{:.3}` memotong per huruf |
| Tanda, basis, ilmiah | `{:+}`, `{:b}`, `{:o}`, `{:x}`, `{:X}`, `{:#x}`, `{:e}` |
| Dari variable | `{:>lebar$}`, `{:.presisi$}` |
| Debug | `{:?}`, `{:#?}`, butuh `#[derive(Debug)]` untuk struct |
| Kurung kurawal | `{{` dan `}}` |
| `dbg!` | Intip nilai beserta file:baris, ke stderr, mengembalikan nilainya |
| `f.pad` | Membuat `Display` buatan sendiri menghormati lebar dan rata |
| Closure | Function tanpa nama (parameter di antara dua garis tegak) yang bisa membawa bekal dari sekitarnya |
| Tebakan tipe | Ditebak dari pemakaian pertama, lalu terkunci |
| Menangkap | Pinjam baca, pinjam ubah (closure harus `mut`), atau `move` (dipindah) |
| `Fn` / `FnMut` / `FnOnce` | Hanya membaca / mengubah / menghabiskan bekal |
| Closure sebagai parameter | `impl Fn(i32) -> i32` atau generic `F: Fn(i32) -> i32` |
| Closure sebagai hasil | `-> impl Fn(u32) -> u32` dengan `move` |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Kenapa `"  a  b ".split(' ')` menghasilkan potongan kosong, sedangkan `split_whitespace()` tidak?
2. Apa tipe hasil `"halo".find('l')`, dan berapa isinya?
3. Apa beda `replace` dan `replacen`?
4. Kenapa `kata.remove(4)` pada `"Kafé"` membuat program panic?
5. Apa output `println!("[{:>6.2}]", 3.14159);`?
6. Apa beda `{:05}` dan `{:0>5}` untuk angka `-42`?
7. Apa output `println!("{{{}}}", 7);`?
8. Kenapa `write!` ke `String` butuh `use std::fmt::Write;`?
9. Apa yang terjadi pada `{:>12}` kalau `impl Display` kita memakai `write!(f, ...)` saja?
10. Apa beda closure dan function dalam hal "melihat" variable di sekitarnya?
11. Closure berikut termasuk `Fn`, `FnMut`, atau `FnOnce`?
    ```rust
    let mut total = 0;
    let mut tambah = |x: i32| total += x;
    ```
12. Kenapa `pembuat_diskon` wajib memakai `move`?

<details>
<summary>Lihat jawaban</summary>

1. `split(' ')` memotong **tepat** di setiap spasi, jadi di antara dua spasi berdampingan (dan sebelum spasi pertama di awal teks) muncul potongan kosong. `split_whitespace()` menganggap deretan spasi sebagai satu pemisah dan membuang potongan kosong.
2. `Option<usize>`, isinya `Some(2)`. `h` di posisi 0, `a` di 1, `l` di 2.
3. `replace` mengganti **semua** kemunculan. `replacen(a, b, n)` hanya mengganti `n` kemunculan pertama.
4. Posisi di `String` dihitung dalam byte. `é` menempati byte 3 dan 4, jadi posisi 4 ada di **tengah** huruf `é`. Rust menolak memotong huruf menjadi setengah.
5. `[  3.14]`. Lebar 6, rata kanan, 2 digit di belakang koma (`3.14` ada 4 karakter, jadi ditambah 2 spasi di kiri).
6. `{:05}` paham tanda minus: `-0042`. `{:0>5}` hanya mengisi kotak kosong dengan `0` di kiri: `00-42`.
7. `{7}`. `{{` menjadi `{`, `{}` diisi `7`, dan `}}` menjadi `}`.
8. Karena `write!` memanggil method dari trait `Write`, dan method dari trait hanya bisa dipakai kalau trait-nya sudah di-`use` (masuk scope).
9. Lebarnya diabaikan, teks tercetak tanpa tambahan spasi. Supaya dihormati, susun teksnya lalu panggil `f.pad(&teks)`.
10. Function **tidak bisa** memakai variable lokal milik function lain. Closure **bisa** memakai (menangkap) variable dari tempat ia dibuat.
11. `FnMut`, karena ia **mengubah** `total`. Itu sebabnya `tambah` harus `mut`.
12. `persen` adalah parameter yang mati saat `pembuat_diskon` selesai. Closure yang dikembalikan masih hidup setelah itu, jadi ia harus **memiliki** salinan `persen` sendiri, bukan meminjamnya.

</details>

---

## 5. Challenge

### 🟡 Pengolah Teks
Buat project baru `pengolah_teks` yang berisi beberapa function pengolah teks, lalu mencetak laporan dalam bentuk tabel yang rapi.

**Function yang wajib dibuat:**

| Function | Tugas | Contoh |
|---|---|---|
| `hitung_vokal(teks: &str) -> usize` | Hitung huruf vokal (a, i, u, e, o), besar maupun kecil | `"saya suka rust"` menjadi `5` |
| `hitung_kata(teks: &str) -> usize` | Hitung jumlah kata, spasi berlebih tidak boleh mengacaukan hitungan | `"  banyak   spasi  "` menjadi `2` |
| `balik_kata(teks: &str) -> String` | Balik **urutan kata** (bukan huruf) | `"saya suka rust"` menjadi `"rust suka saya"` |
| `judul_kapital(teks: &str) -> String` | Huruf pertama setiap kata besar, sisanya kecil | `"belajar rust itu seru"` menjadi `"Belajar Rust Itu Seru"` |
| `sensor(teks: &str, kata: &str) -> String` | Ganti setiap `kata` dengan bintang sepanjang kata itu | `sensor("kamu bodoh sekali", "bodoh")` menjadi `"kamu ***** sekali"` |
| `olah(teks: &str, f: impl Fn(&str) -> String) -> String` | Terapkan closure `f` ke teks | Lihat baris `Teriak`, `Tanpa vokal`, dan `Potong` di contoh output |

**Contoh output** (untuk teks `"saya suka belajar rust karena rust itu seru"`):
```
============== PENGOLAH TEKS ===============
Teks asli     : saya suka belajar rust karena rust itu seru
--------------------------------------------
Jumlah kata   :     8
Jumlah vokal  :    16
Jumlah huruf  :    36
--------------------------------------------
Balik kata    : seru itu rust karena rust belajar suka saya
Judul         : Saya Suka Belajar Rust Karena Rust Itu Seru
Sensor 'rust' : saya suka belajar **** karena **** itu seru
--------------------------------------------
Teriak        : SAYA SUKA BELAJAR RUST KARENA RUST ITU SERU!!!
Tanpa vokal   : sy sk bljr rst krn rst t sr
Potong        : saya suka ...
============================================
```

**Syarat:**
- Semua function di tabel di atas ada dan dipakai di `main`.
- **Tanpa `Vec`** (itu materi besok). Cukup method teks, loop, dan `String` yang disusun sedikit demi sedikit.
- Minimal satu closure memakai **bekal** dari luar (misalnya `Potong` di atas memakai variable `panjang` dari `main`).
- Laporan memakai formatting: judul di tengah dengan karakter pengisi (`{:=^lebar$}`), label rata kiri dengan lebar tetap, angka rata kanan.
- Baris `Teriak`, `Tanpa vokal`, dan `Potong` dibuat dengan memanggil `olah` dan closure yang berbeda-beda.
- Minimal **6 unit test**, termasuk test dengan **teks kosong** `""` untuk setiap function (tidak boleh panic!).
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**.
- `cargo test` harus lulus semua.

**Petunjuk:**
- `hitung_vokal`: `teks.chars().filter(|c| "aiueoAIUEO".contains(*c)).count()`. Boleh juga dengan `for` dan penghitung `mut`.
- `hitung_kata`: ingat jebakan `split(' ')` vs `split_whitespace()`.
- `balik_kata`: tanpa `Vec`, susun `String` baru di dalam loop. Ada dua cara:
  - `teks.split_whitespace().rev()` memberi kata-kata dari **belakang**.
  - `teks.rsplit(' ')` juga memotong dari belakang, tapi hati-hati dengan spasi ganda (potongan kosong).
  - Supaya tidak ada spasi di awal hasil, tambahkan spasi **hanya** kalau `hasil` belum kosong: `if !hasil.is_empty() { hasil.push(' '); }`.
- `judul_kapital`: buat dulu function `kapital(kata: &str) -> String` seperti di bagian 1.4, lalu tambahkan `.to_lowercase()` untuk sisa hurufnya. Pakai di dalam loop `split_whitespace()`.
- `sensor`: `"*".repeat(kata.chars().count())` membuat bintang sepanjang kata (pakai `chars().count()`, bukan `len()`, supaya benar untuk huruf beraksen). Hati-hati: `"halo".replace("", "*")` menghasilkan `*h*a*l*o*`! Kalau `kata` kosong, kembalikan teks aslinya saja.
- `olah`: isinya cukup satu baris, `f(teks)`.
- Closure `Tanpa vokal` bisa memakai `.filter(...)` lalu `.collect()`, karena `olah` sudah memberi tahu bahwa hasilnya `String`.
- Closure `Potong` bisa memakai presisi dari variable: `format!("{t:.panjang$}...")`.
- Untuk test, kamu bisa mengirim function bernama ke `olah`: `olah("", judul_kapital)`.

**Bonus:**
- `sensor` yang **tidak peduli huruf besar/kecil**: `"Rust"`, `"RUST"`, dan `"rust"` semuanya tersensor.
- Function `kata_terpanjang(teks: &str) -> Option<String>` yang mengembalikan `None` untuk teks kosong.
- Function `adalah_palindrom(teks: &str) -> bool` yang mengabaikan spasi dan huruf besar/kecil (`"Kasur ini rusak"` adalah palindrom).
- Tambahkan baris `Rata-rata huruf per kata` dengan 2 digit di belakang koma (hati-hati pembagian dengan nol untuk teks kosong).
- Buat `fn pembuat_sensor(kata: &str) -> impl Fn(&str) -> String` yang menghasilkan closure sensor untuk satu kata tertentu, lalu pakai bersama `olah`.

---

⬅️ **Sebelumnya: [Day 10: Generic, Operator & Option](../D10-Generic-Option/README.md)**

➡️ **Selanjutnya: [Day 12: Collection & Iterator](../D12-Collection-Iterator/README.md)**
