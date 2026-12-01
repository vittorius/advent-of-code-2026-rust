use std::path::Path;

use aoc_api::{Part, Puzzle, Session, Verdict};
use tokio::fs::{self};

pub const SESSION: &str = "53616c7465645f5f0e9d7d4cd6dd29027e5facffc2ad7cb50f4f179d60c5f9720b7c67d7c23fdc81377cbb4a5f0749105df32351467f377fbd1637534074f331";
pub const IDENTIFICATION: &str =
    "github.com/vittorius/advent-of-code-2026 by post.vittorius@gmail.com";

pub async fn get_input(day: u8) -> anyhow::Result<String> {
    // Initialize session with your cookie and contact info
    let session = Session::new(SESSION, IDENTIFICATION)?;

    // Target a specific year and day
    let puzzle = Puzzle::at(2026, day)?;

    // Download puzzle input
    let file_name = format!("day_{day}_input.txt");
    let file_path = Path::new(&file_name);
    let input = if fs::try_exists(file_path).await? {
        println!("Input data exists, using it");
        fs::read_to_string(file_path).await?
    } else {
        println!("No input data found, retrieving");
        let input = session.input_text(puzzle).await?;
        fs::write(file_path, input.as_bytes()).await?;
        input
    };

    Ok(input)
}

pub async fn submit_solution(day: u8, part: Part, answer: &str) -> anyhow::Result<()> {
    // Initialize session with your cookie and contact info
    let session = Session::new(SESSION, IDENTIFICATION)?;

    // Target a specific year and day
    let puzzle = Puzzle::at(2026, day)?;

    match session.submit(puzzle, part, answer).await? {
        Verdict::Correct => println!("Gold star!"),
        verdict => println!("Result: {verdict}"),
    }

    Ok(())
}

pub async fn submit_solution_part_one(day: u8, answer: &str) -> anyhow::Result<()> {
    submit_solution(day, Part::One, answer).await
}
