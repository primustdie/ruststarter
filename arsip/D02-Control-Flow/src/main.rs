mod control;

fn main() {
    // control::ifelse();
    // control::even_odd();
    // control::looping();
    // control::triangle();
    // control::time_table();
    // control::do_while();
}

fn rev_fn(i: u32) -> u32 { 
    if i <= 1 {
      return 1;
    } 
    i * rev_fn(i - 1)
}

#[test]
fn factorial() {
    let start = 4;
    println!("Result: {}", rev_fn(start));
}

