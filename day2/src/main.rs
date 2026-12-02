#[path = "./utils/file.rs"]
mod file;

use std::{println};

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

    let instructions = get_instruction_list(&raw_data);
    let distance = get_instruction_travel_distance(&instructions);
    println!("Distance: {}", distance);

    let opt_inst = get_optimized_instruction_list(&instructions);
    let opt_dist = get_instruction_travel_distance(&opt_inst);
    println!("Opt. Distance: {}", opt_dist);
}

fn get_instruction_travel_distance(instructions: &Vec<char>) -> i32 {
    let waypoints = String::from("roygbv");

    let mut distance: i32 = 0;
    let mut current_pos: i32 = 0;

    for instruction in instructions {
        println!("Current: {}, Next {}", waypoints.chars().nth(current_pos as usize).unwrap(), instruction);
        let next = waypoints.chars().position(|wp| wp == *instruction).unwrap() as i32;
        if  next <= current_pos {
            distance += waypoints.len() as i32 - current_pos;
            current_pos = 0;
        }
        distance += next - current_pos;
        current_pos = next;
    }

    distance
}

fn get_optimized_instruction_list(instructions: &[char]) -> Vec<char> {
    let mut opt_inst = Vec::new();
    let opt_path = String::from("rvbgyo");

    for waypoint in opt_path.chars() {
        opt_inst.extend(instructions.iter().filter(|i| **i == waypoint));
    }

    opt_inst
}

fn get_instruction_list(raw_data: &str) -> Vec<char> {
    let mut list = Vec::new();
    for c in raw_data.chars() {
        list.push(c);
    }
    list[0..list.len()-1].to_vec()
}
