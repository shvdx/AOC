use lib_core::Day;

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;

pub fn run_input(day: usize) {
    println!("=== Running DAY {:02} ===", day);

    let file = format!("lib-2026/inputs/day{:02}.txt", day);
    match day {
        1 => day01::Day01::run(&file),
        2 => day02::Day02::run(&file),
        3 => day03::Day03::run(&file),
        4 => day04::Day04::run(&file),
        5 => day05::Day05::run(&file),
        _ => println!("unknown day"),
    };
}

pub fn save_input(text: String, day: usize) {
    std::fs::create_dir_all("lib-2026/inputs").expect("Failed to create inputs folder");
    std::fs::write(&format!("lib-2026/inputs/day{:02}.txt", day), text.trim())
        .expect("Failed to save input file");
    println!("Input for day {} saved.", day);
}
