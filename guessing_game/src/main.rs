use std::io;
use rand::RngExt;
use std::cmp::Ordering;

//prelude
// third

fn main() {
    println!("Guess the number");
    let secret_number = rand::rng().random_range(1..101);
    loop {
        println!("Please input your guess.");

        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            // Result
            // --- OK
            // --- Err
            .expect("Failed to read line");
        println!("You guessed: {}", guess);
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        // shadowing
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            },
        }
    }
}
