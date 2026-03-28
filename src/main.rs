use rand::Rng;
use std::io;

fn main() {
    loop {
        let mut choice = String::new();
        let guess = rand::rng().random_range(1..=3);
        println!("Rock, Paper , scissors");
        println!("1. Rock\n2. Paper\n3. Scissors\n4. Quit");
        println!("Please input your choice:");

        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read line!");

        let choice: u32 = choice
            .trim()
            .parse()
            .expect("Please choose one of the above.");

        if choice == 4 {
            break;
        }

        println!("You choose: {choice}");

        if choice == 1 {
            if guess == 1 {
                println!("A tie, both choose rock.");
            } else if guess == 2 {
                println!("You lose, Paper covers rock.");
            } else {
                println!("You win, Rock destroys scissors.");
            }
        } else if choice == 2 {
            if guess == 1 {
                println!("You win, Paper covers rock.");
            } else if guess == 2 {
                println!("A tie, both choose paper.");
            } else {
                println!("You lose, Scissors cut paper.");
            }
        } else {
            if guess == 1 {
                println!("You lose, Rock destroys scissors.");
            } else if guess == 2 {
                println!("You win, Scissors cut paper.");
            } else {
                println!("A tie, both choose scissors.");
            }
        }

        println!("----------------END------------------");
    }
}
