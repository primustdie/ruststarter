use std::io::{self, Write};

fn main() {
    println!("Hello, world!");
}

#[test]
fn mini_challenge_variable() {
    let name = "Apriana";
    let kota = "Gianyar";
    let hobby = "Playing Guitar";

    println!("{name}, from {kota}, hobby {hobby}");

    let mut langkah = 0;
    print!("{langkah}, ");
    langkah = 1000;
    print!("{langkah}, ");
    langkah = 2500;
    println!("{langkah}. ");

    let berat = 70;
    let berat = berat + 2;
    let berat = berat - 5;
    println!("{berat}");
    assert_eq!(berat, 67);
}

#[test]
fn mini_challenge_datatype() {
    let umur: i32 = 23;
    let ipk: f64 = 3.97;
    let nama: &str = "Apriana";
    let jumlah: i32 = 10;
}

#[test]
fn challenge() {
    let (harga_beras, jumlah_beras) = (14_500, 2);
    let (harga_telur, jumlah_telur) = (28_000, 1);
    let (harga_minyak, jumlah_minyak) = (17_000, 2);
    let (harga_gula, jumlah_gula) = (16_500, 1);

    let subtotal: i64 = (jumlah_beras * harga_beras)
        + (jumlah_telur * harga_telur)
        + (jumlah_minyak * harga_minyak)
        + (jumlah_gula * harga_gula);

    let after_discount = subtotal - (subtotal * 10 / 100);
    let after_ppn = after_discount + (after_discount * 11 / 100);

    println!("===========================================");
    println!("{:>26}", "INDOMARET");
    println!("===========================================");
    println!(
        "Beras \t {jumlah_beras} x {harga_beras}\t=\t{}",
        harga_beras * jumlah_beras
    );
    println!(
        "Telur \t {jumlah_telur} x {harga_telur}\t=\t{}",
        jumlah_telur * harga_telur
    );
    println!(
        "Minyak \t {jumlah_minyak} x {harga_minyak}\t=\t{}",
        jumlah_minyak * harga_minyak
    );
    println!(
        "Gula \t {jumlah_gula} x {harga_gula}\t=\t{}",
        jumlah_gula * harga_gula
    );
    println!("===========================================");
    println!("Subtotal\t\t=\t{}", subtotal);
    println!("Discount 10%\t\t=\t{}", subtotal * 10 / 100);
    println!("Setelah Discount\t=\t{}", after_discount);
    println!("PPN 11%\t\t\t=\t{}", after_discount * 11 / 100);
    println!("===========================================");
    println!("Total Bayar\t\t=\t{}", after_ppn);

    loop {
        let tunai = input_number("masukkan tunai: ");
        if i64::from(tunai) < after_ppn {
            println!("Uang tidak cukup, berika lagi!");
            continue;
        } else {
            println!("Tunai\t\t=\t{}", tunai);
            println!("Kembalian\t\t=\t{}", i64::from(tunai) - after_ppn);
            println!("Terimakasih!");
            break;
        }
    }
}

fn input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().unwrap();
    let mut s = String::new();
    io::stdin().read_line(&mut s).unwrap();
    return s.to_string();
}

fn input_number(prompt: &str) -> i32 {
    loop {
        let input = input(prompt);

        match input.trim().parse::<i32>() {
            Ok(num) => break num,
            Err(_) => {
                println!("Invalid number");
                continue;
            }
        }
    }
}
