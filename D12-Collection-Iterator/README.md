# 🦀 Day 12: Collection & Iterator

> **Target hari ini:** kamu bisa menyimpan data yang jumlahnya berubah-ubah dengan `Vec`, `VecDeque`, `HashMap`, `HashSet`, dan kerabatnya, tahu kapan memakai yang mana, lalu mengolah datanya dengan rantai **iterator** (`map`, `filter`, `collect`, dan teman-temannya) tanpa loop index manual.
>
> ⏱️ Perkiraan waktu: 5–6 jam. Tingkat kesulitannya 🟡 sedang, tapi materinya banyak. Kalau perlu, pecah menjadi 2 hari: hari pertama bagian 1 sampai 4 (Collection), hari kedua bagian 5 (Iterator) dan Challenge.

> 💡 Hampir semua program nyata menyimpan "banyak data": daftar user, isi keranjang belanja, jumlah kemunculan kata, antrean pesanan. Collection dan iterator adalah alat yang akan kamu pakai **setiap hari** sebagai programmer Rust, termasuk nanti saat membuat REST API.

## Daftar Isi
1. [Collection](#1-collection)
2. [Sequences](#2-sequences)
   - [2.1 Membuat Vec](#21-membuat-vec)
   - [2.2 Menambah dan mengambil dari belakang](#22-menambah-dan-mengambil-dari-belakang)
   - [2.3 Mengakses elemen: index vs get](#23-mengakses-elemen-index-vs-get)
   - [2.4 Panjang, kosong, dan mencari isi](#24-panjang-kosong-dan-mencari-isi)
   - [2.5 Menyisipkan dan menghapus di tengah](#25-menyisipkan-dan-menghapus-di-tengah)
   - [2.6 Mengurutkan dan membuang duplikat](#26-mengurutkan-dan-membuang-duplikat)
   - [2.7 Menggabung, menyaring, mengosongkan](#27-menggabung-menyaring-mengosongkan)
   - [2.8 Slice dari Vec](#28-slice-dari-vec)
   - [2.9 Loop: iter, iter_mut, into_iter](#29-loop-iter-iter_mut-into_iter)
   - [2.10 Ownership di dalam Vec](#210-ownership-di-dalam-vec)
   - [2.11 Meminjam sambil menambah isi](#211-meminjam-sambil-menambah-isi)
   - [2.12 Vec berisi struct](#212-vec-berisi-struct)
   - [2.13 VecDeque: antrean dua arah](#213-vecdeque-antrean-dua-arah)
   - [2.14 LinkedList](#214-linkedlist)
3. [Maps](#3-maps)
   - [3.1 Membuat HashMap, insert, dan get](#31-membuat-hashmap-insert-dan-get)
   - [3.2 Mengecek, menghapus, dan menimpa](#32-mengecek-menghapus-dan-menimpa)
   - [3.3 Pola entry: menghitung kata](#33-pola-entry-menghitung-kata)
   - [3.4 or_insert_with dan or_default](#34-or_insert_with-dan-or_default)
   - [3.5 Iterasi HashMap](#35-iterasi-hashmap)
   - [3.6 Ownership kunci dan nilai](#36-ownership-kunci-dan-nilai)
   - [3.7 BTreeMap: map yang selalu urut](#37-btreemap-map-yang-selalu-urut)
   - [3.8 HashMap vs BTreeMap](#38-hashmap-vs-btreemap)
4. [Sets](#4-sets)
   - [4.1 HashSet: kumpulan tanpa kembar](#41-hashset-kumpulan-tanpa-kembar)
   - [4.2 Operasi himpunan](#42-operasi-himpunan)
   - [4.3 Membuang duplikat dari Vec](#43-membuang-duplikat-dari-vec)
   - [4.4 BTreeSet: set yang selalu urut](#44-btreeset-set-yang-selalu-urut)
5. [Iterators](#5-iterators)
   - [5.1 Trait Iterator dan next](#51-trait-iterator-dan-next)
   - [5.2 Iterator itu malas (lazy)](#52-iterator-itu-malas-lazy)
   - [5.3 Sumber iterator](#53-sumber-iterator)
   - [5.4 Adaptor: mengubah aliran data](#54-adaptor-mengubah-aliran-data)
   - [5.5 Consumer: menghabiskan iterator](#55-consumer-menghabiskan-iterator)
   - [5.6 Merangkai pipeline](#56-merangkai-pipeline)
   - [5.7 for loop vs iterator](#57-for-loop-vs-iterator)
   - [5.8 Membuat iterator sendiri](#58-membuat-iterator-sendiri)
   - [5.9 Iterator pada HashMap](#59-iterator-pada-hashmap)
6. [Rangkuman](#6-rangkuman)
7. [Challenge](#7-challenge)

---

## 1. Collection

### 🤔 Apa itu?
**Collection** adalah wadah yang menyimpan **banyak nilai sekaligus**, dan jumlah isinya **boleh berubah** saat program berjalan.

Di Day 3 kamu sudah kenal **array**. Array itu seperti **kotak telur**: dari pabrik sudah ditentukan isinya 10 lubang. Kamu tidak bisa menambah lubang ke-11.

Collection lebih mirip **rak buku yang bisa diperpanjang**: hari ini isinya 3 buku, besok 30 buku, lusa tinggal 5. Rak menyesuaikan sendiri.

```rust
fn main() {
    let angka = [10, 20, 30]; // array: ukurannya tetap 3
    println!("{angka:?}");

    let mut daftar = vec![10, 20, 30]; // Vec: collection yang bisa bertambah
    daftar.push(40);
    daftar.push(50);
    println!("{daftar:?}");
}
```
Output:
```
[10, 20, 30]
[10, 20, 30, 40, 50]
```

Kalau kamu mencoba `push` ke array:
```rust
fn main() {
    let mut angka = [10, 20, 30];
    angka.push(40);
}
```
```
error[E0599]: no method named `push` found for array `[{integer}; 3]` in the current scope
 --> src/main.rs:3:11
  |
3 |     angka.push(40);
  |           ^^^^ method not found in `[{integer}; 3]`
```
Artinya: "array tidak punya method `push`". Array memang tidak bisa bertambah.

### Array vs collection
| | Array `[T; N]` | Collection (misalnya `Vec<T>`) |
|---|---|---|
| Ukuran | Tetap, ditentukan saat menulis kode | Bisa bertambah dan berkurang saat program jalan |
| Tempat data | Stack | Isinya di **heap** |
| Contoh | `[1, 2, 3]` | `vec![1, 2, 3]` |
| Cocok untuk | Data yang jumlahnya pasti (7 hari, 12 bulan) | Data dari user, file, database, yang jumlahnya tidak pasti |

### Kenapa isinya di heap?
Ingat lagi Day 6: **stack** itu cepat tapi ukurannya harus diketahui sejak awal. **Heap** lebih fleksibel, cocok untuk data yang bisa membesar.

Collection bekerja persis seperti `String` (yang sebenarnya juga sebuah collection berisi huruf). Di stack hanya ada "kartu info" kecil, sedangkan isinya di heap:
```
       STACK                          HEAP
 daftar ┌──────────────┐         ┌────┬────┬────┬────┬────┬────┬────┬────┐
        │ ptr      ────┼────────▶│ 10 │ 20 │ 30 │ 40 │ 50 │    │    │    │
        │ len      = 5 │         └────┴────┴────┴────┴────┴────┴────┴────┘
        │ capacity = 8 │           terisi 5                 kosong, siap dipakai
        └──────────────┘
```
- **ptr** (*pointer*): alamat tempat isi disimpan di heap
- **len** (*length*): berapa elemen yang **sudah terisi**
- **capacity**: berapa elemen yang **muat** sebelum perlu pindah ke tempat yang lebih besar

Kalau rak penuh (len = capacity) lalu kamu menambah lagi, Rust menyiapkan rak baru yang lebih besar, memindahkan semua isinya, lalu membuang rak lama. Ini terjadi otomatis, kamu tidak perlu mengurusnya.

> 💡 Angka capacity di gambar hanya contoh. Seberapa besar capacity bertambah adalah urusan internal Rust dan bisa berbeda. Yang perlu kamu ingat: `len` adalah jumlah isi, `capacity` adalah ruang yang sudah dipesan.

### Isi `std::collections`
Rust menyediakan beberapa collection di **standard library** (library bawaan, namanya `std`). `Vec` dan `String` sudah otomatis tersedia. Yang lain harus di-`use` dulu dari `std::collections`, misalnya `use std::collections::HashMap;`.

| Collection | Jenis | Analogi | Kapan dipakai |
|---|---|---|---|
| `Vec<T>` | Sequence | Rak buku yang bisa diperpanjang | **Pilihan default.** Daftar berurutan, tambah/ambil di belakang |
| `VecDeque<T>` | Sequence | Antrean loket, bisa masuk dan keluar dari depan maupun belakang | Antrean: yang datang duluan dilayani duluan |
| `LinkedList<T>` | Sequence | Rangkaian gerbong kereta | Sangat jarang. Hampir selalu kalah cepat dari `Vec` atau `VecDeque` |
| `HashMap<K, V>` | Map | Kamus atau buku telepon | Mencari nilai berdasarkan **kunci**, sangat cepat, urutannya acak |
| `BTreeMap<K, V>` | Map | Kamus yang selalu urut abjad | Sama seperti `HashMap`, tapi kuncinya selalu terurut |
| `HashSet<T>` | Set | Daftar hadir yang tidak mungkin berisi nama ganda | Menyimpan nilai **unik**, cek "ada atau tidak" dengan cepat |
| `BTreeSet<T>` | Set | Daftar hadir yang unik dan urut abjad | Nilai unik yang ingin selalu terurut |
| `BinaryHeap<T>` | Priority queue | Antrean UGD: pasien paling parah dilayani duluan | Selalu mengambil nilai **terbesar** lebih dulu |

Istilah di kolom "Jenis":
- **Sequence** (urutan): data disimpan berurutan, diakses berdasarkan posisi (0, 1, 2, ...)
- **Map** (peta): pasangan **kunci → nilai** (*key → value*), diakses berdasarkan kunci, misalnya `"Komang" → "0812-1111"`
- **Set** (himpunan): kumpulan nilai tanpa duplikat, seperti himpunan di pelajaran matematika
- **Priority queue** (antrean prioritas): antrean yang urutannya ditentukan oleh "pentingnya" nilai, bukan waktu datang

Contoh singkat `BinaryHeap`, supaya kamu tahu rasanya:
```rust
use std::collections::BinaryHeap;

fn main() {
    let mut ugd = BinaryHeap::new();
    ugd.push(3); // tingkat keparahan pasien
    ugd.push(9);
    ugd.push(5);

    println!("{:?}", ugd.pop());
    println!("{:?}", ugd.pop());
    println!("{:?}", ugd.pop());
    println!("{:?}", ugd.pop());
}
```
Output:
```
Some(9)
Some(5)
Some(3)
None
```
Selalu yang terbesar keluar duluan, tidak peduli urutan masuknya. Hari ini fokus kita adalah `Vec`, `VecDeque`, `HashMap`, `BTreeMap`, `HashSet`, dan `BTreeSet`.

### Cara memilih collection
```
Butuh menyimpan banyak data?
│
├─ Cari berdasarkan kunci (nama → nomor, kata → jumlah)?
│     ├─ Butuh hasil terurut?  ──▶ BTreeMap
│     └─ Tidak                 ──▶ HashMap
│
├─ Hanya peduli "ada atau tidak" dan tidak boleh ganda?
│     ├─ Butuh hasil terurut?  ──▶ BTreeSet
│     └─ Tidak                 ──▶ HashSet
│
├─ Antrean (masuk belakang, keluar depan)?  ──▶ VecDeque
├─ Selalu ambil yang terbesar dulu?          ──▶ BinaryHeap
│
└─ Selain itu (daftar biasa)                 ──▶ Vec  ✅ (pilihan default)
```

> 💡 Kalau ragu, pakai `Vec`. Di sebagian besar program, `Vec` adalah jawaban yang benar.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `angka.push(4)` dengan `angka` sebuah array | `E0599 no method named push found for array` | Pakai `Vec`: `let mut angka = vec![1, 2, 3];` |
| `HashMap::new()` tanpa `use` | `cannot find type HashMap in this scope` (kode E0425 dan E0433) | Tambahkan `use std::collections::HashMap;` di paling atas file. Error-nya sendiri menyarankan ini di bagian `help: consider importing this struct` |
| Memakai `LinkedList` "karena terdengar keren" | Tidak error, tapi lebih lambat | Pakai `Vec` atau `VecDeque` |

### ✍️ Latihan mini
1. Untuk setiap kasus berikut, pilih collection yang paling cocok dan jelaskan alasannya: (a) daftar nilai ulangan satu kelas, (b) nomor HP berdasarkan nama teman, (c) daftar kota yang pernah kamu kunjungi tanpa duplikat, (d) antrean pembeli di warung, (e) kamus istilah yang ingin dicetak urut abjad.
2. Dengan kata-katamu sendiri, apa beda `len` dan `capacity`?
3. Sengaja tulis `HashMap::new()` tanpa `use`, jalankan `cargo run`, lalu baca saran di bagian `help:`. Apa yang disarankan Rust?

---

## 2. Sequences

### 🤔 Apa itu?
**Sequence** adalah collection yang menyimpan data **berurutan**. Setiap elemen punya posisi (index) mulai dari 0, sama seperti array. Yang paling penting dan paling sering dipakai adalah **`Vec<T>`** (dibaca "vektor").

`<T>` artinya `Vec` adalah tipe **generic** (Day 10): `T` bisa diganti tipe apa saja. `Vec<i32>` berisi angka, `Vec<String>` berisi teks, `Vec<Siswa>` berisi struct. Tapi **semua isinya harus bertipe sama**.

Analogi: `Vec` adalah **rak buku yang bisa diperpanjang**.
```
index:   0        1        2        3
       ┌────────┬────────┬────────┬────────┐
       │ Rust   │ Go     │ Python │ C      │  ◀── push menambah di sini (belakang)
       └────────┴────────┴────────┴────────┘
```

### 2.1 Membuat Vec
Ada beberapa cara:
```rust
fn main() {
    let kosong: Vec<i32> = Vec::new(); // Vec kosong, tipenya harus ditulis
    let angka = vec![1, 2, 3]; // macro vec! dengan isi awal
    let nol = vec![0; 5]; // lima buah 0
    let buah = vec!["apel", "jeruk"]; // Vec<&str>

    println!("{kosong:?}");
    println!("{angka:?}");
    println!("{nol:?}");
    println!("{buah:?}");
}
```
Output:
```
[]
[1, 2, 3]
[0, 0, 0, 0, 0]
["apel", "jeruk"]
```

| Cara | Arti |
|---|---|
| `Vec::new()` | Membuat Vec kosong |
| `vec![a, b, c]` | Macro `vec!` membuat Vec dengan isi awal. Mirip menulis array, tapi hasilnya Vec |
| `vec![nilai; n]` | Vec berisi `n` buah `nilai` yang sama |
| `Vec::with_capacity(n)` | Vec kosong yang sudah memesan ruang untuk `n` elemen. Berguna kalau kamu sudah tahu kira-kira jumlah datanya |

Kenapa `Vec::new()` di atas perlu `: Vec<i32>`? Karena Vec itu kosong, Rust tidak bisa menebak isinya akan bertipe apa. Kalau nanti kamu `push` sesuatu, Rust bisa menebak sendiri:
```rust
fn main() {
    let mut kota = Vec::new(); // belum tahu tipenya...
    println!("isi awal: {}", kota.len());
    kota.push("Denpasar"); // ...oh, ternyata Vec<&str>
    println!("{kota:?}");
}
```
Output:
```
isi awal: 0
["Denpasar"]
```

Tanpa petunjuk sama sekali, Rust menyerah:
```rust
fn main() {
    let kosong = Vec::new();
    println!("{}", kosong.len());
}
```
```
error[E0282]: type annotations needed for `Vec<_>`
 --> src/main.rs:2:9
  |
2 |     let kosong = Vec::new();
  |         ^^^^^^   ---------- type must be known at this point
  |
help: consider giving `kosong` an explicit type, where the type for type parameter `T` is specified
  |
2 |     let kosong: Vec<T> = Vec::new();
  |               ++++++++
```
`type annotations needed` artinya "tolong tulis tipenya". Perbaikan: `let kosong: Vec<i32> = Vec::new();`.

> 💡 Kalau kamu menjalankan `cargo clippy` pada contoh-contoh hari ini, kadang muncul warning "useless use of vec!" dengan saran memakai array. Artinya: "Vec ini tidak pernah ditambah atau dikurangi, jadi array biasa sudah cukup". Saran itu benar untuk program sungguhan. Di materi ini kita sengaja memakai `vec!` supaya fokus belajar Vec.

### 2.2 Menambah dan mengambil dari belakang
- `push(nilai)`: menaruh elemen baru di **belakang**
- `pop()`: mengambil elemen **paling belakang**. Hasilnya `Option<T>` (Day 10), karena Vec bisa saja kosong

Analogi: **tumpukan piring**. Piring baru ditaruh di atas, piring yang diambil juga dari atas.
```rust
fn main() {
    let mut piring = vec![1, 2, 3];
    piring.push(4);
    println!("setelah push: {piring:?}");

    let atas = piring.pop();
    println!("pop: {atas:?}");
    println!("sisa: {piring:?}");

    let mut kosong: Vec<i32> = Vec::new();
    println!("pop dari Vec kosong: {:?}", kosong.pop());
}
```
Output:
```
setelah push: [1, 2, 3, 4]
pop: Some(4)
sisa: [1, 2, 3]
pop dari Vec kosong: None
```

Karena `pop` mengembalikan `Option`, kamu bisa mengambil isi Vec satu per satu sampai habis dengan **`while let`**: "selama `pop()` masih menghasilkan `Some(x)`, ulangi".
```rust
fn main() {
    let mut tugas = vec!["cuci piring", "sapu lantai", "belajar Rust"];

    while let Some(t) = tugas.pop() {
        println!("Mengerjakan: {t}");
    }
    println!("Sisa tugas: {}", tugas.len());
}
```
Output:
```
Mengerjakan: belajar Rust
Mengerjakan: sapu lantai
Mengerjakan: cuci piring
Sisa tugas: 0
```
Perhatikan: yang terakhir masuk, keluar duluan.

Lupa `mut`? Rust menolak, karena `push` dan `pop` mengubah isi Vec:
```rust
fn main() {
    let angka = vec![1, 2, 3];
    angka.push(4);
}
```
```
error[E0596]: cannot borrow `angka` as mutable, as it is not declared as mutable
 --> src/main.rs:3:5
  |
3 |     angka.push(4);
  |     ^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
2 |     let mut angka = vec![1, 2, 3];
  |         +++
```

### 2.3 Mengakses elemen: index vs get
Ada dua cara membaca elemen di posisi tertentu:

| Cara | Hasil kalau index ada | Hasil kalau index **tidak ada** |
|---|---|---|
| `v[i]` | Nilainya langsung | Program **panic** (berhenti paksa) |
| `v.get(i)` | `Some(&nilai)` | `None`, program tetap jalan |

```rust
fn main() {
    let nilai = vec![80, 75, 90];

    println!("Nilai pertama: {}", nilai[0]);

    match nilai.get(1) {
        Some(n) => println!("Nilai kedua: {n}"),
        None => println!("Tidak ada nilai kedua"),
    }

    match nilai.get(10) {
        Some(n) => println!("Nilai ke-11: {n}"),
        None => println!("Tidak ada nilai ke-11"),
    }

    println!("first: {:?}", nilai.first());
    println!("last : {:?}", nilai.last());
}
```
Output:
```
Nilai pertama: 80
Nilai kedua: 75
Tidak ada nilai ke-11
first: Some(80)
last : Some(90)
```
`first()` dan `last()` adalah jalan pintas untuk `get(0)` dan elemen terakhir. Keduanya juga mengembalikan `Option`, jadi aman untuk Vec kosong.

Sekarang kalau memakai `[]` dengan index yang tidak ada:
```rust
fn main() {
    let nilai = vec![80, 75, 90];
    println!("{}", nilai[10]);
}
```
Program berhasil di-compile, tapi saat dijalankan:
```
thread 'main' (12345) panicked at src/main.rs:3:25:
index out of bounds: the len is 3 but the index is 10
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```
Artinya: "index di luar batas: panjangnya 3, tapi kamu minta index 10". Angka `(12345)` adalah nomor thread, di komputermu akan berbeda.

> 💡 **Kapan pakai yang mana?** Pakai `v[i]` kalau kamu **yakin** index-nya ada (misalnya baru saja mengecek `len`). Pakai `v.get(i)` kalau index berasal dari luar (input user, hasil hitungan) dan mungkin tidak ada.

### 2.4 Panjang, kosong, dan mencari isi
```rust
fn main() {
    let nilai = vec![80, 75, 90];
    let kosong: Vec<i32> = Vec::new();

    println!("jumlah nilai : {}", nilai.len());
    println!("nilai kosong?: {}", nilai.is_empty());
    println!("kosong kosong?: {}", kosong.is_empty());
    println!("ada 90?      : {}", nilai.contains(&90));
    println!("ada 100?     : {}", nilai.contains(&100));
}
```
Output:
```
jumlah nilai : 3
nilai kosong?: false
kosong kosong?: true
ada 90?      : true
ada 100?     : false
```
- `len()` mengembalikan `usize` (tipe angka untuk ukuran dan index)
- `is_empty()` sama dengan `len() == 0`, tapi lebih jelas dibaca. Clippy menyarankan `is_empty()`
- `contains(&nilai)` menerima **referensi**, jadi tulis `&90`, bukan `90`

### 2.5 Menyisipkan dan menghapus di tengah
| Method | Fungsi | Hasil |
|---|---|---|
| `insert(i, nilai)` | Menyisipkan di posisi `i`, elemen sesudahnya bergeser ke kanan | Tidak ada |
| `remove(i)` | Menghapus elemen di posisi `i`, elemen sesudahnya bergeser ke kiri | Elemen yang dihapus |
| `swap_remove(i)` | Menghapus elemen di posisi `i`, lalu elemen **terakhir** dipindah ke lubangnya | Elemen yang dihapus |

```rust
fn main() {
    let mut antre = vec!["Ani", "Budi", "Citra", "Dewi"];

    antre.insert(1, "Komang");
    println!("setelah insert : {antre:?}");

    let keluar = antre.remove(2);
    println!("remove(2)      : {keluar}, sisa {antre:?}");

    let keluar = antre.swap_remove(0);
    println!("swap_remove(0) : {keluar}, sisa {antre:?}");
}
```
Output:
```
setelah insert : ["Ani", "Komang", "Budi", "Citra", "Dewi"]
remove(2)      : Budi, sisa ["Ani", "Komang", "Citra", "Dewi"]
swap_remove(0) : Ani, sisa ["Dewi", "Komang", "Citra"]
```

Gambar `swap_remove(0)`:
```
sebelum:  [ Ani | Komang | Citra | Dewi ]
             ▲                      │
             └──── Dewi pindah ─────┘
sesudah:  [ Dewi | Komang | Citra ]
```

> 💡 `remove` harus menggeser semua elemen di belakangnya, jadi lambat untuk Vec yang sangat besar. `swap_remove` hanya memindahkan satu elemen, jadi cepat, tapi **urutan berubah**. Pakai `swap_remove` kalau urutan tidak penting.

`insert` dan `remove` juga **panic** kalau index-nya di luar batas, sama seperti `v[i]`.

### 2.6 Mengurutkan dan membuang duplikat
Di Day 10 kamu sudah belajar membandingkan dan mengurutkan array. Vec punya method pengurutan yang sama:
```rust
use std::cmp::Reverse;

fn main() {
    let mut angka = vec![5, 3, 8, 1, 3, 5, 5];

    angka.sort();
    println!("sort    : {angka:?}");

    angka.dedup();
    println!("dedup   : {angka:?}");

    angka.reverse();
    println!("reverse : {angka:?}");

    let mut kata = vec!["semangka", "jeruk", "apel", "kiwi"];
    kata.sort_by_key(|k| k.len());
    println!("sort_by_key panjang: {kata:?}");

    kata.sort_by(|a, b| b.cmp(a));
    println!("sort_by terbalik   : {kata:?}");

    let mut skor = vec![70, 95, 80];
    skor.sort_by_key(|s| Reverse(*s));
    println!("besar ke kecil     : {skor:?}");
}
```
Output:
```
sort    : [1, 3, 3, 5, 5, 5, 8]
dedup   : [1, 3, 5, 8]
reverse : [8, 5, 3, 1]
sort_by_key panjang: ["apel", "kiwi", "jeruk", "semangka"]
sort_by terbalik   : ["semangka", "kiwi", "jeruk", "apel"]
besar ke kecil     : [95, 80, 70]
```

| Method | Fungsi |
|---|---|
| `sort()` | Urutkan dari kecil ke besar |
| `sort_by_key(closure)` | Urutkan berdasarkan "kunci" yang dihitung closure (Day 11), misalnya panjang teks |
| `sort_by(closure)` | Urutkan dengan aturan sendiri. Closure menerima dua elemen `a` dan `b`. `b.cmp(a)` artinya urutan terbalik (besar ke kecil) |
| `sort_by_key` dengan `Reverse` | Urutan terbalik berdasarkan kunci. `Reverse` (dari `use std::cmp::Reverse;`) membalik hasil perbandingan, jadi yang terbesar di depan |
| `dedup()` | Buang duplikat yang **bersebelahan** |
| `reverse()` | Balik urutan |

> 💡 Untuk mengurutkan dari besar ke kecil berdasarkan satu kunci, misalnya `nilai` di dalam struct, cara yang disukai clippy adalah `v.sort_by_key(|s| Reverse(s.nilai))`. Kalau kamu menulis `v.sort_by(|a, b| b.nilai.cmp(&a.nilai))`, clippy akan menyarankan versi `Reverse` ini ("consider using sort_by_key").

> 💡 `dedup` hanya membuang duplikat yang **berdempetan**. `[1, 3, 1]` tetap `[1, 3, 1]`. Karena itu biasanya `sort()` dulu, baru `dedup()`.

`"apel"` dan `"kiwi"` sama-sama 4 huruf. Siapa yang di depan? `sort_by_key` itu **stabil** (*stable*): kalau kuncinya sama, urutan aslinya dipertahankan. Di data asli `"apel"` ada di index 2 dan `"kiwi"` di index 3, jadi `"apel"` tetap di depan.

### 2.7 Menggabung, menyaring, mengosongkan
```rust
fn main() {
    let mut a = vec![1, 2, 3];
    let b = vec![4, 5];

    a.extend(b); // b dipindahkan (move) ke dalam a
    a.extend([6, 7, 8]);
    println!("extend : {a:?}");

    a.retain(|x| x % 2 == 0); // simpan yang genap saja
    println!("retain : {a:?}");

    a.truncate(2); // potong, sisakan 2 elemen pertama
    println!("truncate: {a:?}");

    a.clear(); // kosongkan
    println!("clear  : {a:?}, kosong? {}", a.is_empty());
}
```
Output:
```
extend : [1, 2, 3, 4, 5, 6, 7, 8]
retain : [2, 4, 6, 8]
truncate: [2, 4]
clear  : [], kosong? true
```

| Method | Fungsi |
|---|---|
| `extend(x)` | Menambahkan semua isi `x` (Vec lain, array, dll.) ke belakang |
| `retain(closure)` | **Menyimpan** elemen yang closure-nya menghasilkan `true`, membuang sisanya |
| `truncate(n)` | Menyisakan `n` elemen pertama |
| `clear()` | Menghapus semua isi. `len` jadi 0 |

> 💡 `extend(b)` mengambil kepemilikan `b` (move), jadi `b` tidak bisa dipakai lagi. Kalau masih butuh `b`, tulis `a.extend(&b);` untuk tipe `Copy` seperti angka, atau `a.extend(b.clone());`.

### 2.8 Slice dari Vec
Di Day 7 kamu belajar **slice**: "jendela" yang melihat sebagian isi tanpa menyalin. Vec bisa di-slice persis seperti array:
```rust
fn total(data: &[i32]) -> i32 {
    let mut hasil = 0;
    for n in data {
        hasil += n;
    }
    hasil
}

fn main() {
    let nilai = vec![10, 20, 30, 40, 50];

    let tengah = &nilai[1..4];
    println!("tengah: {tengah:?}");

    println!("total semua : {}", total(&nilai));
    println!("total tengah: {}", total(tengah));
    println!("total array : {}", total(&[1, 2, 3]));
}
```
Output:
```
tengah: [20, 30, 40]
total semua : 150
total tengah: 90
total array : 6
```
Perhatikan parameter `total` bertipe `&[i32]`, bukan `&Vec<i32>`. Dengan `&[i32]`, function itu bisa menerima `&Vec<i32>` (otomatis diubah jadi slice), slice sebagian, **dan** array. Lebih fleksibel.

> 💡 Kalau kamu menulis `fn total(data: &Vec<i32>)`, `cargo clippy` akan memberi warning: "writing &Vec instead of &[_] involves a new object where a slice will do". Aturan praktis: **parameter yang hanya membaca, pakai `&[T]`**. Mirip aturan `&str` lebih baik daripada `&String` di Day 7.

### 2.9 Loop: iter, iter_mut, into_iter
Ada tiga cara melakukan `for` pada Vec, dan bedanya ada di **ownership**:

| Ditulis | Sama dengan | Isi variabel loop | Vec setelah loop |
|---|---|---|---|
| `for x in &v` | `for x in v.iter()` | `&T` (meminjam, hanya baca) | Masih bisa dipakai |
| `for x in &mut v` | `for x in v.iter_mut()` | `&mut T` (meminjam, boleh ubah) | Masih bisa dipakai, isinya mungkin berubah |
| `for x in v` | `for x in v.into_iter()` | `T` (mengambil kepemilikan) | **Tidak bisa dipakai lagi** (sudah di-move) |

Analogi: kamu punya album foto.
- `&v`: temanmu **melihat-lihat** foto, lalu mengembalikan album
- `&mut v`: temanmu **meminjam** album dan boleh menempel stiker di fotonya
- `v`: kamu **memberikan** album itu ke temanmu. Sudah bukan milikmu lagi

```rust
fn main() {
    let mut nilai = vec![70, 80, 90];

    for n in &nilai {
        print!("{n} ");
    }
    println!("<- dibaca");

    for n in &mut nilai {
        *n += 5; // * untuk mengubah nilai yang ditunjuk referensi
    }
    println!("{nilai:?} <- setelah ditambah 5");

    for n in nilai {
        print!("{n} ");
    }
    println!("<- diambil (into_iter)");
}
```
Output:
```
70 80 90 <- dibaca
[75, 85, 95] <- setelah ditambah 5
75 85 95 <- diambil (into_iter)
```
Di loop `&mut`, `n` bertipe `&mut i32`, jadi untuk mengubah angkanya kamu perlu `*n` (*dereference*, "ikuti referensinya ke nilai aslinya"), seperti di Day 7.

Kalau memakai `nilai` setelah `for n in nilai`:
```rust
fn main() {
    let nilai = vec![70, 80, 90];
    for n in nilai {
        println!("{n}");
    }
    println!("{nilai:?}");
}
```
```
error[E0382]: borrow of moved value: `nilai`
   --> src/main.rs:6:16
    |
  2 |     let nilai = vec![70, 80, 90];
    |         ----- move occurs because `nilai` has type `Vec<i32>`, which does not implement the `Copy` trait
  3 |     for n in nilai {
    |              ----- `nilai` moved due to this implicit call to `.into_iter()`
...
  6 |     println!("{nilai:?}");
    |                ^^^^^ value borrowed here after move
```
Pesan `moved due to this implicit call to .into_iter()` artinya: `for n in nilai` diam-diam memanggil `into_iter()`, yang mengambil kepemilikan Vec. Perbaikan: `for n in &nilai`.

> 💡 Aturan praktis: **default-nya pakai `for x in &v`**. Pakai `&mut v` kalau ingin mengubah isi. Pakai `v` (tanpa `&`) hanya kalau Vec itu memang tidak dibutuhkan lagi.

### 2.10 Ownership di dalam Vec
Vec adalah **pemilik** semua isinya. Untuk angka (tipe `Copy`, Day 6) ini tidak terasa. Tapi untuk `String`, kamu tidak bisa "mencabut" satu String keluar begitu saja:
```rust
fn main() {
    let nama = vec![String::from("Komang"), String::from("Budi")];
    let pertama = nama[0];
    println!("{pertama}");
}
```
```
error[E0507]: cannot move out of index of `Vec<String>`
 --> src/main.rs:3:19
  |
3 |     let pertama = nama[0];
  |                   ^^^^^^^ move occurs because value has type `String`, which does not implement the `Copy` trait
  |
help: consider borrowing here
  |
3 |     let pertama = &nama[0];
  |                   +
```
Kenapa? Kalau `pertama` mengambil String itu, Vec akan punya "lubang" di index 0: slot yang isinya sudah dipindah. Rust tidak mengizinkan lubang seperti itu.

Ada beberapa perbaikan, tergantung kebutuhanmu:
```rust
fn main() {
    let mut nama = vec![
        String::from("Komang"),
        String::from("Budi"),
        String::from("Citra"),
    ];

    // 1. Pinjam saja (paling sering)
    let pertama = &nama[0];
    println!("pinjam : {pertama}");

    // 2. Salin dengan clone (Vec tetap utuh, ada biaya menyalin)
    let salinan = nama[1].clone();
    println!("clone  : {salinan}");

    // 3. Keluarkan dari Vec dengan remove (Vec jadi berkurang)
    let keluar = nama.remove(2);
    println!("remove : {keluar}, sisa {nama:?}");

    // 4. Ambil semuanya dengan into_iter (Vec habis)
    for n in nama {
        println!("milikku sekarang: {n}");
    }
}
```
Output:
```
pinjam : Komang
clone  : Budi
remove : Citra, sisa ["Komang", "Budi"]
milikku sekarang: Komang
milikku sekarang: Budi
```

### 2.11 Meminjam sambil menambah isi
Ini salah satu error yang paling sering ditemui saat memakai Vec:
```rust
fn main() {
    let mut angka = vec![1, 2, 3];
    let pertama = &angka[0];
    angka.push(4);
    println!("{pertama}");
}
```
```
error[E0502]: cannot borrow `angka` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let pertama = &angka[0];
  |                    ----- immutable borrow occurs here
4 |     angka.push(4);
  |     ^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{pertama}");
  |                ------- immutable borrow later used here
```
Aturan borrowing dari Day 7: selama ada yang **meminjam untuk membaca**, tidak boleh ada yang **mengubah**.

Kenapa Rust seketat ini? Ingat soal capacity di bagian 1. Kalau rak penuh, `push` memindahkan seluruh isi ke tempat baru di heap. Referensi `pertama` masih menunjuk ke **alamat lama** yang sudah dibuang:
```
sebelum push:   pertama ──▶ [1, 2, 3]          (alamat lama)
sesudah push:   pertama ──▶ ??? (sudah dibuang)
                angka   ──▶ [1, 2, 3, 4, _, _]  (alamat baru)
```
Di bahasa lain, ini bisa membuat program membaca "sampah" memori. Rust menangkapnya **sebelum** program jalan.

Perbaikan:
```rust
fn main() {
    let mut angka = vec![1, 2, 3];

    // Cara 1: salin nilainya (i32 itu Copy), bukan meminjam
    let pertama = angka[0];
    angka.push(4);
    println!("{pertama}");

    // Cara 2: selesaikan dulu urusan meminjam, baru ubah
    let kedua = &angka[1];
    println!("{kedua}");
    angka.push(5); // aman, kedua sudah tidak dipakai lagi
    println!("{angka:?}");
}
```
Output:
```
1
2
[1, 2, 3, 4, 5]
```

### 2.12 Vec berisi struct
Di program nyata, isi Vec biasanya struct (Day 8). Contoh daftar produk di toko:
```rust
#[derive(Debug)]
struct Produk {
    nama: String,
    harga: u32,
    stok: u32,
}

fn main() {
    let mut toko = vec![
        Produk { nama: String::from("Kopi Bali"), harga: 25000, stok: 10 },
        Produk { nama: String::from("Pie Susu"), harga: 15000, stok: 0 },
    ];
    toko.push(Produk { nama: String::from("Kacang Disco"), harga: 12000, stok: 5 });

    // Baca semua (pinjam)
    for p in &toko {
        println!("{:<13} Rp{:>6} stok {}", p.nama, p.harga, p.stok);
    }

    // Ubah semua (pinjam mutable): restock yang habis
    for p in &mut toko {
        if p.stok == 0 {
            p.stok = 20;
        }
    }

    // Urutkan berdasarkan harga termurah
    toko.sort_by_key(|p| p.harga);

    println!("--- setelah restock dan diurutkan ---");
    for p in &toko {
        println!("{:<13} Rp{:>6} stok {}", p.nama, p.harga, p.stok);
    }
    println!("Produk termurah: {:?}", toko[0]);
}
```
Output:
```
Kopi Bali     Rp 25000 stok 10
Pie Susu      Rp 15000 stok 0
Kacang Disco  Rp 12000 stok 5
--- setelah restock dan diurutkan ---
Kacang Disco  Rp 12000 stok 5
Pie Susu      Rp 15000 stok 20
Kopi Bali     Rp 25000 stok 10
Produk termurah: Produk { nama: "Kacang Disco", harga: 12000, stok: 5 }
```
`{:<13}` dan `{:>6}` adalah format rata kiri dan rata kanan dari Day 11.

### 2.13 VecDeque: antrean dua arah
`Vec` cepat untuk menambah dan mengambil di **belakang**. Tapi mengambil dari **depan** (`remove(0)`) lambat, karena semua elemen lain harus bergeser.

Untuk **antrean** (yang datang duluan, dilayani duluan), pakai **`VecDeque`** (*double-ended queue*, dibaca "vek-dek"). Ia cepat di **kedua ujung**.
```
  push_front ──▶ ┌─────┬──────┬───────┐ ◀── push_back
  pop_front  ◀── │ Ani │ Budi │ Citra │ ──▶ pop_back
                 └─────┴──────┴───────┘
                 depan                belakang
```

```rust
use std::collections::VecDeque;

fn main() {
    let mut antrean = VecDeque::new();
    antrean.push_back("Ani");
    antrean.push_back("Budi");
    antrean.push_back("Citra");
    println!("Antrean: {antrean:?}");

    antrean.push_front("Komang (prioritas)");
    println!("Ada prioritas: {antrean:?}");

    println!("Paling depan : {:?}", antrean.front());
    println!("Paling belakang: {:?}", antrean.back());

    while let Some(orang) = antrean.pop_front() {
        println!("Melayani {orang}, sisa {} orang", antrean.len());
    }
}
```
Output:
```
Antrean: ["Ani", "Budi", "Citra"]
Ada prioritas: ["Komang (prioritas)", "Ani", "Budi", "Citra"]
Paling depan : Some("Komang (prioritas)")
Paling belakang: Some("Citra")
Melayani Komang (prioritas), sisa 3 orang
Melayani Ani, sisa 2 orang
Melayani Budi, sisa 1 orang
Melayani Citra, sisa 0 orang
```

| Method | Fungsi |
|---|---|
| `push_back(x)` | Masuk dari belakang (antre biasa) |
| `push_front(x)` | Masuk dari depan (menyerobot, misalnya prioritas) |
| `pop_front()` | Keluar dari depan, hasilnya `Option` |
| `pop_back()` | Keluar dari belakang, hasilnya `Option` |
| `front()`, `back()` | Melihat ujung depan atau belakang tanpa mengeluarkan |

`VecDeque` juga punya `len`, `is_empty`, `get`, `contains`, `iter`, dan banyak method lain yang mirip `Vec`.

### 2.14 LinkedList
`LinkedList` adalah sequence yang setiap elemennya disimpan terpisah di heap, lalu saling "bergandengan" seperti gerbong kereta. Di buku pelajaran, linked list sering diajarkan. Tapi di Rust (dan di komputer modern pada umumnya), `Vec` dan `VecDeque` hampir selalu **lebih cepat**, karena isinya berdempetan di memori.

Kamu cukup tahu bahwa `LinkedList` ada. Dokumentasi resminya sendiri menyarankan memakai `Vec` atau `VecDeque`.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `let v = Vec::new();` tanpa dipakai untuk apa pun | `E0282 type annotations needed for Vec<_>` | `let v: Vec<i32> = Vec::new();` |
| `v.push(1)` dengan `let v` tanpa `mut` | `E0596 cannot borrow v as mutable` | `let mut v = ...` |
| `v[10]` dengan `v` berisi 3 elemen | Panic `index out of bounds: the len is 3 but the index is 10` | Pakai `v.get(10)` lalu tangani `None` |
| `v.contains(90)` | `E0308 mismatched types` (butuh referensi) | `v.contains(&90)` |
| `let s = nama[0];` dengan `nama: Vec<String>` | `E0507 cannot move out of index of Vec<String>` | `&nama[0]`, `nama[0].clone()`, atau `nama.remove(0)` |
| `let x = &v[0];` lalu `v.push(..)` lalu pakai `x` | `E0502 cannot borrow v as mutable because it is also borrowed as immutable` | Salin nilainya, atau selesaikan pemakaian `x` sebelum `push` |
| `for x in v` lalu pakai `v` | `E0382 borrow of moved value: v` | `for x in &v` |
| Parameter `&Vec<T>` | Clippy: "writing &Vec instead of &[_] ..." | Pakai `&[T]` |
| `dedup()` tanpa `sort()` | Tidak error, tapi duplikat yang berjauhan tetap ada | `sort()` dulu, baru `dedup()` |
| `remove(0)` berkali-kali pada Vec besar | Tidak error, tapi lambat | Pakai `VecDeque` dan `pop_front()` |

### ✍️ Latihan mini
1. Buat `Vec<String>` berisi 5 nama temanmu. Tambahkan satu nama dengan `push`, sisipkan satu nama di index 2 dengan `insert`, lalu hapus nama terakhir dengan `pop`. Cetak Vec setelah setiap langkah.
2. Dari `vec![4, 8, 15, 16, 23, 42]`, pakai `retain` untuk menyisakan angka yang lebih besar dari 10.
3. Buat function `rata_rata(data: &[f64]) -> f64`. Panggil dengan Vec utuh dan dengan slice `&v[1..3]`. Apa yang sebaiknya dikembalikan kalau slice-nya kosong?
4. Coba `let x = v[100];` lalu ganti dengan `v.get(100)`. Bandingkan apa yang terjadi.
5. Tulis ulang kode E0502 di bagian 2.11 dan perbaiki dengan dua cara.
6. Buat simulasi antrean fotokopi dengan `VecDeque`: 4 orang antre, lalu ada 1 dosen yang `push_front`. Layani semuanya dengan `while let` dan `pop_front`.

---

## 3. Maps

### 🤔 Apa itu?
**Map** menyimpan pasangan **kunci → nilai** (*key → value*). Kamu tidak mencari data berdasarkan posisi (0, 1, 2), tapi berdasarkan **kunci**.

Analogi: **buku telepon** atau **kamus**. Kamu tidak membaca kamus dari halaman 1 sampai ketemu kata "rumah". Kamu langsung lompat ke kata itu (kunci) dan membaca artinya (nilai).
```
        KUNCI (key)        NILAI (value)
     ┌──────────────┐    ┌──────────────┐
     │ "Komang"     │ ─▶ │ "0812-1111"  │
     │ "Budi"       │ ─▶ │ "0813-2222"  │
     │ "Citra"      │ ─▶ │ "0857-3333"  │
     └──────────────┘    └──────────────┘
```
Aturannya:
- Setiap kunci **unik**. Tidak ada dua "Komang" di map yang sama
- Nilai **boleh sama**. Dua orang boleh punya nilai yang sama
- Semua kunci bertipe sama, semua nilai bertipe sama

Map yang paling sering dipakai adalah **`HashMap<K, V>`**: `K` adalah tipe kunci, `V` adalah tipe nilai. Kata "hash" berasal dari cara kerjanya: kunci diubah menjadi angka (disebut *hash*) yang menunjukkan "laci" tempat nilainya disimpan. Karena itu mencarinya sangat cepat, bahkan untuk jutaan data. Efek sampingnya: **urutan isi HashMap acak**.

### 3.1 Membuat HashMap, insert, dan get
```rust
use std::collections::HashMap;

fn main() {
    let mut stok: HashMap<&str, u32> = HashMap::new();

    stok.insert("apel", 10);
    stok.insert("jeruk", 0);
    stok.insert("mangga", 7);

    println!("jumlah jenis buah: {}", stok.len());
    println!("stok apel  : {:?}", stok.get("apel"));
    println!("stok durian: {:?}", stok.get("durian"));

    match stok.get("mangga") {
        Some(jumlah) => println!("Mangga ada {jumlah} buah"),
        None => println!("Tidak jual mangga"),
    }

    // Kalau tidak ada, anggap 0
    let durian = stok.get("durian").copied().unwrap_or(0);
    println!("durian (default 0): {durian}");
}
```
Output:
```
jumlah jenis buah: 3
stok apel  : Some(10)
stok durian: None
Mangga ada 7 buah
durian (default 0): 0
```

Membedah kodenya:
| Kode | Arti |
|---|---|
| `use std::collections::HashMap;` | Wajib, karena `HashMap` tidak otomatis tersedia seperti `Vec` |
| `HashMap<&str, u32>` | Kunci bertipe `&str`, nilai bertipe `u32` |
| `insert(kunci, nilai)` | Menyimpan pasangan |
| `get(kunci)` | Mencari nilai. Hasilnya `Option<&V>`: `Some(&nilai)` kalau ada, `None` kalau tidak |
| `.copied()` | Mengubah `Option<&u32>` menjadi `Option<u32>` (menyalin angkanya keluar dari referensi) |
| `.unwrap_or(0)` | Ambil isinya, atau pakai `0` kalau `None` (Day 10) |

Kenapa `get` mengembalikan **referensi** `&V`, bukan `V`? Karena nilainya tetap milik HashMap. Kamu hanya diizinkan **melihat**, sama seperti `Vec::get`.

Kalau kamu menganggap `get` langsung menghasilkan angka:
```rust
use std::collections::HashMap;

fn main() {
    let mut stok = HashMap::new();
    stok.insert("apel", 10);
    let jumlah: u32 = stok.get("apel");
    println!("{jumlah}");
}
```
```
error[E0308]: mismatched types
 --> src/main.rs:6:23
  |
6 |     let jumlah: u32 = stok.get("apel");
  |                 ---   ^^^^^^^^^^^^^^^^ expected `u32`, found `Option<&{integer}>`
  |                 |
  |                 expected due to this
  |
  = note: expected type `u32`
             found enum `Option<&{integer}>`
```
Rust mengingatkan: hasil `get` itu `Option`, karena kuncinya bisa saja tidak ada. Tangani dengan `match`, `if let`, atau `unwrap_or`.

> 💡 HashMap juga bisa dibaca dengan `stok["apel"]`. Tapi seperti `v[10]` di Vec, ini akan **panic** dengan pesan `no entry found for key` kalau kuncinya tidak ada. Pakai `get` kalau tidak yakin.

### 3.2 Mengecek, menghapus, dan menimpa
```rust
use std::collections::HashMap;

fn main() {
    let mut skor = HashMap::new();

    let lama = skor.insert("Komang", 80);
    println!("insert pertama, nilai lama: {lama:?}");

    let lama = skor.insert("Komang", 95); // kunci sama: nilai DITIMPA
    println!("insert kedua, nilai lama  : {lama:?}");
    println!("skor Komang sekarang      : {:?}", skor.get("Komang"));

    skor.insert("Budi", 70);
    println!("ada Budi?  {}", skor.contains_key("Budi"));

    let dihapus = skor.remove("Budi");
    println!("remove Budi: {dihapus:?}");
    println!("ada Budi?  {}", skor.contains_key("Budi"));
    println!("remove Joko: {:?}", skor.remove("Joko"));
    println!("jumlah isi : {}", skor.len());
}
```
Output:
```
insert pertama, nilai lama: None
insert kedua, nilai lama  : Some(80)
skor Komang sekarang      : Some(95)
ada Budi?  true
remove Budi: Some(70)
ada Budi?  false
remove Joko: None
jumlah isi : 1
```

| Method | Fungsi | Hasil |
|---|---|---|
| `insert(k, v)` | Simpan pasangan. Kalau `k` sudah ada, nilainya **ditimpa** | `Option<V>`: nilai lama (kalau ada) |
| `contains_key(k)` | Cek apakah kunci ada | `bool` |
| `remove(k)` | Hapus pasangan dengan kunci `k` | `Option<V>`: nilai yang dihapus |
| `len()`, `is_empty()` | Jumlah pasangan, apakah kosong | `usize`, `bool` |

> 💡 Perhatikan: `insert` dengan kunci yang sudah ada **tidak error**. Nilai lama diam-diam diganti. Kalau kamu tidak ingin menimpa, pakai pola `entry` di bagian berikutnya.

### 3.3 Pola entry: menghitung kata
Tugas yang sangat umum: **menghitung berapa kali sesuatu muncul**. Misalnya menghitung kata di sebuah kalimat.

Logikanya: untuk setiap kata, kalau belum ada di map, masukkan dengan nilai 0. Lalu tambah 1. Dengan `entry`, semua itu cukup satu baris:
```rust
use std::collections::HashMap;

fn main() {
    let teks = "saya suka rust dan saya suka kopi bali";
    let mut hitung: HashMap<&str, u32> = HashMap::new();

    for kata in teks.split_whitespace() {
        let jumlah = hitung.entry(kata).or_insert(0);
        *jumlah += 1;
    }

    println!("saya: {:?}", hitung.get("saya"));
    println!("suka: {:?}", hitung.get("suka"));
    println!("rust: {:?}", hitung.get("rust"));
    println!("jumlah kata unik: {}", hitung.len());
}
```
Output:
```
saya: Some(2)
suka: Some(2)
rust: Some(1)
jumlah kata unik: 6
```

Membedah satu baris ajaibnya:
```
hitung.entry(kata)     → "buka slot untuk kunci `kata`" (entry = slot)
      .or_insert(0)    → "kalau slotnya kosong, isi dengan 0"
                         lalu kembalikan &mut u32 ke nilai di slot itu
*jumlah += 1;          → ikuti referensi (*), tambah 1
```
`or_insert` mengembalikan **referensi mutable** (`&mut u32`) ke nilai di dalam map. Karena itu kita bisa langsung menambahnya dengan `*jumlah += 1`. Tanpa `*`, kamu mencoba menambah referensinya, bukan angkanya:
```rust
use std::collections::HashMap;

fn main() {
    let mut hitung: HashMap<&str, u32> = HashMap::new();
    let jumlah = hitung.entry("rust").or_insert(0);
    jumlah += 1;
}
```
```
error[E0368]: binary assignment operation `+=` cannot be applied to type `&mut u32`
 --> src/main.rs:6:5
  |
6 |     jumlah += 1;
  |     ------^^^^^
  |     |
  |     cannot use `+=` on type `&mut u32`
  |
help: `+=` can be used on `u32` if you dereference the left-hand side
  |
6 |     *jumlah += 1;
  |     +
```

Versi satu baris yang sering kamu temui:
```rust
use std::collections::HashMap;

fn main() {
    let mut huruf: HashMap<char, u32> = HashMap::new();
    for c in "banana".chars() {
        *huruf.entry(c).or_insert(0) += 1;
    }
    println!("a = {}", huruf[&'a']);
    println!("n = {}", huruf[&'n']);
    println!("b = {}", huruf[&'b']);
}
```
Output:
```
a = 3
n = 2
b = 1
```
Di sini aman memakai `huruf[&'a']`, karena kita **yakin** hurufnya ada.

### 3.4 or_insert_with dan or_default
`or_insert(nilai)` selalu **membuat** nilainya dulu, walaupun ternyata kuncinya sudah ada (nilainya lalu dibuang). Untuk angka 0 ini tidak masalah. Tapi kalau nilai awalnya mahal dibuat, pakai **`or_insert_with(closure)`**: closure hanya dipanggil kalau kuncinya **belum ada**.
```rust
use std::collections::HashMap;

fn main() {
    let mut cache: HashMap<&str, String> = HashMap::new();

    for kota in ["Denpasar", "Ubud", "Denpasar"] {
        let sapaan = cache.entry(kota).or_insert_with(|| {
            println!("  (membuat sapaan untuk {kota})");
            format!("Selamat datang di {kota}!")
        });
        println!("{sapaan}");
    }
}
```
Output:
```
  (membuat sapaan untuk Denpasar)
Selamat datang di Denpasar!
  (membuat sapaan untuk Ubud)
Selamat datang di Ubud!
Selamat datang di Denpasar!
```
"Denpasar" yang kedua tidak membuat sapaan lagi, karena kuncinya sudah ada.

Kalau nilai awalnya cukup "nilai default" sebuah tipe (`0` untuk angka, `""` untuk String, Vec kosong untuk Vec), ada jalan pintas **`or_default()`**. Contoh: mengelompokkan nama siswa per kelas.
```rust
use std::collections::HashMap;

fn main() {
    let data = [("X-A", "Komang"), ("X-B", "Budi"), ("X-A", "Citra"), ("X-B", "Dewi"), ("X-A", "Eka")];
    let mut per_kelas: HashMap<&str, Vec<&str>> = HashMap::new();

    for (kelas, nama) in data {
        per_kelas.entry(kelas).or_default().push(nama);
    }

    println!("X-A: {:?}", per_kelas["X-A"]);
    println!("X-B: {:?}", per_kelas["X-B"]);
}
```
Output:
```
X-A: ["Komang", "Citra", "Eka"]
X-B: ["Budi", "Dewi"]
```
`or_default()` di sini sama dengan `or_insert_with(Vec::new)`. Kalau kamu menulis versi panjang itu, `cargo clippy` akan menyarankan `or_default()`.

| Method | Nilai awal dibuat kapan? | Cocok untuk |
|---|---|---|
| `or_insert(v)` | Selalu, walau tidak terpakai | Nilai murah: `0`, `false` |
| `or_insert_with(closure)` | Hanya kalau kunci belum ada | Nilai yang mahal atau perlu dihitung |
| `or_default()` | Hanya kalau kunci belum ada, memakai nilai default tipenya | `0`, `String` kosong, `Vec` kosong |

### 3.5 Iterasi HashMap
Kamu bisa melakukan `for` pada HashMap. Setiap putaran menghasilkan **tuple** `(kunci, nilai)`:
```rust
use std::collections::HashMap;

fn main() {
    let mut harga = HashMap::new();
    harga.insert("kopi", 25000);
    harga.insert("teh", 8000);
    harga.insert("jus", 15000);

    for (menu, rp) in &harga {
        println!("{menu}: Rp{rp}");
    }
}
```
Output (**urutan bisa berbeda** setiap kali dijalankan):
```
teh: Rp8000
kopi: Rp25000
jus: Rp15000
```

> ⚠️ **Penting:** urutan HashMap itu **acak** dan bisa berubah **setiap kali program dijalankan**, walaupun isinya sama. Jangan pernah membuat program atau test yang bergantung pada urutan HashMap. Kalau butuh urut, (1) pindahkan ke Vec lalu `sort`, atau (2) pakai `BTreeMap` (bagian 3.7).

Cara (1), mengurutkan sebelum dicetak:
```rust
use std::collections::HashMap;

fn main() {
    let mut harga = HashMap::new();
    harga.insert("kopi", 25000);
    harga.insert("teh", 8000);
    harga.insert("jus", 15000);

    let mut daftar = Vec::new();
    for (menu, rp) in &harga {
        daftar.push((*menu, *rp));
    }
    daftar.sort(); // tuple diurutkan berdasarkan elemen pertama dulu

    for (menu, rp) in &daftar {
        println!("{menu}: Rp{rp}");
    }
}
```
Output (selalu sama):
```
jus: Rp15000
kopi: Rp25000
teh: Rp8000
```
Di bagian 5 kamu akan belajar cara yang lebih singkat dengan iterator.

Selain `for (k, v) in &map`, ada juga:
| Ditulis | Isi setiap putaran |
|---|---|
| `for (k, v) in &map` | `(&K, &V)` |
| `for (k, v) in &mut map` | `(&K, &mut V)`: nilai boleh diubah, kunci tidak |
| `for (k, v) in map` | `(K, V)`: map di-move, tidak bisa dipakai lagi |
| `for k in map.keys()` | `&K`: kunci saja |
| `for v in map.values()` | `&V`: nilai saja |
| `for v in map.values_mut()` | `&mut V`: nilai saja, boleh diubah |

Contoh menaikkan semua harga 10%:
```rust
use std::collections::HashMap;

fn main() {
    let mut harga = HashMap::new();
    harga.insert("kopi", 25000);
    harga.insert("teh", 8000);

    for rp in harga.values_mut() {
        *rp += *rp / 10;
    }

    println!("kopi: {}", harga["kopi"]);
    println!("teh : {}", harga["teh"]);
}
```
Output:
```
kopi: 27500
teh : 8800
```

### 3.6 Ownership kunci dan nilai
`insert` **mengambil kepemilikan** kunci dan nilai, sama seperti `Vec::push`. Untuk `String`, artinya variabel aslinya tidak bisa dipakai lagi:
```rust
use std::collections::HashMap;

fn main() {
    let nama = String::from("Komang");
    let kota = String::from("Gianyar");

    let mut alamat = HashMap::new();
    alamat.insert(nama, kota);

    println!("{nama} tinggal di {kota}");
}
```
```
error[E0382]: borrow of moved value: `nama`
  --> src/main.rs:10:16
   |
 4 |     let nama = String::from("Komang");
   |         ---- move occurs because `nama` has type `String`, which does not implement the `Copy` trait
...
 8 |     alamat.insert(nama, kota);
   |                   ---- value moved here
 9 |
10 |     println!("{nama} tinggal di {kota}");
   |                ^^^^ value borrowed here after move
   |
help: consider cloning the value if the performance cost is acceptable
   |
 8 |     alamat.insert(nama.clone(), kota);
   |                       ++++++++
```
(Rust juga akan melaporkan error yang sama untuk `kota`.)

Pilihan perbaikan:
- Pakai `alamat.insert(nama.clone(), kota.clone());` kalau memang masih butuh variabel aslinya
- Cetak dulu sebelum `insert`
- Setelah insert, baca lewat map: `alamat.get("Komang")`

Kabar baiknya: walaupun kuncinya `String`, kamu bisa mencari dengan `&str` biasa. `alamat.get("Komang")` berjalan lancar, tidak perlu menulis `alamat.get(&String::from("Komang"))`.

> 💡 Kalau semua kuncimu teks tetap yang ditulis langsung di kode (misalnya `"apel"`), `HashMap<&str, ...>` lebih praktis. Kalau kuncinya berasal dari input user atau file, biasanya pakai `HashMap<String, ...>`.

### 3.7 BTreeMap: map yang selalu urut
**`BTreeMap`** cara pakainya hampir sama persis dengan `HashMap` (`insert`, `get`, `remove`, `entry`, `contains_key`), tapi isinya **selalu terurut berdasarkan kunci**. Nama "B-Tree" adalah struktur data pohon yang menjaga urutan.

Ulangi contoh hitung kata, cukup ganti `HashMap` menjadi `BTreeMap`:
```rust
use std::collections::BTreeMap;

fn main() {
    let teks = "saya suka rust dan saya suka kopi bali";
    let mut hitung: BTreeMap<&str, u32> = BTreeMap::new();

    for kata in teks.split_whitespace() {
        *hitung.entry(kata).or_insert(0) += 1;
    }

    for (kata, jumlah) in &hitung {
        println!("{kata:<5} {jumlah}");
    }
    println!("{hitung:?}");
    println!("kunci pertama: {:?}", hitung.first_key_value());
}
```
Output (selalu urut abjad):
```
bali  1
dan   1
kopi  1
rust  1
saya  2
suka  2
{"bali": 1, "dan": 1, "kopi": 1, "rust": 1, "saya": 2, "suka": 2}
kunci pertama: Some(("bali", 1))
```

### 3.8 HashMap vs BTreeMap
| | `HashMap` | `BTreeMap` |
|---|---|---|
| Urutan isi | **Acak**, bisa berubah tiap run | **Selalu urut** berdasarkan kunci |
| Kecepatan cari | Sangat cepat (rata-rata) | Cepat, sedikit lebih lambat untuk data besar |
| Syarat tipe kunci | Bisa di-hash dan dibandingkan sama (`Hash` dan `Eq`) | Bisa diurutkan (`Ord`) |
| Contoh kunci yang bisa | `String`, `&str`, angka bulat, `char`, `bool` | Sama |
| Kapan dipakai | Default, kalau urutan tidak penting | Butuh tampilan urut, laporan, ambil kunci terkecil/terbesar |

> 💡 Untuk **output yang dilihat manusia** (laporan, tabel), `BTreeMap` sering lebih nyaman karena hasilnya rapi dan sama setiap kali dijalankan. Untuk **pencarian cepat** di belakang layar, `HashMap`.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `let n: u32 = map.get("x");` | `E0308 mismatched types` (`found Option<&...>`) | `match`, `if let`, atau `map.get("x").copied().unwrap_or(0)` |
| `map["tidak_ada"]` | Panic `no entry found for key` | Pakai `get` kalau kunci belum pasti ada |
| `jumlah += 1` setelah `or_insert` | `E0368 binary assignment operation += cannot be applied to type &mut u32` | `*jumlah += 1` |
| Pakai `nama` setelah `map.insert(nama, ..)` | `E0382 borrow of moved value: nama` | `nama.clone()`, atau baca lewat `map.get` |
| Test yang mengharapkan urutan `for` pada HashMap | Kadang lulus, kadang gagal | Urutkan dulu, atau pakai `BTreeMap` |
| `insert` untuk menambah hitungan | Nilai lama tertimpa, hitungan salah | Pakai `entry(k).or_insert(0)` lalu `+= 1` |
| `or_insert_with(Vec::new)` | Clippy menyarankan `or_default()` | Pakai `or_default()` |

### ✍️ Latihan mini
1. Buat `HashMap<&str, &str>` berisi 4 ibu kota provinsi (misalnya `"Bali" → "Denpasar"`). Cetak ibu kota Bali dengan `get` dan `match`. Coba cari provinsi yang tidak ada.
2. Hitung berapa kali setiap huruf muncul di namamu (abaikan spasi). Cetak hasilnya **urut abjad** dengan `BTreeMap`.
3. Kelompokkan kata berdasarkan huruf pertamanya: `["apel", "anggur", "jeruk", "jambu", "melon"]` menjadi `BTreeMap<char, Vec<&str>>`. Gunakan `entry(..).or_default().push(..)`.
4. Buat map stok barang, lalu kurangi stok `"apel"` sebanyak 3 memakai `if let Some(s) = stok.get_mut("apel") { *s -= 3; }`. Apa yang terjadi kalau kuncinya tidak ada?
5. Jalankan contoh di bagian 3.5 (iterasi HashMap) beberapa kali. Apakah urutannya selalu sama di komputermu?

---

## 4. Sets

### 🤔 Apa itu?
**Set** adalah kumpulan nilai yang **tidak boleh kembar**. Kalau kamu memasukkan nilai yang sudah ada, set mengabaikannya.

Analogi: **daftar hadir rapat**. Komang absen sekali, lalu absen lagi karena lupa. Di daftar hadir, Komang tetap tercatat **satu kali**. Yang penting hanya "hadir atau tidak", bukan berapa kali.

Set sebenarnya seperti map yang **hanya punya kunci**, tanpa nilai. Karena itu ada dua jenis yang mirip dengan map:
- **`HashSet<T>`**: sangat cepat, urutan acak
- **`BTreeSet<T>`**: selalu terurut

### 4.1 HashSet: kumpulan tanpa kembar
```rust
use std::collections::HashSet;

fn main() {
    let mut hadir = HashSet::new();

    println!("Komang masuk? {}", hadir.insert("Komang"));
    println!("Budi masuk?   {}", hadir.insert("Budi"));
    println!("Komang lagi?  {}", hadir.insert("Komang"));

    println!("jumlah hadir: {}", hadir.len());
    println!("Budi hadir?  {}", hadir.contains("Budi"));
    println!("Citra hadir? {}", hadir.contains("Citra"));

    println!("hapus Budi: {}", hadir.remove("Budi"));
    println!("hapus Budi lagi: {}", hadir.remove("Budi"));
    println!("jumlah hadir: {}", hadir.len());
}
```
Output:
```
Komang masuk? true
Budi masuk?   true
Komang lagi?  false
jumlah hadir: 2
Budi hadir?  true
Citra hadir? false
hapus Budi: true
hapus Budi lagi: false
jumlah hadir: 1
```

| Method | Fungsi | Hasil |
|---|---|---|
| `insert(x)` | Tambahkan `x` | `true` kalau baru, `false` kalau sudah ada (diabaikan) |
| `contains(&x)` | Cek apakah `x` ada | `bool` |
| `remove(&x)` | Hapus `x` | `true` kalau tadinya ada |
| `len()`, `is_empty()` | Jumlah isi, apakah kosong | `usize`, `bool` |

Karena `insert` memberi tahu apakah nilainya baru, kamu bisa memakainya untuk mendeteksi duplikat:
```rust
use std::collections::HashSet;

fn main() {
    let pendaftar = ["Komang", "Budi", "Citra", "Budi", "Dewi", "Komang"];
    let mut sudah = HashSet::new();

    for nama in pendaftar {
        if !sudah.insert(nama) {
            println!("Peringatan: {nama} mendaftar dua kali!");
        }
    }
    println!("Pendaftar unik: {}", sudah.len());
}
```
Output:
```
Peringatan: Budi mendaftar dua kali!
Peringatan: Komang mendaftar dua kali!
Pendaftar unik: 4
```

> 💡 Set **tidak punya index**. `hadir[0]` akan error (`E0608 cannot index into a value of type HashSet<&str>`), karena set tidak punya urutan posisi. Yang bisa kamu tanyakan ke set hanyalah "apakah x ada di sini?".

### 4.2 Operasi himpunan
Ingat pelajaran himpunan di sekolah? Set di Rust punya operasi yang sama.

Contoh: siswa yang ikut klub musik dan klub bola.
```
   musik
 ┌───────────────────────┐
 │  Ani         ┌────────┼──────────────┐
 │  Komang      │  Budi  │       Dewi   │
 │              │  Citra │       Eka    │
 └──────────────┼────────┘              │
                │  irisan        bola   │
                └───────────────────────┘
```
Budi dan Citra ada di **irisan** (ikut keduanya).

| Operasi | Arti | Hasil untuk contoh ini |
|---|---|---|
| `union` (gabungan) | Ada di salah satu **atau** keduanya | Ani, Budi, Citra, Dewi, Eka, Komang |
| `intersection` (irisan) | Ada di **keduanya** | Budi, Citra |
| `difference` (selisih) | Ada di yang pertama, **tidak** di yang kedua | `musik.difference(&bola)`: Ani, Komang |
| `symmetric_difference` | Ada di **salah satu saja**, bukan keduanya | Ani, Dewi, Eka, Komang |

Operasi-operasi ini menghasilkan **iterator** (bagian 5), bukan set baru. Karena isi HashSet acak, kita kumpulkan hasilnya ke Vec dengan `.collect()` lalu `sort()` supaya rapi. Untuk sekarang, anggap saja `collect()` artinya "kumpulkan hasilnya ke sebuah collection". Detailnya ada di bagian 5.5.
```rust
use std::collections::HashSet;

fn main() {
    let musik: HashSet<&str> = HashSet::from(["Ani", "Budi", "Citra", "Komang"]);
    let bola: HashSet<&str> = HashSet::from(["Budi", "Citra", "Dewi", "Eka"]);

    let mut gabungan: Vec<&&str> = musik.union(&bola).collect();
    gabungan.sort();
    let mut irisan: Vec<&&str> = musik.intersection(&bola).collect();
    irisan.sort();
    let mut hanya_musik: Vec<&&str> = musik.difference(&bola).collect();
    hanya_musik.sort();
    let mut salah_satu: Vec<&&str> = musik.symmetric_difference(&bola).collect();
    salah_satu.sort();

    println!("union               : {gabungan:?}");
    println!("intersection        : {irisan:?}");
    println!("difference          : {hanya_musik:?}");
    println!("symmetric_difference: {salah_satu:?}");

    println!("Budi ikut keduanya? {}", musik.contains("Budi") && bola.contains("Budi"));
}
```
Output:
```
union               : ["Ani", "Budi", "Citra", "Dewi", "Eka", "Komang"]
intersection        : ["Budi", "Citra"]
difference          : ["Ani", "Komang"]
symmetric_difference: ["Ani", "Dewi", "Eka", "Komang"]
Budi ikut keduanya? true
```
- `HashSet::from([...])` membuat set langsung dari array
- `union` dan kawan-kawan menghasilkan **referensi** ke isi set. Karena isinya `&str`, hasilnya `&&str` (referensi ke referensi). Saat dicetak, tampilannya tetap seperti teks biasa

> 💡 Kalau kamu mencetak `musik.union(&bola)` tanpa mengurutkan, hasilnya juga muncul dalam urutan acak. Selalu urutkan dulu (atau pakai `BTreeSet`) kalau hasilnya untuk dibaca manusia atau dites.

Ada juga method untuk membandingkan dua set:
| Method | Pertanyaan |
|---|---|
| `a.is_subset(&b)` | Apakah semua isi `a` ada di `b`? |
| `a.is_superset(&b)` | Apakah `a` memuat semua isi `b`? |
| `a.is_disjoint(&b)` | Apakah `a` dan `b` tidak punya isi yang sama sama sekali? |

### 4.3 Membuang duplikat dari Vec
Tiga cara, tergantung kebutuhan:
```rust
use std::collections::{BTreeSet, HashSet};

fn main() {
    let kota = vec!["Ubud", "Kuta", "Ubud", "Amed", "Kuta", "Sanur"];

    // 1. Lewat HashSet: duplikat hilang, tapi urutan acak
    let unik: HashSet<&str> = kota.iter().copied().collect();
    println!("HashSet  : {} kota unik", unik.len());

    // 2. Lewat BTreeSet: duplikat hilang, hasilnya urut abjad
    let urut: BTreeSet<&str> = kota.iter().copied().collect();
    println!("BTreeSet : {urut:?}");

    // 3. Pertahankan urutan kemunculan pertama: retain + HashSet
    let mut sudah = HashSet::new();
    let mut asli = kota.clone();
    asli.retain(|k| sudah.insert(*k));
    println!("urutan asli: {asli:?}");
}
```
Output:
```
HashSet  : 4 kota unik
BTreeSet : {"Amed", "Kuta", "Sanur", "Ubud"}
urutan asli: ["Ubud", "Kuta", "Amed", "Sanur"]
```
Cara 3 cerdik: `retain` menyimpan elemen kalau closure-nya `true`. `sudah.insert(*k)` bernilai `true` hanya saat kota itu **pertama kali** dilihat. Kemunculan berikutnya menghasilkan `false`, jadi dibuang.

`iter().copied().collect()` adalah rantai iterator. Tenang, semuanya dijelaskan di bagian 5. Untuk sekarang, bacanya: "ambil setiap elemen, salin, kumpulkan ke set".

Perbandingan dengan cara `sort` dan `dedup` dari bagian 2.6:
| Cara | Hasil urut? | Urutan asli terjaga? |
|---|---|---|
| `sort()` lalu `dedup()` | ✅ Urut | ❌ |
| Kumpulkan ke `HashSet` | ❌ Acak | ❌ |
| Kumpulkan ke `BTreeSet` | ✅ Urut | ❌ |
| `retain` dan `HashSet` | ❌ | ✅ |

### 4.4 BTreeSet: set yang selalu urut
`BTreeSet` sama seperti `HashSet`, tapi isinya **selalu terurut**. Bonusnya, kamu bisa langsung mengambil nilai terkecil dan terbesar.
```rust
use std::collections::BTreeSet;

fn main() {
    let mut nilai = BTreeSet::new();
    for n in [85, 70, 92, 70, 85, 60] {
        nilai.insert(n);
    }

    println!("nilai unik : {nilai:?}");
    println!("terkecil   : {:?}", nilai.first());
    println!("terbesar   : {:?}", nilai.last());
    println!("ada 92?    : {}", nilai.contains(&92));

    let a = BTreeSet::from([1, 2, 3, 4]);
    let b = BTreeSet::from([3, 4, 5]);
    let irisan: BTreeSet<_> = a.intersection(&b).collect();
    println!("irisan a dan b: {irisan:?}");
}
```
Output:
```
nilai unik : {60, 70, 85, 92}
terkecil   : Some(60)
terbesar   : Some(92)
ada 92?    : true
irisan a dan b: {3, 4}
```
Karena `BTreeSet` sudah urut, hasil operasi himpunannya juga keluar dalam urutan yang rapi, tanpa perlu `sort`.

### ⚠️ Kesalahan umum
| Kode salah | Pesan error | Perbaikan |
|---|---|---|
| `set[0]` | `E0608 cannot index into a value of type HashSet<...>` | Set tidak punya posisi. Pakai `contains`, atau ubah ke Vec dulu |
| Mencetak `HashSet` dan berharap urutannya tetap | Urutan berubah-ubah | Urutkan dulu, atau pakai `BTreeSet` |
| `HashSet<f64>` lalu `insert(1.5)` | `E0277 the trait bound f64: Eq is not satisfied` (`f64` tidak bisa dibandingkan sama dengan pasti, karena ada `NaN`) | Simpan sebagai angka bulat (misalnya sen), atau pakai Vec |
| `set.contains(5)` | `E0308 mismatched types` (butuh referensi) | `set.contains(&5)` |
| Mengira `insert` duplikat akan error | Tidak error, hanya mengembalikan `false` | Cek nilai kembalian `insert` kalau perlu tahu |

### ✍️ Latihan mini
1. Buat `HashSet` berisi hobi kamu dan hobi temanmu. Cetak hobi yang sama (irisan) dan hobi yang hanya kamu punya (selisih), dalam keadaan urut.
2. Dari kalimat `"aku suka kopi dan kamu suka teh dan aku suka susu"`, cetak daftar kata uniknya urut abjad memakai `BTreeSet`.
3. Diberikan `vec![3, 1, 3, 2, 1, 5]`, buang duplikatnya dengan **tiga** cara di bagian 4.3. Bandingkan hasilnya.
4. Cek apakah `BTreeSet::from([1, 2])` adalah subset dari `BTreeSet::from([1, 2, 3])`.

---

## 5. Iterators

### 🤔 Apa itu?
**Iterator** adalah sesuatu yang bisa memberikan elemen **satu per satu**, setiap kali diminta, sampai habis.

Analogi: **antrean di loket yang dilayani satu per satu**. Petugas loket memanggil "Berikutnya!", lalu satu orang maju. Petugas memanggil lagi, orang berikutnya maju. Kalau antrean sudah kosong, panggilan "Berikutnya!" dijawab dengan "Sudah habis".
```
  antrean:  [ apel ] [ jeruk ] [ mangga ]
                │
   next() ──▶ Some("apel")
   next() ──▶ Some("jeruk")
   next() ──▶ Some("mangga")
   next() ──▶ None            ← sudah habis
```
Sebenarnya kamu sudah memakai iterator sejak Day 5. Setiap `for x in ...` di Rust berjalan di atas iterator.

Kenapa perlu dipelajari khusus? Karena iterator punya banyak "alat" bawaan (`map`, `filter`, `sum`, `collect`, dan puluhan lainnya) yang bisa **dirangkai** untuk mengolah data dengan singkat dan jelas. Di bagian 2 sampai 4 kamu sudah melihat sekilas `.iter().copied().collect()`. Sekarang kita bongkar semuanya.

### 5.1 Trait Iterator dan next
Di Day 9 kamu belajar **trait**: kumpulan kemampuan yang bisa dimiliki sebuah tipe. Iterator adalah tipe apa pun yang mengimplementasikan trait `Iterator`. Versi sederhananya kira-kira begini:
```rust
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```
| Bagian | Arti |
|---|---|
| `type Item;` | **Associated type** (tipe yang "menempel" pada trait): tipe elemen yang dihasilkan iterator ini. Untuk iterator angka, `Item` = `i32`, misalnya |
| `fn next(&mut self)` | Minta elemen berikutnya. Butuh `&mut self` karena iterator harus **mencatat posisinya** (sudah sampai mana) |
| `Option<Self::Item>` | `Some(elemen)` kalau masih ada, `None` kalau sudah habis |

Hanya **satu** method yang wajib: `next`. Semua method lain (`map`, `filter`, `sum`, ...) sudah disediakan otomatis oleh trait, dan semuanya dibangun di atas `next`.

Memanggil `next` secara manual:
```rust
fn main() {
    let buah = vec!["apel", "jeruk", "mangga"];
    let mut it = buah.iter(); // harus mut, karena next mengubah posisi

    println!("{:?}", it.next());
    println!("{:?}", it.next());
    println!("{:?}", it.next());
    println!("{:?}", it.next());
}
```
Output:
```
Some("apel")
Some("jeruk")
Some("mangga")
None
```

`for` loop sebenarnya hanyalah cara singkat untuk memanggil `next` berulang-ulang. Kode `for b in buah.iter() { println!("{b}"); }` kira-kira sama dengan:
```rust
let mut it = buah.iter();
loop {
    match it.next() {
        Some(b) => println!("{b}"),
        None => break,
    }
}
```
Kamu tidak perlu menulis versi panjang ini. Cukup tahu bahwa di balik layar, `for` memanggil `next` sampai mendapat `None`.

### 5.2 Iterator itu malas (lazy)
Iterator di Rust itu **lazy** (malas): ia **tidak mengerjakan apa pun** sampai ada yang benar-benar meminta hasilnya.
```rust
fn main() {
    let angka = vec![1, 2, 3];
    angka.iter().map(|x| {
        println!("memproses {x}");
        x * 2
    });
    println!("selesai");
}
```
Output:
```
selesai
```
Tidak ada satu pun `memproses` yang tercetak! Dan Rust memberi warning:
```
warning: unused `Map` that must be used
 --> src/main.rs:3:5
  |
3 | /     angka.iter().map(|x| {
4 | |         println!("memproses {x}");
5 | |         x * 2
6 | |     });
  | |______^
  |
  = note: iterators are lazy and do nothing unless consumed
  = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
  |
3 |     let _ = angka.iter().map(|x| {
  |     +++++++
```
Kalimat kuncinya: **iterators are lazy and do nothing unless consumed** ("iterator itu malas dan tidak melakukan apa-apa sampai dihabiskan").

`map` hanya **menyusun rencana**: "nanti, setiap elemen dikali 2". Rencana itu baru dijalankan saat ada **consumer** (pemakai hasil) seperti `collect`, `sum`, atau `for`:
```rust
fn main() {
    let angka = vec![1, 2, 3];
    let hasil: Vec<i32> = angka
        .iter()
        .map(|x| {
            println!("memproses {x}");
            x * 2
        })
        .collect();
    println!("hasil: {hasil:?}");
}
```
Output:
```
memproses 1
memproses 2
memproses 3
hasil: [2, 4, 6]
```

Ada dua jenis method iterator:
| Jenis | Fungsi | Hasilnya | Contoh |
|---|---|---|---|
| **Adaptor** | Mengubah aliran data | Iterator baru (masih malas) | `map`, `filter`, `enumerate`, `zip`, `take`, `rev` |
| **Consumer** | Menghabiskan iterator dan menghasilkan nilai akhir | Nilai biasa (`Vec`, angka, `bool`, `Option`) | `collect`, `sum`, `count`, `max`, `fold`, `any`, `find` |

Analogi: **ban berjalan di pabrik**. Adaptor adalah mesin-mesin di sepanjang ban (pencuci, pemotong, pembungkus). Consumer adalah tombol **START**. Tanpa tombol START, mesin-mesin diam saja.

Setiap elemen melewati **seluruh** rangkaian mesin dulu, baru elemen berikutnya masuk:
```rust
fn main() {
    let hasil: Vec<i32> = (1..=4)
        .map(|x| {
            println!("map    {x}");
            x * 10
        })
        .filter(|x| {
            println!("filter {x}");
            *x > 15
        })
        .collect();
    println!("hasil: {hasil:?}");
}
```
Output:
```
map    1
filter 10
map    2
filter 20
map    3
filter 30
map    4
filter 40
hasil: [20, 30, 40]
```
Bukan "map semuanya dulu, baru filter semuanya". Satu elemen jalan dari awal sampai akhir, baru elemen berikutnya.

Karena malas, iterator bahkan bisa **tidak terbatas**. `1..` artinya "1, 2, 3, ... selamanya". Aman, asalkan kamu membatasinya sebelum dihabiskan:
```rust
fn main() {
    let kuadrat: Vec<u32> = (1..).map(|x| x * x).take(5).collect();
    println!("{kuadrat:?}");
}
```
Output:
```
[1, 4, 9, 16, 25]
```
`take(5)` artinya "ambil 5 saja". Tanpa `take`, program akan berjalan terus sampai angkanya meluap (*overflow*, Day 2) dan panic.

### 5.3 Sumber iterator
Dari mana iterator berasal? Banyak tipe bisa menghasilkan iterator:

| Kode | Menghasilkan | Tipe setiap elemen |
|---|---|---|
| `v.iter()` | Elemen Vec/array/slice, dipinjam | `&T` |
| `v.iter_mut()` | Elemen yang boleh diubah | `&mut T` |
| `v.into_iter()` | Elemen yang diambil (Vec di-move) | `T` |
| `1..5`, `1..=5` | Angka 1 sampai 4, atau 1 sampai 5 | Angka |
| `teks.chars()` | Setiap karakter (Day 11) | `char` |
| `teks.split_whitespace()` | Setiap kata | `&str` |
| `teks.lines()` | Setiap baris | `&str` |
| `map.iter()` | Pasangan di HashMap/BTreeMap | `(&K, &V)` |
| `map.keys()`, `map.values()` | Kunci saja, nilai saja | `&K`, `&V` |
| `set.iter()` | Isi HashSet/BTreeSet | `&T` |

Yang paling sering bikin bingung: **`iter()` menghasilkan referensi**. Kalau `v` adalah `Vec<i32>`, maka `v.iter()` menghasilkan `&i32`, bukan `i32`. Ini penting saat memakai `filter` dan `collect` (lihat di bawah).

> 💡 Untuk angka dan tipe `Copy` lainnya, kamu bisa menambahkan `.copied()` setelah `iter()` supaya elemennya berubah dari `&i32` menjadi `i32` biasa. Untuk tipe non-`Copy` seperti `String`, ada `.cloned()` yang memanggil `clone()` pada setiap elemen.

### 5.4 Adaptor: mengubah aliran data

#### map dan filter
- **`map(closure)`**: ubah setiap elemen menjadi sesuatu yang lain
- **`filter(closure)`**: simpan elemen yang closure-nya `true`, buang sisanya
```rust
fn main() {
    let angka = vec![1, 2, 3, 4, 5, 6];

    let kuadrat: Vec<i32> = angka.iter().map(|x| x * x).collect();
    println!("kuadrat: {kuadrat:?}");

    let genap: Vec<i32> = angka.iter().copied().filter(|x| x % 2 == 0).collect();
    println!("genap  : {genap:?}");

    let label: Vec<String> = angka.iter().map(|x| format!("No.{x}")).collect();
    println!("label  : {label:?}");
}
```
Output:
```
kuadrat: [1, 4, 9, 16, 25, 36]
genap  : [2, 4, 6]
label  : ["No.1", "No.2", "No.3", "No.4", "No.5", "No.6"]
```

> 💡 **Soal referensi di `filter`.** `filter` hanya ingin **melihat** elemen, jadi closure-nya menerima **referensi ke elemen**. Kalau elemennya sudah `&i32` (dari `iter()`), closure menerima `&&i32` (referensi ke referensi). Ada beberapa cara menanganinya:
>
> ```rust
> angka.iter().copied().filter(|x| *x > 3) // 1. copied() dulu, elemennya jadi i32
> angka.iter().filter(|x| **x > 3)         // 2. dereference dua kali
> angka.iter().filter(|&&x| x > 3)         // 3. bongkar referensinya di pola parameter
> ```
>
> Untuk pemula, cara pertama (`copied()`) paling mudah dibaca.

Kalau lupa soal referensi:
```rust
fn main() {
    let angka = vec![1, 2, 3, 4, 5];
    let besar: Vec<&i32> = angka.iter().filter(|x| x > 3).collect();
    println!("{besar:?}");
}
```
```
error[E0308]: mismatched types
 --> src/main.rs:3:56
  |
3 |     let besar: Vec<&i32> = angka.iter().filter(|x| x > 3).collect();
  |                                                        ^ expected `&&_`, found integer
  |
  = note: expected reference `&&_`
                  found type `{integer}`
```
"Diharapkan `&&_` (referensi ke referensi), tapi yang ada angka biasa." Perbaikan: `**x > 3`.

#### enumerate dan zip
- **`enumerate()`**: pasangkan setiap elemen dengan **nomor urutnya** (mulai 0), hasilnya tuple `(index, elemen)`
- **`zip(lain)`**: pasangkan elemen dari dua iterator, seperti **resleting** yang mengaitkan gigi kiri dan kanan
```rust
fn main() {
    let nama = ["Komang", "Budi", "Citra"];
    let nilai = [88, 75, 92, 100];

    for (i, n) in nama.iter().enumerate() {
        println!("{}. {n}", i + 1);
    }

    for (n, v) in nama.iter().zip(nilai.iter()) {
        println!("{n:<6} -> {v}");
    }
}
```
Output:
```
1. Komang
2. Budi
3. Citra
Komang -> 88
Budi   -> 75
Citra  -> 92
```
`nilai` punya 4 elemen, `nama` hanya 3. `zip` **berhenti di yang lebih pendek**, jadi `100` tidak ikut.

> 💡 `enumerate` adalah cara Rust untuk "loop sambil tahu index-nya", tanpa menulis `for i in 0..v.len()`.

#### skip, take, rev, step_by, chain
```rust
fn main() {
    let v: Vec<i32> = (1..=10).collect();

    let a: Vec<i32> = v.iter().copied().skip(7).collect();
    let b: Vec<i32> = v.iter().copied().take(3).collect();
    let c: Vec<i32> = v.iter().copied().rev().take(3).collect();
    let d: Vec<i32> = v.iter().copied().step_by(3).collect();
    let e: Vec<i32> = (1..=3).chain(8..=9).collect();
    let f: Vec<i32> = v.iter().copied().take_while(|x| *x < 4).collect();
    let g: Vec<i32> = v.iter().copied().skip_while(|x| *x < 8).collect();

    println!("skip(7)      : {a:?}");
    println!("take(3)      : {b:?}");
    println!("rev().take(3): {c:?}");
    println!("step_by(3)   : {d:?}");
    println!("chain        : {e:?}");
    println!("take_while   : {f:?}");
    println!("skip_while   : {g:?}");
}
```
Output:
```
skip(7)      : [8, 9, 10]
take(3)      : [1, 2, 3]
rev().take(3): [10, 9, 8]
step_by(3)   : [1, 4, 7, 10]
chain        : [1, 2, 3, 8, 9]
take_while   : [1, 2, 3]
skip_while   : [8, 9, 10]
```

| Adaptor | Fungsi |
|---|---|
| `skip(n)` | Lewati `n` elemen pertama |
| `take(n)` | Ambil `n` elemen pertama saja |
| `rev()` | Balik arah (dari belakang ke depan) |
| `step_by(n)` | Ambil setiap elemen ke-`n` (lompat-lompat) |
| `chain(lain)` | Sambung iterator lain di belakangnya |
| `take_while(closure)` | Ambil selama kondisi `true`, berhenti di `false` pertama |
| `skip_while(closure)` | Lewati selama kondisi `true`, lalu ambil sisanya |

#### filter_map dan flat_map
- **`filter_map(closure)`**: gabungan `filter` dan `map`. Closure mengembalikan `Option`: `Some(x)` disimpan (isinya saja), `None` dibuang
- **`flat_map(closure)`**: setiap elemen menghasilkan **banyak** elemen, lalu semuanya "diratakan" jadi satu aliran
```rust
fn main() {
    let input = ["10", "abc", "25", "", "7"];
    let angka: Vec<i32> = input.iter().filter_map(|s| s.parse().ok()).collect();
    println!("angka valid: {angka:?}");

    let kalimat = ["saya suka rust", "rust itu cepat"];
    let kata: Vec<&str> = kalimat.iter().flat_map(|k| k.split_whitespace()).collect();
    println!("semua kata : {kata:?}");

    let rak = vec![vec![1, 2], vec![3], vec![4, 5, 6]];
    let rata: Vec<i32> = rak.into_iter().flatten().collect();
    println!("flatten    : {rata:?}");
}
```
Output:
```
angka valid: [10, 25, 7]
semua kata : ["saya", "suka", "rust", "rust", "itu", "cepat"]
flatten    : [1, 2, 3, 4, 5, 6]
```
- `s.parse()` mencoba mengubah teks jadi angka (Day 5). Hasilnya bukan `Option`, tapi `Result` (dibahas lengkap di Day 13). `.ok()` mengubah `Result` menjadi `Option`: berhasil jadi `Some(angka)`, gagal jadi `None`. Jadi `"abc"` dan `""` otomatis terbuang
- `flatten()` adalah `flat_map` tanpa closure: meratakan "Vec di dalam Vec" menjadi satu

```
flat_map:  "saya suka rust"  ──▶  saya, suka, rust ─┐
           "rust itu cepat"  ──▶  rust, itu, cepat ─┴──▶ saya, suka, rust, rust, itu, cepat
```

#### peekable: mengintip tanpa mengambil
`peekable()` membuat iterator yang bisa **mengintip** elemen berikutnya dengan `peek()` tanpa mengeluarkannya. Berguna kalau keputusanmu bergantung pada "apa yang datang berikutnya":
```rust
fn main() {
    let lemparan = [6, 6, 2, 3, 3, 3, 6];
    let mut it = lemparan.iter().peekable();

    while let Some(x) = it.next() {
        let mut beruntun = 1;
        while it.peek() == Some(&x) {
            it.next();
            beruntun += 1;
        }
        println!("{x} keluar {beruntun}x berturut-turut");
    }
}
```
Output:
```
6 keluar 2x berturut-turut
2 keluar 1x berturut-turut
3 keluar 3x berturut-turut
6 keluar 1x berturut-turut
```

### 5.5 Consumer: menghabiskan iterator

#### collect
**`collect()`** mengumpulkan semua elemen ke dalam sebuah collection. Collection-nya bisa apa saja: `Vec`, `String`, `HashMap`, `HashSet`, `BTreeMap`, `BTreeSet`, dan lain-lain. Karena bisa macam-macam, kamu **harus memberi tahu** tipe tujuannya, dengan salah satu dari dua cara:
```rust
use std::collections::{HashMap, HashSet};

fn main() {
    // Cara 1: tulis tipe di variabel
    let a: Vec<i32> = (1..=5).collect();

    // Cara 2: turbofish ::<>
    let b = (1..=5).collect::<Vec<i32>>();

    // Isi Vec<_> biar Rust yang menebak tipe elemennya
    let c: Vec<_> = (1..=5).map(|x| x * 10).collect();

    // Kumpulkan karakter menjadi String
    let terbalik: String = "kasur rusak".chars().rev().collect();

    // Kumpulkan ke HashSet: duplikat otomatis hilang
    let huruf: HashSet<char> = "banana".chars().collect();

    // Kumpulkan tuple (kunci, nilai) ke HashMap
    let panjang: HashMap<&str, usize> = ["Komang", "Budi"].iter().map(|n| (*n, n.len())).collect();

    println!("{a:?}");
    println!("{b:?}");
    println!("{c:?}");
    println!("{terbalik}");
    println!("huruf unik di banana: {}", huruf.len());
    println!("panjang Komang: {:?}", panjang.get("Komang"));
}
```
Output:
```
[1, 2, 3, 4, 5]
[1, 2, 3, 4, 5]
[10, 20, 30, 40, 50]
kasur rusak
huruf unik di banana: 3
panjang Komang: Some(6)
```
(`"kasur rusak"` dibalik tetap `"kasur rusak"`, karena kalimat ini palindrom.)

**Turbofish** adalah nama julukan untuk sintaks `::<Tipe>` yang ditulis setelah nama method. Bentuknya mirip ikan 🐟 `::<>`. Kamu sudah pernah melihatnya di Day 5: `parse::<i32>()`.

Kalau tipe tujuan tidak ditulis:
```rust
fn main() {
    let angka = vec![1, 2, 3];
    let hasil = angka.iter().map(|x| x * 2).collect();
    println!("{hasil:?}");
}
```
```
error[E0283]: type annotations needed
    --> src/main.rs:3:9
     |
   3 |     let hasil = angka.iter().map(|x| x * 2).collect();
     |         ^^^^^                               ------- type must be known at this point
     |
     = note: the type must implement `FromIterator<i32>`
```
(Error aslinya sedikit lebih panjang, ditutup dengan saran `help: consider giving hasil an explicit type`.) Perbaikan: `let hasil: Vec<i32> = ...`.

Kesalahan lain yang sering terjadi: mengumpulkan **referensi** ke `Vec` berisi nilai biasa.
```rust
fn main() {
    let angka = vec![1, 2, 3];
    let salinan: Vec<i32> = angka.iter().collect();
    println!("{salinan:?}");
}
```
```
error[E0277]: a value of type `Vec<i32>` cannot be built from an iterator over elements of type `&{integer}`
    --> src/main.rs:3:42
     |
   3 |     let salinan: Vec<i32> = angka.iter().collect();
     |                                          ^^^^^^^ value of type `Vec<i32>` cannot be built from `std::iter::Iterator<Item=&{integer}>`
```
"`Vec<i32>` tidak bisa dibuat dari aliran `&i32`." Perbaikan: `angka.iter().copied().collect()`, atau kumpulkan ke `Vec<&i32>`.

#### sum, product, count
```rust
fn main() {
    let nilai = vec![88, 75, 92, 64, 80];

    let total: i32 = nilai.iter().sum();
    let faktorial_5: u64 = (1..=5).product();
    let lulus = nilai.iter().filter(|n| **n >= 75).count();

    println!("total       : {total}");
    println!("rata-rata   : {:.1}", total as f64 / nilai.len() as f64);
    println!("5!          : {faktorial_5}");
    println!("jumlah lulus: {lulus}");
}
```
Output:
```
total       : 399
rata-rata   : 79.8
5!          : 120
jumlah lulus: 4
```
Seperti `collect`, `sum` dan `product` juga **butuh tipe hasil** (`let total: i32`). Tanpa itu, Rust menampilkan error `E0283 type annotations needed` yang mirip. `count()` selalu menghasilkan `usize`, jadi tidak perlu.

> 💡 Untuk rata-rata, ubah dulu ke `f64` dengan `as f64` (Day 2) sebelum membagi. Kalau tidak, `399 / 5` di `i32` hasilnya `79`, bukan `79.8`.

#### min, max, max_by_key, min_by_key
```rust
struct Siswa {
    nama: String,
    nilai: u32,
}

fn main() {
    let nilai = vec![88, 75, 92, 64, 80];
    println!("max: {:?}", nilai.iter().max());
    println!("min: {:?}", nilai.iter().min());

    let kosong: Vec<i32> = Vec::new();
    println!("max dari Vec kosong: {:?}", kosong.iter().max());

    let kelas = vec![
        Siswa { nama: String::from("Komang"), nilai: 88 },
        Siswa { nama: String::from("Budi"), nilai: 75 },
        Siswa { nama: String::from("Citra"), nilai: 92 },
    ];

    if let Some(s) = kelas.iter().max_by_key(|s| s.nilai) {
        println!("terbaik: {} ({})", s.nama, s.nilai);
    }
    if let Some(s) = kelas.iter().min_by_key(|s| s.nilai) {
        println!("perlu bimbingan: {} ({})", s.nama, s.nilai);
    }
    if let Some(s) = kelas.iter().max_by_key(|s| s.nama.len()) {
        println!("nama terpanjang: {}", s.nama);
    }
}
```
Output:
```
max: Some(92)
min: Some(64)
max dari Vec kosong: None
terbaik: Citra (92)
perlu bimbingan: Budi (75)
nama terpanjang: Komang
```
- `max()` dan `min()` mengembalikan `Option`, karena iterator bisa saja kosong
- `max_by_key(closure)` mencari elemen dengan "kunci" terbesar. Hasilnya **elemen utuh** (di sini `&Siswa`), bukan kuncinya. Sangat berguna untuk struct
- Kalau ada beberapa elemen dengan kunci yang sama besar, `max_by_key` mengembalikan yang **terakhir**, sedangkan `min_by_key` mengembalikan yang **pertama**

`max()` tidak bisa dipakai untuk `f64`, karena `f64` punya nilai aneh `NaN` (*Not a Number*) yang tidak bisa dibandingkan dengan pasti (Day 10):
```rust
fn main() {
    let suhu = vec![30.5, 28.0, 31.2];
    let panas = suhu.iter().max();
    println!("{panas:?}");
}
```
```
error[E0277]: the trait bound `{float}: Ord` is not satisfied
    --> src/main.rs:3:29
     |
   3 |     let panas = suhu.iter().max();
     |                             ^^^ the trait `Ord` is not implemented for `{float}`
```
Untuk `f64`, pakai `max_by` dengan `total_cmp`, atau `fold` (dijelaskan berikutnya):
```rust
fn main() {
    let suhu = vec![30.5, 28.0, 31.2];
    let panas = suhu.iter().copied().max_by(|a: &f64, b: &f64| a.total_cmp(b));
    let dingin = suhu.iter().copied().fold(f64::INFINITY, f64::min);
    println!("terpanas: {panas:?}, terdingin: {dingin}");
}
```
Output:
```
terpanas: Some(31.2), terdingin: 28
```

#### fold: menggabungkan semuanya jadi satu nilai
**`fold(awal, closure)`** adalah consumer paling umum. Ia membawa sebuah **akumulator** (nilai penampung, seperti **celengan**) dari elemen ke elemen. Closure menerima `(akumulator, elemen)` dan mengembalikan akumulator yang baru.
```rust
fn main() {
    let belanja = [12000, 5000, 8000];
    let total = belanja.iter().fold(0, |celengan, harga| celengan + harga);
    println!("total belanja: {total}");

    let kata = ["Rust", "itu", "seru"];
    let kalimat = kata.iter().fold(String::new(), |mut acc, k| {
        if !acc.is_empty() {
            acc.push(' ');
        }
        acc.push_str(k);
        acc
    });
    println!("kalimat: {kalimat}");
}
```
Output:
```
total belanja: 25000
kalimat: Rust itu seru
```
Jalannya `fold` untuk total belanja:
| Langkah | celengan (sebelum) | harga | celengan (sesudah) |
|---|---|---|---|
| awal | | | 0 |
| 1 | 0 | 12000 | 12000 |
| 2 | 12000 | 5000 | 17000 |
| 3 | 17000 | 8000 | 25000 |

> 💡 Banyak consumer sebenarnya adalah `fold` yang sudah diberi nama: `sum` adalah fold dengan `+`, `count` adalah fold yang menambah 1. Kalau ada yang sudah punya nama, pakai yang bernama, karena lebih mudah dibaca. Clippy pun akan mengingatkanmu: fold untuk menjumlah di atas memunculkan warning "this .fold can be written more succinctly using another method" dengan saran memakai `sum`. Untuk menggabung teks, ada juga `kata.join(" ")` yang lebih singkat.

#### any, all, find, position
```rust
fn main() {
    let nilai = [88, 75, 92, 64, 80];

    println!("ada yang di bawah 65?   {}", nilai.iter().any(|n| *n < 65));
    println!("semua minimal 60?       {}", nilai.iter().all(|n| *n >= 60));
    println!("nilai pertama di atas 90: {:?}", nilai.iter().find(|n| **n > 90));
    println!("posisi nilai 64          : {:?}", nilai.iter().position(|n| *n == 64));
    println!("posisi nilai 100         : {:?}", nilai.iter().position(|n| *n == 100));
}
```
Output:
```
ada yang di bawah 65?   true
semua minimal 60?       true
nilai pertama di atas 90: Some(92)
posisi nilai 64          : Some(3)
posisi nilai 100         : None
```
| Consumer | Pertanyaan | Hasil |
|---|---|---|
| `any(closure)` | Adakah **minimal satu** yang memenuhi? | `bool` |
| `all(closure)` | Apakah **semuanya** memenuhi? | `bool` |
| `find(closure)` | Mana elemen **pertama** yang memenuhi? | `Option<elemen>` |
| `position(closure)` | Di index berapa yang pertama memenuhi? | `Option<usize>` |

Semuanya **berhenti lebih awal** begitu jawabannya sudah pasti. `any` berhenti di elemen pertama yang `true`, tidak memeriksa sisanya.

Perhatikan: `find` (seperti `filter`) menerima **referensi ke elemen**, jadi butuh `**n`. Sedangkan `any`, `all`, dan `position` menerima elemennya langsung, jadi cukup `*n`.

#### Consumer lain yang berguna
| Consumer | Fungsi |
|---|---|
| `last()` | Elemen terakhir, `Option` |
| `nth(n)` | Elemen ke-`n` (mulai 0), `Option` |
| `for_each(closure)` | Jalankan closure untuk setiap elemen (mirip `for`) |
| `partition(closure)` | Pisahkan jadi dua collection: yang `true` dan yang `false` |

#### Iterator hanya bisa dipakai sekali
Consumer **menghabiskan** iterator (mengambil kepemilikannya). Setelah itu iterator tidak bisa dipakai lagi:
```rust
fn main() {
    let angka = vec![1, 2, 3];
    let dobel = angka.iter().map(|x| x * 2);
    let semua: Vec<i32> = dobel.collect();
    let total: i32 = dobel.sum();
    println!("{semua:?} {total}");
}
```
```
error[E0382]: use of moved value: `dobel`
    --> src/main.rs:5:22
     |
   3 |     let dobel = angka.iter().map(|x| x * 2);
     |         ----- move occurs because `dobel` has type `Map<std::slice::Iter<'_, i32>, {closure@src/main.rs:3:34: 3:37}>`, which does not implement the `Copy` trait
   4 |     let semua: Vec<i32> = dobel.collect();
     |                                 --------- `dobel` moved due to this method call
   5 |     let total: i32 = dobel.sum();
     |                      ^^^^^ value used here after move
```
Solusinya mudah: buat iterator baru dari sumbernya. `angka` sendiri masih utuh, jadi tulis `angka.iter().map(|x| x * 2).sum()` lagi. Membuat iterator itu sangat murah.

### 5.6 Merangkai pipeline
Kekuatan sebenarnya iterator muncul saat adaptor dan consumer **dirangkai** menjadi **pipeline** (jalur pengolahan), seperti pipa air yang disambung-sambung.
```rust
use std::collections::BTreeSet;

struct Pesanan {
    menu: String,
    jumlah: u32,
    harga: u32,
}

fn main() {
    let pesanan = vec![
        Pesanan { menu: String::from("kopi"), jumlah: 2, harga: 25000 },
        Pesanan { menu: String::from("teh"), jumlah: 1, harga: 8000 },
        Pesanan { menu: String::from("kopi"), jumlah: 1, harga: 25000 },
        Pesanan { menu: String::from("jus"), jumlah: 3, harga: 15000 },
        Pesanan { menu: String::from("teh"), jumlah: 4, harga: 8000 },
    ];

    let pendapatan: u32 = pesanan.iter().map(|p| p.jumlah * p.harga).sum();

    let kopi_terjual: u32 = pesanan
        .iter()
        .filter(|p| p.menu == "kopi")
        .map(|p| p.jumlah)
        .sum();

    let pesanan_besar: Vec<String> = pesanan
        .iter()
        .filter(|p| p.jumlah >= 2)
        .map(|p| format!("{} x{}", p.menu.to_uppercase(), p.jumlah))
        .collect();

    let menu_unik: BTreeSet<&str> = pesanan.iter().map(|p| p.menu.as_str()).collect();

    let terbesar = pesanan.iter().max_by_key(|p| p.jumlah * p.harga);

    println!("Pendapatan    : Rp{pendapatan}");
    println!("Kopi terjual  : {kopi_terjual} gelas");
    println!("Pesanan besar : {pesanan_besar:?}");
    println!("Menu terjual  : {menu_unik:?}");
    if let Some(p) = terbesar {
        println!("Transaksi terbesar: {} x{} = Rp{}", p.menu, p.jumlah, p.jumlah * p.harga);
    }
}
```
Output:
```
Pendapatan    : Rp160000
Kopi terjual  : 3 gelas
Pesanan besar : ["KOPI x2", "JUS x3", "TEH x4"]
Menu terjual  : {"jus", "kopi", "teh"}
Transaksi terbesar: kopi x2 = Rp50000
```

Cara membaca pipeline `pesanan_besar`, dari atas ke bawah:
```
pesanan
  .iter()                          → ambil setiap pesanan (pinjam)
  .filter(|p| p.jumlah >= 2)       → simpan yang jumlahnya minimal 2
  .map(|p| format!(...))           → ubah jadi teks "KOPI x2"
  .collect()                       → kumpulkan ke Vec<String>
```

> 💡 Tulis **satu langkah per baris**, dimulai dengan titik. `cargo fmt` otomatis merapikan rantai yang panjang menjadi seperti ini. Hasilnya bisa dibaca seperti resep: "ambil, saring, ubah, kumpulkan".

### 5.7 for loop vs iterator
Tugas: jumlahkan kuadrat dari bilangan genap antara 1 sampai 10.
```rust
fn main() {
    // Cara for loop
    let mut total_loop = 0;
    for n in 1..=10 {
        if n % 2 == 0 {
            total_loop += n * n;
        }
    }

    // Cara iterator
    let total_iter: i32 = (1..=10).filter(|n| n % 2 == 0).map(|n| n * n).sum();

    println!("for loop: {total_loop}");
    println!("iterator: {total_iter}");
}
```
Output:
```
for loop: 220
iterator: 220
```

| | for loop | Rantai iterator |
|---|---|---|
| Gaya | "Bagaimana caranya": siapkan variabel, ulangi, cek, tambah | "Apa yang diinginkan": saring, ubah, jumlahkan |
| Variabel `mut` | Biasanya perlu | Biasanya tidak perlu |
| Panjang kode | Lebih panjang | Lebih pendek |
| Kecepatan | Cepat | **Sama cepat**. Compiler Rust mengubah rantai iterator menjadi kode yang setara dengan loop |
| Cocok untuk | Logika rumit dengan banyak cabang, `break` di tengah, efek samping seperti mencetak | Mengolah data: menyaring, mengubah, menghitung, mengumpulkan |

Istilah untuk "sama cepat" ini adalah **zero-cost abstraction**: kamu boleh menulis kode yang lebih enak dibaca **tanpa** membayar harga kecepatan.

Yang **sebaiknya dihindari** adalah loop dengan index manual:
```rust
fn main() {
    let nilai = [80, 75, 90];
    let mut total = 0;
    for i in 0..nilai.len() {
        total += nilai[i];
    }
    println!("{total}");
}
```
Kode ini jalan, tapi `cargo clippy` akan protes:
```
warning: the loop variable `i` is only used to index `nilai`
 --> src/main.rs:4:14
  |
4 |     for i in 0..nilai.len() {
  |              ^^^^^^^^^^^^^^
```
Lebih baik `for n in &nilai`, atau langsung `nilai.iter().sum()`. Kalau butuh index-nya juga, pakai `enumerate()`.

> 💡 Iterator bukan "wajib", dan for loop bukan "salah". Pilih yang paling mudah dibaca untuk kasusmu. Seiring waktu, kamu akan merasa rantai iterator lebih alami untuk mengolah data.

### 5.8 Membuat iterator sendiri
Karena iterator hanyalah trait dengan satu method wajib, kamu bisa membuat iterator untuk struct-mu sendiri. Cukup implementasikan `next`, dan **semua** adaptor dan consumer langsung bisa dipakai, gratis.

Contoh 1: hitung mundur peluncuran roket.
```rust
struct HitungMundur {
    sekarang: u32,
}

impl HitungMundur {
    fn mulai_dari(n: u32) -> HitungMundur {
        HitungMundur { sekarang: n }
    }
}

impl Iterator for HitungMundur {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.sekarang == 0 {
            None
        } else {
            let angka = self.sekarang;
            self.sekarang -= 1;
            Some(angka)
        }
    }
}

fn main() {
    for n in HitungMundur::mulai_dari(3) {
        println!("{n}...");
    }
    println!("Meluncur! 🚀");

    let total: u32 = HitungMundur::mulai_dari(5).sum();
    let genap: Vec<u32> = HitungMundur::mulai_dari(10).filter(|n| n % 2 == 0).collect();
    println!("5+4+3+2+1 = {total}");
    println!("genap dari 10: {genap:?}");
}
```
Output:
```
3...
2...
1...
Meluncur! 🚀
5+4+3+2+1 = 15
genap dari 10: [10, 8, 6, 4, 2]
```
Membedah kodenya:
| Kode | Arti |
|---|---|
| `impl Iterator for HitungMundur` | "HitungMundur sekarang adalah sebuah iterator" (implementasi trait, Day 9) |
| `type Item = u32;` | Setiap elemen yang dihasilkan bertipe `u32` |
| `fn next(&mut self)` | Kembalikan angka saat ini, lalu kurangi. Kalau sudah 0, kembalikan `None` (selesai) |

Kita hanya menulis `next`, tapi `sum`, `filter`, `collect`, dan `for` langsung bisa dipakai.

Contoh 2: deret **Fibonacci** (setiap angka adalah jumlah dua angka sebelumnya: 0, 1, 1, 2, 3, 5, 8, ...). Iterator ini **tidak pernah berhenti** (tidak pernah mengembalikan `None`), jadi kita membatasinya dengan `take` atau `take_while`.
```rust
struct Fibonacci {
    a: u64,
    b: u64,
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let hasil = self.a;
        self.a = self.b;
        self.b += hasil;
        Some(hasil)
    }
}

fn main() {
    let sepuluh: Vec<u64> = Fibonacci { a: 0, b: 1 }.take(10).collect();
    println!("10 pertama: {sepuluh:?}");

    let total_genap: u64 = Fibonacci { a: 0, b: 1 }
        .take_while(|x| *x < 100)
        .filter(|x| x % 2 == 0)
        .sum();
    println!("jumlah Fibonacci genap di bawah 100: {total_genap}");
}
```
Output:
```
10 pertama: [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]
jumlah Fibonacci genap di bawah 100: 44
```
Fibonacci genap di bawah 100 adalah 0, 2, 8, dan 34. Jumlahnya 44.

> ⚠️ Jangan memanggil `collect()` atau `sum()` pada iterator tak terbatas tanpa `take`/`take_while`. Programmu akan berjalan terus sampai angkanya meluap dan panic (`attempt to add with overflow`).

### 5.9 Iterator pada HashMap
Semua yang sudah kamu pelajari juga berlaku untuk HashMap. Elemennya adalah tuple `(&K, &V)`. Ingat: urutannya acak, jadi **urutkan dulu** sebelum dicetak.
```rust
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap};

fn main() {
    let mut nilai: HashMap<&str, u32> = HashMap::new();
    nilai.insert("Komang", 88);
    nilai.insert("Budi", 72);
    nilai.insert("Citra", 95);
    nilai.insert("Dewi", 64);

    // Siapa saja yang lulus (>= 75)? Urutkan abjad.
    let mut lulus: Vec<&str> = nilai
        .iter()
        .filter(|(_, n)| **n >= 75)
        .map(|(nama, _)| *nama)
        .collect();
    lulus.sort();
    println!("lulus: {lulus:?}");

    // Total dan rata-rata dari values()
    let total: u32 = nilai.values().sum();
    println!("rata-rata: {:.2}", total as f64 / nilai.len() as f64);

    // Nilai tertinggi
    if let Some((nama, n)) = nilai.iter().max_by_key(|(_, n)| **n) {
        println!("tertinggi: {nama} ({n})");
    }

    // Peringkat: dari nilai terbesar
    let mut peringkat: Vec<(&str, u32)> = nilai.iter().map(|(k, v)| (*k, *v)).collect();
    peringkat.sort_by_key(|(_, n)| Reverse(*n));
    for (i, (nama, n)) in peringkat.iter().enumerate() {
        println!("{}. {nama:<6} {n}", i + 1);
    }

    // Pindahkan ke BTreeMap supaya urut abjad
    let urut: BTreeMap<&str, u32> = nilai.into_iter().collect();
    println!("{urut:?}");
}
```
Output:
```
lulus: ["Citra", "Komang"]
rata-rata: 79.75
tertinggi: Citra (95)
1. Citra  95
2. Komang 88
3. Budi   72
4. Dewi   64
{"Budi": 72, "Citra": 95, "Dewi": 64, "Komang": 88}
```
Output ini **selalu sama** walaupun HashMap-nya acak, karena setiap hasil yang dicetak sudah diurutkan (atau, seperti nilai tertinggi, hanya ada satu jawaban).

- `|(_, n)|` membongkar tuple di parameter closure. `_` artinya "bagian ini tidak dipakai"
- Di `filter`, `n` bertipe `&&u32` (referensi dari tuple, lalu referensi lagi dari `filter`), jadi perlu `**n`
- `sort_by_key(|(_, n)| Reverse(*n))` mengurutkan berdasarkan elemen kedua tuple (nilai) secara terbalik (bagian 2.6), jadi yang terbesar di depan
- `into_iter()` pada HashMap menghasilkan `(K, V)` milik sendiri, lalu `collect` menyusunnya ke `BTreeMap`

> ⚠️ Hati-hati memakai `max_by_key` pada HashMap kalau ada nilai yang **sama besar**. Misalnya Komang dan Citra sama-sama 95: yang terpilih bisa berbeda setiap kali program jalan, karena urutan HashMap acak. Kalau hasilnya harus pasti, urutkan dulu ke Vec atau pakai `BTreeMap`.

### ⚠️ Kesalahan umum
| Kode salah | Pesan | Perbaikan |
|---|---|---|
| `v.iter().map(...);` tanpa consumer | Warning `unused Map that must be used` (`iterators are lazy and do nothing unless consumed`) | Tambahkan consumer (`collect`, `sum`, ...), atau pakai `for` kalau hanya ingin efek samping |
| `let hasil = ....collect();` | `E0283 type annotations needed` | `let hasil: Vec<i32> = ...` atau `collect::<Vec<i32>>()` |
| `let total = v.iter().sum();` | `E0283 type annotations needed` | `let total: i32 = ...` |
| `x > 3` di dalam `filter` pada `v.iter()` | `E0308 mismatched types`, `expected &&_, found integer` | `**x > 3`, atau `v.iter().copied().filter(...)` |
| `let w: Vec<i32> = v.iter().collect();` | `E0277 a value of type Vec<i32> cannot be built from an iterator over elements of type &...` | `v.iter().copied().collect()` |
| Memakai iterator lagi setelah `collect`/`sum` | `E0382 use of moved value` | Buat iterator baru: `v.iter()...` lagi |
| `.max()` pada `f64` | `E0277 the trait bound ...: Ord is not satisfied` | `max_by` dengan `total_cmp`, atau `fold` (lihat contoh di atas) |
| `for i in 0..v.len() { v[i] ... }` | Clippy: "the loop variable i is only used to index" | `for x in &v`, atau `enumerate()` kalau butuh index |
| `collect()` pada iterator tak terbatas | Program tidak berhenti, lalu panic overflow | Batasi dengan `take` atau `take_while` |
| Mengandalkan urutan iterasi HashMap | Hasil berubah-ubah | Urutkan dulu, atau pakai `BTreeMap` |

### ✍️ Latihan mini
1. Panggil `next()` secara manual pada `"Rust".chars()` sampai mendapat `None`. Berapa kali kamu memanggilnya?
2. Tulis `angka.iter().map(|x| x + 1);` tanpa consumer. Baca warning-nya, lalu perbaiki dengan `collect`.
3. Dari `vec![3, 8, 12, 5, 20, 7]`, buat satu rantai iterator yang mengambil angka lebih dari 6, mengalikannya dengan 10, lalu mengumpulkannya ke Vec. Hasilnya harus `[80, 120, 200, 70]`.
4. Dari `["Komang", "Budi", "Citra"]`, cetak `1. Komang`, `2. Budi`, `3. Citra` memakai `enumerate`.
5. Hitung jumlah huruf vokal di `"belajar rust itu menyenangkan"` dengan `chars()`, `filter`, dan `count`.
6. Dari `["5", "x", "12", "-3", "abc"]`, jumlahkan semua teks yang merupakan angka valid memakai `filter_map` dan `sum`. Hasilnya `14`.
7. Pakai `fold` untuk mencari angka terbesar di `[4, 17, 9, 23, 11]` tanpa memakai `max`.
8. Buat iterator sendiri `Genap` yang menghasilkan 0, 2, 4, 6, ... tanpa henti. Ambil 5 yang pertama dengan `take`.

---

## 6. Rangkuman

| Topik | Inti |
|---|---|
| Collection | Wadah banyak nilai yang ukurannya bisa berubah. Isinya di heap. Ada di `std::collections` (kecuali `Vec` dan `String` yang otomatis tersedia) |
| Memilih collection | Default `Vec`. Cari berdasarkan kunci: `HashMap`/`BTreeMap`. Unik: `HashSet`/`BTreeSet`. Antrean: `VecDeque`. Terbesar dulu: `BinaryHeap` |
| `Vec<T>` | `vec![]`, `push`, `pop` (`Option`), `insert`, `remove`, `swap_remove`, `len`, `is_empty`, `contains(&x)` |
| Index vs `get` | `v[i]` panic kalau di luar batas. `v.get(i)` mengembalikan `Option` |
| Urut dan saring | `sort`, `sort_by_key`, `sort_by`, `Reverse`, `dedup` (setelah `sort`), `retain`, `extend`, `truncate`, `clear` |
| Slice | `&v[1..3]`. Parameter yang hanya membaca pakai `&[T]`, bukan `&Vec<T>` |
| Loop | `&v` (pinjam, `&T`), `&mut v` (ubah, `&mut T`), `v` (ambil, Vec di-move) |
| Ownership di Vec | Tidak bisa `let s = v[0];` untuk `String` (E0507). Pinjam, clone, atau `remove` |
| Pinjam sambil ubah | Referensi ke isi Vec + `push` = E0502, karena `push` bisa memindahkan isi Vec |
| `VecDeque` | Antrean dua arah: `push_back`, `push_front`, `pop_front`, `pop_back` |
| `HashMap<K, V>` | Kunci → nilai. `insert` (menimpa), `get` (`Option<&V>`), `contains_key`, `remove`. Urutan **acak** |
| Pola entry | `*map.entry(k).or_insert(0) += 1` untuk menghitung. `or_insert_with` (malas), `or_default` |
| `BTreeMap` | Seperti `HashMap`, tapi selalu urut berdasarkan kunci |
| `HashSet<T>` | Nilai unik. `insert` mengembalikan `bool`. `union`, `intersection`, `difference`, `symmetric_difference` |
| `BTreeSet` | Set yang selalu urut, punya `first` dan `last` |
| Iterator | Trait dengan satu method wajib: `next() -> Option<Item>`. `for` memakai `next` di balik layar |
| Lazy | Adaptor tidak melakukan apa-apa sampai ada consumer |
| Adaptor | `map`, `filter`, `enumerate`, `zip`, `skip`, `take`, `rev`, `step_by`, `chain`, `filter_map`, `flat_map`, `flatten`, `peekable`, `copied` |
| Consumer | `collect` (butuh tipe), `sum`, `product`, `count`, `min`, `max`, `max_by_key`, `fold`, `any`, `all`, `find`, `position` |
| Pipeline | Rangkai adaptor dan consumer, satu langkah per baris. Sama cepat dengan for loop (zero-cost abstraction) |
| Iterator sendiri | `impl Iterator for Tipe { type Item = ...; fn next(&mut self) -> Option<...> }`, lalu semua adaptor ikut tersedia |

### Cek pemahaman
Coba jawab tanpa melihat ke atas:
1. Apa beda array dan `Vec`? Kenapa isi `Vec` disimpan di heap?
2. Apa yang terjadi kalau kamu menulis `v[10]` pada Vec berisi 3 elemen? Bagaimana cara yang lebih aman?
3. Kenapa `let pertama = nama[0];` error kalau `nama` bertipe `Vec<String>`, tapi tidak error kalau `Vec<i32>`?
4. Kenapa Rust melarang `push` saat masih ada referensi ke salah satu elemen Vec?
5. Apa beda `for x in &v`, `for x in &mut v`, dan `for x in v`?
6. Apa yang dikembalikan `map.insert(k, v)` kalau kunci `k` sudah ada?
7. Jelaskan apa yang dilakukan `*hitung.entry(kata).or_insert(0) += 1;`, termasuk kenapa ada `*`.
8. Kenapa kamu tidak boleh membuat test yang bergantung pada urutan `for` di HashMap? Apa dua solusinya?
9. Apa yang dikembalikan `HashSet::insert` dan bagaimana itu bisa dipakai untuk mendeteksi duplikat?
10. Apa artinya iterator itu **lazy**? Apa yang terjadi kalau kamu menulis `v.iter().map(|x| x * 2);` tanpa apa-apa lagi?
11. Apa beda **adaptor** dan **consumer**? Sebutkan masing-masing tiga contoh.
12. Kenapa `v.iter().filter(|x| x > 3)` error, padahal `v` berisi angka?
13. Method apa saja yang wajib ditulis untuk membuat iterator sendiri?

<details>
<summary>Lihat jawaban</summary>

1. Array ukurannya tetap (ditentukan saat menulis kode) dan disimpan di stack. `Vec` bisa bertambah dan berkurang saat program jalan. Karena ukurannya bisa berubah, isinya disimpan di heap, sedangkan di stack hanya ada ptr, len, dan capacity.
2. Program **panic** dengan pesan `index out of bounds: the len is 3 but the index is 10`. Cara yang lebih aman adalah `v.get(10)`, yang mengembalikan `None` tanpa menghentikan program.
3. `String` bukan tipe `Copy`, jadi `nama[0]` akan **memindahkan** String keluar dari Vec dan meninggalkan "lubang". Rust tidak mengizinkannya (E0507). `i32` adalah `Copy`, jadi nilainya cukup disalin.
4. Karena `push` bisa membuat Vec pindah ke tempat baru di heap (kalau capacity penuh). Referensi lama akan menunjuk ke memori yang sudah dibuang. Rust mencegahnya dengan error E0502.
5. `&v` meminjam untuk membaca (elemen `&T`), `&mut v` meminjam untuk mengubah (elemen `&mut T`), `v` mengambil kepemilikan (elemen `T`) sehingga `v` tidak bisa dipakai lagi setelah loop.
6. `Some(nilai_lama)`. Nilai lama ditimpa dengan nilai baru. Kalau kuncinya belum ada, hasilnya `None`.
7. `entry(kata)` membuka slot untuk kunci `kata`. `or_insert(0)` mengisi slot dengan 0 kalau masih kosong, lalu mengembalikan `&mut u32` ke nilai di slot itu. `*` dipakai untuk mengikuti referensi ke angkanya, lalu `+= 1` menambahnya. Tanpa `*`, kita mencoba menambah referensinya (error E0368).
8. Karena urutan HashMap acak dan bisa berubah setiap kali program dijalankan, jadi test-nya kadang lulus kadang gagal. Solusinya: pindahkan ke Vec lalu `sort`, atau pakai `BTreeMap`.
9. `bool`: `true` kalau nilainya baru masuk, `false` kalau sudah ada. Kalau `insert` mengembalikan `false`, berarti nilai itu duplikat.
10. Lazy artinya adaptor seperti `map` hanya menyusun rencana dan tidak mengerjakan apa pun sampai ada consumer. Kode itu tidak melakukan apa-apa, dan Rust memberi warning `unused Map that must be used`.
11. Adaptor mengubah aliran dan menghasilkan iterator baru: `map`, `filter`, `enumerate` (juga `zip`, `take`, `rev`). Consumer menghabiskan iterator dan menghasilkan nilai akhir: `collect`, `sum`, `count` (juga `max`, `fold`, `any`).
12. Karena `iter()` menghasilkan `&i32`, dan `filter` memberi closure referensi ke elemen, jadi `x` bertipe `&&i32`. Membandingkan `&&i32` dengan angka biasa tidak cocok. Perbaikan: `**x > 3`, atau `v.iter().copied().filter(|x| *x > 3)`.
13. Hanya `next`, ditambah menuliskan `type Item`. Semua method lain (`map`, `filter`, `sum`, `collect`, ...) otomatis tersedia.

</details>

---

## 7. Challenge

### 🟡 Statistik Nilai Kelas
Buat program statistik nilai di project `D12-Collection-Iterator`. Semua perhitungan **wajib** memakai rantai iterator dan collection. **Tidak boleh** ada loop dengan index manual seperti `for i in 0..data.len()`.

**Data:**
```rust
struct Siswa {
    nama: String,
    kelas: String,
    nilai: u32,
}
```
Isi `Vec<Siswa>` dengan 10 siswa ini:
| Nama | Kelas | Nilai |
|---|---|---|
| Komang | X-A | 88 |
| Budi | X-B | 72 |
| Citra | X-A | 95 |
| Dewi | X-C | 64 |
| Eka | X-B | 81 |
| Fajar | X-C | 55 |
| Gita | X-A | 77 |
| Hadi | X-B | 90 |
| Intan | X-C | 79 |
| Joko | X-A | 68 |

**Function yang harus dibuat:**
| Function | Tugas | Petunjuk iterator |
|---|---|---|
| `data_siswa() -> Vec<Siswa>` | Mengembalikan 10 siswa di atas | `vec![...]` |
| `rata_rata(data: &[Siswa]) -> f64` | Rata-rata nilai. Kalau `data` kosong, kembalikan `0.0` | `map` lalu `sum` |
| `tertinggi(data: &[Siswa]) -> Option<&Siswa>` | Siswa dengan nilai tertinggi | `max_by_key` |
| `yang_lulus(data: &[Siswa], batas: u32) -> Vec<&Siswa>` | Siswa dengan nilai minimal `batas`, diurutkan dari nilai **terbesar** | `filter`, `collect`, lalu `sort_by_key` dengan `Reverse` |
| `jumlah_per_kelas(data: &[Siswa]) -> HashMap<String, usize>` | Berapa siswa di setiap kelas | `entry(...).or_insert(0)` |
| `kelas_unik(data: &[Siswa]) -> BTreeSet<String>` | Daftar kelas tanpa duplikat, urut | `map` lalu `collect` |
| `grade(nilai: u32) -> char` | `A` (90 ke atas), `B` (80–89), `C` (70–79), `D` (60–69), `E` (di bawah 60) | `match` dengan range |
| `distribusi_grade(data: &[Siswa]) -> BTreeMap<char, usize>` | Berapa siswa untuk setiap grade | `fold` atau `entry` |

**Contoh output** (baris `Terendah` adalah bagian bonus):
```
=== Statistik Nilai Kelas ===
Jumlah siswa : 10
Rata-rata    : 76.90
Tertinggi    : Citra (X-A) dengan nilai 95
Terendah     : Fajar (X-C) dengan nilai 55

--- Lulus (nilai >= 75): 6 siswa ---
 1. Citra   X-A   95
 2. Hadi    X-B   90
 3. Komang  X-A   88
 4. Eka     X-B   81
 5. Intan   X-C   79
 6. Gita    X-A   77

--- Jumlah siswa per kelas ---
X-A: 4 siswa
X-B: 3 siswa
X-C: 3 siswa

Kelas unik: X-A, X-B, X-C

--- Distribusi grade ---
A: **         2
B: **         2
C: ***        3
D: **         2
E: *          1
```

**Syarat:**
- Semua function di atas dibuat dan dipakai di `main` (tidak boleh ada warning `function is never used`)
- Function statistik **tidak boleh** memakai `println!`. Mereka hanya menghitung dan mengembalikan nilai. Yang mencetak hanya `main`
- Tidak ada loop index manual (`for i in 0..data.len()`). `for s in data` atau `for (i, s) in ....enumerate()` boleh
- Bagian "Jumlah siswa per kelas" harus **selalu** tercetak urut X-A, X-B, X-C, walaupun hasil `jumlah_per_kelas` adalah `HashMap` yang urutannya acak
- Minimal **6 unit test** di dalam `#[cfg(test)] mod tests` dengan `use super::*;`, misalnya:
  - `rata_rata` dari data di atas adalah `76.9` (bandingkan dengan selisih kecil, misalnya `(hasil - 76.9).abs() < 1e-9`)
  - `rata_rata(&[])` adalah `0.0`
  - `tertinggi` mengembalikan Citra, dan `tertinggi(&[])` mengembalikan `None`
  - Nama-nama dari `yang_lulus(&data, 75)` adalah `["Citra", "Hadi", "Komang", "Eka", "Intan", "Gita"]`
  - `jumlah_per_kelas` berisi 3 kelas, dan `get("X-A")` adalah `Some(&4)`
  - `kelas_unik` berisi `X-A`, `X-B`, `X-C`
  - `grade` benar di setiap batas: `90 → A`, `89 → B`, `80 → B`, `79 → C`, `60 → D`, `59 → E`
  - Hasil `distribusi_grade`, setelah di-`collect` ke `Vec<(char, usize)>`, adalah `[('A', 2), ('B', 2), ('C', 3), ('D', 2), ('E', 1)]`
- `cargo test` lulus semua
- Jalankan `cargo fmt`, lalu `cargo clippy` harus **tanpa warning**

**Petunjuk:**
- Supaya tidak menulis `String::from` berkali-kali, buat function kecil `fn siswa(nama: &str, kelas: &str, nilai: u32) -> Siswa`.
- Rata-rata: `let total: u32 = data.iter().map(|s| s.nilai).sum();` lalu bagi dengan `data.len()`. Jangan lupa `as f64` untuk keduanya.
- Urutan menurun: `lulus.sort_by_key(|s| Reverse(s.nilai));`, dengan `use std::cmp::Reverse;` di atas file.
- Mencetak HashMap secara urut: `let mut daftar: Vec<(&String, &usize)> = per_kelas.iter().collect();` lalu `daftar.sort();`.
- Menggabungkan isi `BTreeSet<String>` menjadi `"X-A, X-B, X-C"`: ubah dulu ke `Vec<&str>` dengan `map(|k| k.as_str())` lalu `collect`, kemudian pakai `.join(", ")`.
- Bintang di distribusi grade: `"*".repeat(jumlah)`, lalu rata kiri dengan `{:<10}` (Day 11).
- `grade` paling rapi ditulis dengan `match nilai { 90.. => 'A', 80..=89 => 'B', ... }`.
- `tertinggi` mengembalikan `Option<&Siswa>`, yaitu **referensi** ke siswa di dalam Vec, jadi tidak perlu clone.

**Bonus:**
- Tambahkan function `terendah` (pakai `min_by_key`) dan tampilkan di laporan, seperti di contoh output.
- Tambahkan function `rata_rata_per_kelas(data: &[Siswa]) -> BTreeMap<String, f64>` dan tampilkan rata-rata setiap kelas dengan 2 angka di belakang koma.
- Tambahkan function `peringkat_kelas(data: &[Siswa], kelas: &str) -> Vec<&Siswa>` yang hanya berisi siswa dari kelas tertentu, urut dari nilai terbesar.
- Pikirkan: kalau dua siswa sama-sama punya nilai 95, siapa yang dikembalikan `max_by_key`? Tulis test untuk membuktikan jawabanmu.

---

⬅️ **Sebelumnya: [Day 11: String Manipulation, Formatting & Closure](../D11-String-Closure/README.md)**

➡️ **Selanjutnya: [Day 13: Error Handling, Lifetime & Macro](../D13-Error-Lifetime-Macro/README.md)**
