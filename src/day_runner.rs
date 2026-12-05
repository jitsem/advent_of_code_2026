use crate::common::day::Day;
use std::error::Error;
use std::time::{Duration, Instant};

pub struct DayRun<'a> {
    instance: &'a dyn Day,
    input: String,
    solution: Option<(String, String)>,
}

impl<'a> DayRun<'a> {
    pub fn new(instance: &'a dyn Day, input: String, solution: Option<(String, String)>) -> Self {
        Self {
            instance,
            input,
            solution,
        }
    }
}

pub struct DayResult {
    name: String,
    description: String,
    part_1: String,
    part_2: String,
    duration: Duration,
    solutions: Option<(SolutionComparison, SolutionComparison)>,
}

pub struct SolutionComparison {
    ok: bool,
    solution: String,
}

pub struct DayRunner;

impl DayRunner {
    pub fn run_set(days_to_run: &[DayRun]) -> Result<(), Box<dyn Error>> {
        let mut results: Vec<DayResult> = Vec::with_capacity(days_to_run.len());
        for day_to_run in days_to_run.iter() {
            let name = day_to_run.instance.get_name();
            let description = day_to_run.instance.get_description();
            Self::pretty_print_name_description(name, description);
            let now = Instant::now();
            let part_1 = day_to_run.instance.solve_part1(&day_to_run.input)?;
            let part_2 = day_to_run.instance.solve_part2(&day_to_run.input)?;
            let duration = now.elapsed();
            let solutions = day_to_run.solution.as_ref().map(|(s1, s2)| {
                (
                    SolutionComparison {
                        ok: *s1 == part_1,
                        solution: s1.clone(),
                    },
                    SolutionComparison {
                        ok: *s2 == part_2,
                        solution: s2.clone(),
                    },
                )
            });
            let res = DayResult {
                name: name.into(),
                description: description.into(),
                part_1,
                part_2,
                duration,
                solutions,
            };
            Self::pretty_print_day_result(&res);
            results.push(res);
        }
        Self::pretty_print_slice_of_day_result(results.as_slice());
        Ok(())
    }

    fn pretty_print_slice_of_day_result(results: &[DayResult]) {
        println!("Executed following days:");
        for result in results {
            println!("\t{} - {}", result.name, result.description)
        }
        let total_time: u128 = results.iter().map(|r| r.duration.as_micros()).sum();
        println!("Total took {:.3}ms!", total_time as f64 / 1000f64)
    }

    fn pretty_print_name_description(name: &str, description: &str) {
        println!("-----------------------------------------");
        println!("{} - {}", name, description);
        println!("-----------------------------------------");
    }

    fn pretty_print_day_result(result: &DayResult) {
        print!("Part 1: {}", result.part_1);
        if let Some(solution) = &result.solutions {
            let ok = if solution.0.ok { "ok" } else { "FAILED" };
            print!(" --- expected: {} ... {}", solution.0.solution, ok)
        } else {
            print!(" (no solution to check)")
        }
        println!();
        print!("Part 2: {}", result.part_2);
        if let Some(solution) = &result.solutions {
            let ok = if solution.1.ok { "ok" } else { "FAILED" };
            print!(" --- expected: {} ... {}", solution.1.solution, ok)
        } else {
            print!(" (no solution to check)")
        }
        println!();
        println!(
            "Took: {:.3}ms",
            result.duration.as_micros() as f64 / 1000f64
        );
        println!("=========================================");
    }
}
