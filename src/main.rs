use rand::rngs::StdRng;
use rand::Rng;
use rand::SeedableRng;
use std::io::{self, Write};

const START_GOLD: u64 = 100;
const FOOD_PRICE: u64 = 5;
const MAX_SEED: u64 = 9999;

