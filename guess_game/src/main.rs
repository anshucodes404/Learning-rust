use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess game");

    let secret_number = rand::random_range(1..=100);

    loop {
        println!("Please input your guess");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read user input");

        let guess: u32 = match guess.trim().parse(){
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid input number");
                continue;
            },
        };
        // println!("You guessed {guess}\n");
        match guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("You won");
                break;
            }
            Ordering::Less => println!("Too small"),
            Ordering::Greater => println!("Too big"),
        }
    }
}
