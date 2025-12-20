use std::io::{self, Read};

fn fib(n: i32) -> i32 {
    if n <= 1 {
        return n;
    }

    return fib(n - 1) + fib(n - 2);
}

fn main() {
    let mut input: String = String::new();

    loop {
        input.clear();

        println!("Enter a number to calculate the fubonacii sequence with input = n");

        io::stdin().read_line(&mut input).expect("Couldn't read input!");

        let n: i32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => continue
        };

        println!("fib[{n}] = {}", fib(n));
    }
}
