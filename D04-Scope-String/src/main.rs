use std::io::{self, Write};

fn main() {
  fizz_buzz();
}

fn input_string(prompt: &str) -> String {
  print!("{prompt: }");
  io::stdout().flush().unwrap();
  let mut i = String::new();
  io::stdin().read_line(&mut i).unwrap();
  i.trim().to_string()
}

fn input_number(prompt: &str) -> i32 {
  loop {
    let num = input_string(prompt);

    match num.trim().parse::<i32>() {
      Ok(num) => break num,
      Err(_) => {
        println!("Invalid number!");
      }
    }
  }
}

fn fizz_buzz() {
  loop {
    let total = input_number("Input height: ");
    if total <= 0 {
      println!("Please input more than 0!");
    } else {
      for i in 1..=total {
        if i % 3 == 0 && i % 5 == 0 {
          println!("{i}: FizzBuzz");
        } else if i % 3 == 0 {
          println!("{i}: Fizz");
        } else if i % 5 == 0 {
          println!("{i}: Buzz");
        } else {
          println!("{i}");
        }
      }
      break;
    }
  }
}
