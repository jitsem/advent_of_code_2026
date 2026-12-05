use crate::common::day::Day;
use std::{collections::HashMap, error::Error};

pub struct Day1;
impl Day for Day1 {
    fn get_name(&self) -> &str {
        "Dusty Shed"
    }

    fn get_file_key(&self) -> &str {
        "day1"
    }

    fn get_description(&self) -> &str {
        "Trouble with IDs"
    }

    fn solve_part1(&self, input: &str) -> Result<String, Box<dyn Error>> {
        let mut map = input_into_count_map(input);
        let mut largest: Vec<u64> = Vec::with_capacity(3);
        for _ in 0..3 {
            let mut largest_count = (0u64, 0u64);
            for kv in map.iter() {
                if *kv.1 > largest_count.1 {
                    largest_count = (*kv.0, *kv.1)
                }
            }
            map.remove(&largest_count.0);
            largest.push(largest_count.0);
        }
        let res = largest.iter().product::<u64>().to_string();
        Ok(res)
    }

    fn solve_part2(&self, input: &str) -> Result<String, Box<dyn Error>> {
        let mut map = input_into_count_map(input);
        let mut smallest: Vec<u64> = Vec::with_capacity(3);
        for _ in 0..3 {
            let mut smallest_count = (0u64, u64::MAX);
            for kv in map.iter() {
                if *kv.1 < smallest_count.1 {
                    smallest_count = (*kv.0, *kv.1)
                }
            }
            map.remove(&smallest_count.0);
            smallest.push(smallest_count.0);
        }
        let res = smallest.iter().product::<u64>().to_string();
        Ok(res)
    }
}

fn input_into_count_map(input: &str) -> HashMap<u64, u64> {
    let mut map: HashMap<u64, u64> = HashMap::new();
    let split: Vec<u64> = input
        .split_ascii_whitespace()
        .filter_map(|s| s.parse::<u64>().ok())
        .collect();
    for el in split {
        map.entry(el).and_modify(|v| *v += 1).or_insert(1);
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        let day = Day1;
        let input =
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "186276");
    }

    #[test]
    fn example_2() {
        let day = Day1;
        let input =
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "193050");
    }
}
