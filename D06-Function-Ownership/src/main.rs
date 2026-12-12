use std::io::{self, Write};

fn main() {
  println!("=== Kalkulator Function ===");

  let nama: String = input_string("Siapa nama kamu? ");
  let salam = buat_salam(nama);
  println!("{salam}");

  let angka_pertama: u32 = input_number("Masukkan Angka Pertama: ");
  let angka_kedua: u32 = input_number("Masukkan Angka Kedua: ");

  println!(
    "\n{angka_pertama} + {angka_kedua} = {}",
    tambah(angka_pertama as f64, angka_kedua as f64)
  );
  println!(
    "{angka_pertama} - {angka_kedua} = {}",
    kurang(angka_pertama as f64, angka_kedua as f64)
  );
  println!(
    "{angka_pertama} x {angka_kedua} = {}",
    kali(angka_pertama as f64, angka_kedua as f64)
  );
  println!(
    "{angka_pertama} / {angka_kedua} = {}\n",
    bagi(angka_pertama as f64, angka_kedua as f64)
  );

  println!("Persegi panjang {angka_pertama} x {angka_kedua}");
  println!(
    "{:<10}: {}",
    "Luas",
    luas_persegi_panjang(angka_pertama as f64, angka_kedua as f64)
  );
  println!(
    "{:<10}: {}",
    "Keliling",
    keliling_persegi_panjang(angka_pertama as f64, angka_kedua as f64)
  );
}

fn tambah(a: f64, b: f64) -> f64 {
  a + b
}

fn kurang(a: f64, b: f64) -> f64 {
  a - b
}

fn kali(a: f64, b: f64) -> f64 {
  a * b
}

fn bagi(a: f64, b: f64) -> f64 {
  a / b
}

fn luas_persegi_panjang(panjang: f64, lebar: f64) -> f64 {
  panjang * lebar
}

fn keliling_persegi_panjang(panjang: f64, lebar: f64) -> f64 {
  (panjang + lebar) * 2.0
}

fn buat_salam(nama: String) -> String {
  format!("Hallo {nama}, Selamat datang di Kalkukator Function")
}

fn input_string(prompt: &str) -> String {
  print!("{prompt}");
  io::stdout().flush().unwrap();
  let mut i = String::new();
  io::stdin().read_line(&mut i).unwrap();
  i.trim().to_string()
}

fn input_number(prompt: &str) -> u32 {
  loop {
    let i = input_string(prompt);
    match i.trim().parse::<u32>() {
      Ok(num) => break num,
      Err(_) => {
        println!("{i} is not a number");
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_operation() {
    assert_eq!(tambah(10.0, 20.0), 30.0);
    assert_eq!(kali(10.0, 20.0), 200.0);
    assert_eq!(kurang(20.0, 10.0), 10.0);
    assert_eq!(bagi(20.0, 10.0), 2.0);
    assert_eq!(luas_persegi_panjang(20.0, 10.0), 200.0);
    assert_eq!(keliling_persegi_panjang(20.0, 10.0), 60.0);
  }
}
