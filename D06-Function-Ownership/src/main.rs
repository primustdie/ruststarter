fn main() {
  cetak_bintang(3);
  println!("{}", luas_segitiga(10.0, 6.0));
}

fn cetak_bintang(jumlah: u32) {
  for _ in 1..=jumlah {
    print!("*");
  }
}

fn luas_segitiga(alas: f64, tinggi: f64) -> f64 {
  alas * tinggi * 0.5
}

fn is_lulus(nilai: u32) -> bool {
  nilai >= 75
}

fn nilai_huruf(nilai: u32) -> char {
  if nilai >= 85 {
    return 'A';
  } else if nilai >= 70 {
    return 'B';
  } else if nilai >= 55 {
    return 'C';
  }
  'D'
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_lulus() {
    assert!(is_lulus(80));
    assert!(!is_lulus(50));
    assert!(is_lulus(100));
  }

  #[test]
  fn test_nilai_huruf() {
    assert_eq!(nilai_huruf(85), 'A');
    assert_eq!(nilai_huruf(100), 'A');
    assert_eq!(nilai_huruf(50), 'D');
    assert_eq!(nilai_huruf(55), 'C');
    assert_eq!(nilai_huruf(70), 'B');
  }
}
