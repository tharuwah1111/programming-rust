use std::cmp::Ordering;
use std::io;
use rand::prelude::*;

fn main(){
    let secret_number = rand::rng().random_range(1..=100);
    println!("Welcome to the number guessing game");
    
    loop{
    println!("Please input value 1 - 100 ");
    let mut guess = String::new();
    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");
    let guess: u32 = match guess.trim().parse(){
        Ok(num) => num,
        Err(_) => continue,
    };
    match guess.cmp(&secret_number){
        Ordering::Less => println!("number is too small"),
        Ordering::Greater => println!("number is too big"),
        Ordering::Equal => {
        println!("You are a winner");
        break;
        }
      }
    }
}
