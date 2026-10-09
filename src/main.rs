use rand::rngs::StdRng;
use rand::Rng;
use rand::SeedableRng;
use std::io::{self, Write};

const START_GOLD: u64 = 100;
const FOOD_PRICE: u64 = 5;
const MAX_SEED: u64 = 9999;

fn print_menu() {
    println!("  --- Trail Trader Menu ---");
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
            println!("Error. Please try again:");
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
    println!("  --- Status (Day {}) ---", day);
    println!("Gold: {}", gold);
    println!("Food: {}", food);
}

fn main() { 
    println!("enter a seed (1-{}: ", MAX_SEED);
    let _ = io::stdout().flush();
    let seed = read_number(1, MAX_SEED);
    let mut gold = START_GOLD;
    let mut food = 0; 
    let mut day = 1;
    let mut roll_count = 0;

    loop {
	print_menu(); 
	let choice = read_number(1, 5);

	match choice {
	    1 => {
		if !can_afford(gold, FOOD_PRICE) {
		    println!("You cannot afford any food!");
		} else {
		    let max_units = gold / FOOD_PRICE;
		    println!("How many units of food to buy? (1-{}): ", max_units);
		    let _ = io::stdout().flush();
		    let units = read_number(1, max_units);
		    let cost = units * FOOD_PRICE;

		    gold -= cost;
		    food += units;
		    day += 1;

		    println!("Bought {} food for {} gold.", units, cost);
		}
	    }
	    2 => { 
		let roll = roll_die(seed + roll_count);
		roll_count += 1;
		let food_gained = hunt_food(roll);
		food += food_gained;
		day += 1;

		println!("You rolled a {}. Gained {} food!", roll, food_gained);
	    }

            3 => {
                let roll_total = roll_many(seed + roll_count, 3);
                roll_count += 3;

                let gold_gained = 2 * roll_total;
                gold += gold_gained;
                day += 1;

                println!("Caravan trade rolls total: {}. Earned {} gold!", roll_total, gold_gained);
            }
	    4 => {
                print_status(gold, food, day);
            }
            5 => {
                println!("Final Game Over Status:");
                print_status(gold, food, day);
                println!("Thank you for playing Trail Trader!");
                break;
            }
            _ => unreachable!(),
        }
    }
}

    
