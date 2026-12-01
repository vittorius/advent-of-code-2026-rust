use std::{cmp::Reverse, collections::HashMap};

use advent_of_code_2026_rust::{get_input, submit_solution_part_one};
use tokio::main;

#[main(flavor = "local")]
async fn main() -> anyhow::Result<()> {
    const DAY: u8 = 1;

    let input = get_input(DAY).await?;

    // Solve!
    let mut freqs = HashMap::<usize, usize>::new();
    for s in input.split('\n') {
        if s.is_empty() {
            continue;
        }
        freqs.entry(s.parse()?).and_modify(|c| *c += 1).or_insert(1);
    }

    let mut freqs = Vec::from_iter(freqs.into_iter());
    freqs.sort_by_key(|a| Reverse(a.1));
    let prod = freqs.iter().map(|pair| pair.0).take(3).product::<usize>();

    submit_solution_part_one(DAY, &prod.to_string()).await?;

    Ok(())
}
