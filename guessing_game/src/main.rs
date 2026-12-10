use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Number Guessing Game!!");

    //let apples = 5; //immutable
    //let mut bananas = 5; // mutable

    let random_secret_number = rand::rng().random_range(1..=100); //inclusive on the lower and upper bounds, so we need to specify 1..=100

    loop {
        println!("Please input your guess number: ");

        let mut guess = String::new(); //String::new, a function that returns a new instance of a String. String is a string type provided by the standard library that is a growable, UTF-8 encoded bit of text.
                                       //The :: syntax in the ::new line indicates that new is an associated function of the String type. An associated function is a function that’s implemented on a type, in this case String. This new function creates a new, empty string.
                                       // In full, the let mut guess = String::new(); line has created a mutable variable that is currently bound to a new, empty instance of a String. Whew!

        // guess = "guess";

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to guess sorry"); // like variables, references are immutable by default
                                              //read_line puts whatever the user enters into the string we pass to it, but it also returns a Result value. Result is an enumeration, often called an enum,
                                              // Result’s variants are Ok and Err. The Ok variant indicates the operation was successful, and it contains the successfully generated value. The Err variant means the operation failed, and it contains information about how or why the operation failed.

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        }; //shadowing and this is not mutable

        println!("You guess: {guess}");

        match guess.cmp(&random_secret_number) {
            Ordering::Equal => {
                println!("You win!");
                break;
            }
            Ordering::Greater => println!("Too big!"),
            Ordering::Less => println!("Too Small!"),
        }
    }

    // println!("{}", apples); //{} tells Rust where to insert the value of a variable inside a string."{}" is a placeholder.apples provides the value.Rust replaces {} with 5.
    // In Rust, variables are immutable by default, meaning once we give the variable a value, the value won’t change.
}
