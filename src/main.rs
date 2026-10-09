use rand::rngs::StdRng;
use rand::Rng;
use rand::SeedableRng;
use std::io::{self, Write};

const START_GOLD: u64 = 100;
const FOOD_PRICE: u64 = 5;
const MAX_SEED: u64 = 9999;

fn print_menu() {
    println!("\n=== Trail Trader Menu ===");
    println!("1. Buy food");
    println!("2. Hunt");
    println!("3. Trade with caravan");
    println!("4. View status");
    println!("5. Quit");
    print!("Choose an option (1-5): ");
    let _ = io::stdout().flush();
}

fn read_number(min: u64, max: u64) -> u64 {
    loop {
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            println!("Error reading input. Please try again:");
            continue;

        }

        match input.trim().parse::<u64>() {
            Ok(num) if num >= min && num <= max => return num,
            _ => {
                println!("Invalid input. Enter a whole number between {} and {}:", min, max);
                let _ = io::stdout().flush();
            }
        }
    }
}

fn roll_die(seed: u64) -> u64 {
    let mut rng = StdRng::seed_from_u64(seed);
    rng.random_range(1..=6)
}

fn roll_many(seed: u64, count: u64) -> u64 {
    let mut sum = 0;
    for i in 0..count {
        sum += roll_die(seed + i);
    }
    sum
}

fn hunt_food(roll: u64) -> u64 {
    match roll {
        1 => 0,
        2 | 3 => 10,
        4 | 5 => 20,
        6 => 40,
        _ => 0,
    }
}

fn can_afford(gold: u64, cost: u64) -> bool {
    gold >= cost
}

fn print_status(gold: u64, food: u64, day: u64) {
    println!("\n--- Status (Day {}) ---", day);
    println!("Gold: {}", gold);
    println!("Food: {}", food);
}
