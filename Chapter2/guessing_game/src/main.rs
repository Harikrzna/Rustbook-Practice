use std::io; // io is a module
use rand::prelude::*; 
use std::cmp::Ordering; // Ordering is a enum

fn main() {
    println!("Hello, world!");

    let secret_number=rand::rng().random_range(1..=100); 
    // random_rage method is part of RngExt trait and takes a range expression, here start.. =end

    loop{
        println!("Guess the number!");
        println!("Please Input Your Guess!");
    
        let mut guess = String::new(); //new is a associated method of type String
    
        io::stdin()
        .read_line(&mut guess) // read_line return an Result enum with Ok and Err as Variants
        .expect("Failed to read line");

        println!("You Guessed: {guess}");
    
        //shadowing example
        let guess: u32 = match guess.trim().parse(){
            Ok(num) => num,
            Err(_) => continue,
        };

        match guess.cmp(&secret_number){
            Ordering::Less => println!("Too small!!"),
            Ordering::Greater => println!("Too Large!!"),
            Ordering::Equal => {
                println!("You win!!");
                break;
            } 
        }
    }
    

    println!("The secret number is: {secret_number}");

}
