use std::io; // Input output library (standart library or std)
use std::cmp::Ordering;
use rand::prelude::*;


fn main() {
    println!("Guessing the number!");
    
    let secret_number = rand::rng().random_range(1..=100);
    
    println!("The secret number is {secret_number}");
    loop {
        println!("Please input your guess.");
        let mut guess = String::new(); // Variable that store the user input
                                   // let statement to create variable
                                   // mut (immutable by default) once we give the variable a value, the value won't change

        io::stdin().read_line(&mut guess).expect("Failed to read line!");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
    
        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You Win!");
                break;
            }
        }
    }
}
