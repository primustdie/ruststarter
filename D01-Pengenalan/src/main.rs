// Day 01: Hello World & Unit Test pertama
// Jalankan: cargo run
// Test:     cargo test

fn main() {
    println!("Hello, world!");
    println!("Saya sedang belajar Rust 🦀");
    println!("1 + 2 = {}", 1 + 2);
}

#[test]
fn test_penjumlahan() {
    assert_eq!(2 + 2, 4);
}

#[test]
fn test_lebih_besar() {
    assert!(10 > 2);
}

#[test]
fn name_card() {
    let age = 23;
    let current_year = 2026;
    let born_year = 2003;
    println!("+---------------------------------------+");
    println!("|\tNama\t: Komang Apriana\t|");
    println!("|\tKota\t: Denpasar\t\t|");
    println!("|\tHobi\t: Ngoding\t\t|");
    println!("+---------------------------------------+");
    assert_eq!(current_year - born_year, age);
    assert_eq!(current_year - born_year, 21, "Age must be 23");
}
