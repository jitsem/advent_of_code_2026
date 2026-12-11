use crate::common::day::Day;
use std::error::Error;

const PATH: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub struct Day2;
impl Day for Day2 {
    fn get_name(&self) -> &str {
        "Fulminating Farmland"
    }

    fn get_file_key(&self) -> &str {
        "day2"
    }

    fn get_description(&self) -> &str {
        "A Travelling Robot"
    }

    fn solve_part1(&self, input: &str) -> Result<String, Box<dyn Error>> {
        let inf = PATH.iter().cycle().skip(1); //skip the first, since we are at that position already
        let mut route = input.trim().chars(); //trim to get rid of new line
        let mut current = route.next();
        for (i, el) in inf.enumerate() {
            match current {
                Some(c) if c == *el => current = route.next(),
                Some(_) => continue,
                None => return Ok((i).to_string()),
            }
        }
        panic!("reached end of inf loop")
    }

    fn solve_part2(&self, input: &str) -> Result<String, Box<dyn Error>> {
        let inf = PATH.iter().cycle().skip(1); //skip the first, since we are at that position already
        let mut route: Vec<RouteChar> = input.trim().chars().map(RouteChar).collect(); //trim to get rid of new line
        route.sort();
        let mut route = route.iter();
        let mut current = route.next();
        for (i, el) in inf.enumerate() {
            match current {
                Some(c) if c.0 == *el => current = route.next(),
                Some(_) => continue,
                None => return Ok((i).to_string()),
            }
        }
        panic!("reached end of inf loop")
    }
}

#[derive(PartialEq, Eq)]
struct RouteChar(char);
impl RouteChar {
    fn get_order(&self) -> u8 {
        match self.0 {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => panic!("not a valid robot instruction"),
        }
    }
}
impl PartialOrd for RouteChar {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for RouteChar {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.get_order().cmp(&other.get_order())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1_1() {
        let day = Day2;
        let input = "obbvb";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "16");
    }
    #[test]
    fn example_1_2() {
        let day = Day2;
        let input = "roygbv";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "11");
    }
    #[test]
    fn example_1_3() {
        let day = Day2;
        let input = "vbgyor";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "30");
    }
    #[test]
    fn example_1_4() {
        let day = Day2;
        let input = "vvvvvv";
        let res = day.solve_part1(input).unwrap();
        assert_eq!(res, "35");
    }
    #[test]
    fn example_2_1() {
        let day = Day2;
        let input = "rybryb";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "32");
    }
    #[test]
    fn example_2_2() {
        let day = Day2;
        let input = "vrvbvg";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "33");
    }
    #[test]
    fn example_2_3() {
        let day = Day2;
        let input = "groovyyoyo";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "55");
    }
    #[test]
    fn example_2_4() {
        let day = Day2;
        let input = "roygbvroygbvroygbv";
        let res = day.solve_part2(input).unwrap();
        assert_eq!(res, "103");
    }
}
