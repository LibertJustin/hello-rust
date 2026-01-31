use rand::Rng;
use std::cmp::Ordering;
use std::io::{self, Write};

fn main() {
    println!("Guess the number !");
    let secret_number = rand::thread_rng().gen_range(1..=100);
    loop {
        print!("==> ");
        io::stdout().flush().unwrap(); // Cette ligne et la précédente c'est pour print mais sans passer de ligne
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line.");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small."),
            Ordering::Greater => println!("Too big."),
            Ordering::Equal => break println!("You won !"),
        }
    }
}
