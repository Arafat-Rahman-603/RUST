use std::io;
use rand::prelude::*;

fn main() {
    let mut rng = rand::rng();
    let num = rng.random_range(1..100);
    loop {
        let mut input = String::new();
        println!("Input a number between 1 to 99");
        io::stdin().read_line(&mut input).expect("error: unable to read user input");
        let input:u8 = match input.trim().parse(){
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };
        println!(" num : {}",num);
        if input > 100 { println!("Invalid Input : {}",input);} 
        if num == input { return println!("You are winner : {}",input);} 
        println!("Try again!")
    }
}
