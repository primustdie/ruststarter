use std::{
  io::{self, Write},
  vec,
};

fn input_string(prompt: &str) -> String {
  print!("{prompt}");
  io::stdout().flush().unwrap();
  let mut n = String::new();
  io::stdin().read_line(&mut n).unwrap();
  n.trim().to_string()
}

fn input_number(prompt: &str) -> i32 {
  loop {
    let num = input_string(prompt);

    match num.trim().parse::<i32>() {
      Ok(num) => {
        return num;
      }
      Err(_) => {
        println!("Invalid number format!");
        continue;
      }
    };
  }
}

fn main() {
  let mut cart: Vec<String> = Vec::new();

  loop {
    println!("Choose Menu:");
    println!("1. Input something to cart");
    println!("2. Print cart");
    println!("3. Exit");
    let user_input = input_number("Choose 1, 2 or 3: ");

    if user_input != 1 || user_input != 2 || user_input != 3 {
      println!("\nOnly choose 1, 2 or 3");
    }

    if user_input == 3 {
      println!("Thankyou!");
      break;
    }

    if user_input == 2 {
      print_cart(&cart);
    }
    if user_input == 1 {
      input_cart(&mut cart);
    }
  }
}

fn input_cart(cart: &mut Vec<String>) {
  let name = input_string("input product name: ");
  cart.push(name);
}

fn print_cart(cart: &Vec<String>) {
  for (i, item) in cart.iter().enumerate() {
    println!("{i}. {item}");
  }
}
