use crate::common::day::*;
use crate::days::day1::*;
use crate::days::day2::*;
use crate::days::day3::*;
use clap::Parser;
use clap::ValueEnum;
use day_runner::{DayRun, DayRunner};
use std::error::Error;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

mod common;
mod day_runner;
mod days;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The day to run, if not present all days are ran
    #[arg(value_enum)]
    day: Option<DayArg>,

    /// Sets a custom input folder location
    #[arg(short, long, value_name = "FILE")]
    input_folder: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
#[repr(usize)]
enum DayArg {
    Day1 = 0,
    Day2 = 1,
    Day3 = 2,
    Day4 = 3,
    Day5 = 4,
    Day6 = 5,
    Day7 = 6,
    Day8 = 7,
    Day9 = 8,
    Day10 = 9,
    Day11 = 10,
    Day12 = 11,
}

struct DayFactory {
    days: [Option<Box<dyn Day>>; 12],
}
impl DayFactory {
    fn new() -> Self {
        let mut days: [Option<Box<dyn Day>>; 12] = [const { None }; 12];
        days[0] = Some(Box::new(Day1));
        days[1] = Some(Box::new(Day2));
        days[2] = Some(Box::new(Day3));
        DayFactory { days }
    }
    fn get_day_instance(&self, day_arg: DayArg) -> &Option<Box<dyn Day>> {
        &self.days[(day_arg as isize) as usize]
    }
    fn get_all_day_instances(&self) -> &[Option<Box<dyn Day>>] {
        self.days.as_slice()
    }
}

fn load_input(path: &Path, file_name: &str) -> Result<String, Box<dyn Error>> {
    let mut buff = path.to_path_buf();
    buff.push(file_name);
    let content = fs::read_to_string(buff)?;
    Ok(content.replace("\r\n", "\n")) //Assume linux
}

fn load_solution(path: &Path, file_name: &str) -> Result<(String, String), Box<dyn Error>> {
    let mut buff = path.to_path_buf();
    buff.push(file_name);
    let content = fs::read_to_string(buff)?;
    content
        .split_once(' ')
        .map(|o| (o.0.trim().to_string(), o.1.trim().to_string()))
        .ok_or("Wrong solution format".into())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let root_input_path = args.input_folder.unwrap_or(PathBuf::from("input"));
    let instance_fac = DayFactory::new();
    let days_instances = match args.day {
        Some(day) => {
            let day = instance_fac.get_day_instance(day);
            vec![&**(day.as_ref().expect("Day {day} is not yet implemented"))]
        }
        None => instance_fac
            .get_all_day_instances()
            .iter()
            .filter_map(|op| op.as_ref())
            .map(|b| &**b)
            .collect::<Vec<&dyn Day>>(),
    };
    let days_to_run = days_instances
        .iter()
        .map(|di| {
            let input_file_name = format!("{0}.input", di.get_file_key());
            let solution_file_name = format!("{0}.solution", di.get_file_key());
            let input = load_input(&root_input_path, &input_file_name)?;
            let solution = load_solution(&root_input_path, &solution_file_name).ok();
            Ok(DayRun::new(*di, input, solution))
        })
        .collect::<Result<Vec<_>, Box<dyn Error>>>()?;
    let DayRunner = DayRunner;
    let run_result = DayRunner::run_set(&days_to_run);
    match run_result {
        Ok(_) => {
            println!("Advented succesfully!");
            Ok(())
        }
        Err(e) => {
            eprintln!("Failed during advent!");
            Err(e)
        }
    }
}
