use std::io;

fn main(){
    println!("This is a guessing game!!");

    println!("Enter a random number: ");

    let mut storage: String = String::new();

    io::stdin().read_line(&mut storage).expect("Error occured!");
    println!("You entered: {storage} ");

    // if storage:<i32> < 100 {
    //     println!("You entered number greater than 100");
    // }
}