fn main() {
  let siswa: (&str, &str) = ("Komang Apriana", "X IPA 2");
  let mapel: [&str; 5] = ["Matematika", "IPA", "IPS", "Bahasa Indonesia", "Agama"];
  let nilai: [i32; 5] = [100, 80, 72, 77, 90];
  let (nama, kelas) = siswa;

  println!("==============================");
  println!("          RAPOR MINI");
  println!("==============================");
  println!("Nama\t: {nama}");
  println!("Kelas\t: {kelas}");
  println!("==============================");
  println!("{:<18}: {}", mapel[0], nilai[0]);
  println!("{:<18}: {}", mapel[1], nilai[1]);
  println!("{:<18}: {}", mapel[2], nilai[2]);
  println!("{:<18}: {}", mapel[3], nilai[3]);
  println!("{:<18}: {}", mapel[4], nilai[4]);
  println!("==============================");
  println!("{:<18}: {}", "Total", nilai.iter().sum::<i32>());
  println!("{:<18}: {:.2}", "Rata-rata", check_rata(nilai));
  println!("{:<18}: {} mapel", "Mapel tuntas", check_tuntas(nilai));
  println!("==============================");
  println!("{:<18}: {}", "Lulus?", check_lulus(nilai));
  println!("{:<18}: {}", "Semua nilai >= 60?", check_lulus(nilai));
  println!("{:<18}: {}", "Nilai Sempurna?", check_sempurna(nilai));
}

fn check_tuntas(nilai: [i32; 5]) -> i32 {
  let mut tuntas = 0;

  for i in nilai {
    if i >= 75 {
      tuntas += 1;
    }
  }

  tuntas
}

fn check_lulus(nilai: [i32; 5]) -> bool {
  for i in nilai {
    if i < 60 {
      return false;
    }
  }
  true
}

fn check_sempurna(nilai: [i32; 5]) -> i32 {
  let mut result = 0;
  for i in nilai {
    if i == 100 {
      result += 1;
    }
  }
  result
}

fn check_rata(nilai: [i32; 5]) -> f64 {
  let jumlah: i32 = nilai.iter().sum();
  jumlah as f64 / nilai.len() as f64
}
