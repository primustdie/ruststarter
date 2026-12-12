use std::io::{self, Write};

fn main() {
    println!("Day 3 - Function");
    // normal functions
    hello();
    // function with parameters
    hello_name("Komang", "Apriana");
    // function with default parameters
    hello_default_name(None, Some("Gede"));
    // function with return type
    println!("{}", hello_return("Gede", "Apriana"));
    // recursive functions
    let value = number_input("Insert number to search fac result: ");
    match  factorial(value) {
        Some(result) => println!("{value} factorial is {result}"),
        _ => println!("{value}! to big for i32, max {}", i32::MAX),
    }

    // function return multiple values
    let (name, age, hobby) = multiple_values("Apriana", 23, "Fishing");
    println!("{name}, {age}, {hobby}");
}

fn input(val: &str) -> String {
    print!("{val}");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    return input.trim().to_string();
}

fn number_input(val: &str) -> i32 {
    loop {
        let text = input(val);
        match text.parse::<i32>() {
            Ok(n) => return n,
            Err(_) => println!("{text} not a number. try again!")
        }
    }
}

fn hello() {
    println!("This is normal functions")
}

fn hello_name(first_name: &str, last_name: &str) {
    println!("Hello {first_name} {last_name}");
}

fn hello_default_name(first_name: Option<&str>, last_name: Option<&str>) {
    let first_name = first_name.unwrap_or("Komang");
    let last_name = last_name.unwrap_or("Apriana");
    println!("Hello {first_name} {last_name}")
}

fn hello_return(first_name: &str, last_name: &str) -> String {
    format!("Hello {first_name} {last_name}").to_string()
}

fn factorial(val: i32)-> Option<i32> {
    if val <= 1 { return Some(1); }
    let prev = factorial(val - 1)?;
    val.checked_mul(prev)
}

fn multiple_values(name: &'static str, age: i32, hobby: &'static str) -> (&'static str, i32, &'static str) {
    (name, age, hobby)
}