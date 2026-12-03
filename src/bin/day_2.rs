use advent_of_code_2026_rust::{get_input, submit_solution_part_one};
use tokio::main;

#[main(flavor = "local")]
async fn main() -> anyhow::Result<()> {
    const DAY: u8 = 2;

    let input = get_input(DAY).await?;
    let input = input.trim();

    submit_solution_part_one(DAY, &solution(input).to_string()).await?;

    Ok(())
}

fn solution(input: &str) -> i32 {
    let mut sum = 0;
    let mut offset_current = 0;

    for letter in input.chars() {
        let offset = match letter {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!("Only roygbv letters are accepted as waypoints"),
        };

        if offset <= offset_current {
            sum += 6 - offset_current;
            sum += offset;
        } else {
            sum += offset - offset_current;
        }
        offset_current = offset;
    }

    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(solution("roygbv"), 11);
    }

    #[test]
    fn test_2() {
        assert_eq!(solution("vbgyor"), 30);
    }

    #[test]
    fn test_3() {
        assert_eq!(solution("vvvvvv"), 35);
    }
}
