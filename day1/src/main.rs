#[path = "./utils/file.rs"]
mod file;

use std::{collections::HashMap, println};

use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[arg(short, long, value_name = "FILE", required = true)]
    file: String,
}

fn main() {
    let cli = Cli::parse();
    let file_path = cli.file;
    let raw_data = file::load_file(&file_path);
    let ids = get_ids(&raw_data);
    let counts = get_id_counts(&ids);
    let top3 = get_top_three_ids(counts);
    let mut total = 1;
    for top in top3 {
        println!("{}", top);
        total *= top;
    }
    println!("Total: {}", total);
}

fn get_top_three_ids(counts: HashMap<i32, i32>) -> Vec<i32> {
    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by_key(|a| a.1);
    //sorted.reverse();


    println!("{:?}", sorted);

    sorted = sorted[0..3].to_vec();
    sorted.iter().map(|a| *a.0).collect::<Vec<i32>>()
}

fn get_id_counts(ids: &Vec<i32>) -> HashMap<i32, i32> {
    let mut counts = HashMap::new();
    for id in ids {
        let count = counts.entry(*id).or_insert(0);
        *count += 1;
    }
    counts
}

fn get_ids(raw_data: &str) -> Vec<i32> {
    let mut result = Vec::new();
    for line in raw_data.lines() {
        result.push(line.parse::<i32>().unwrap());
    }
    result
}
