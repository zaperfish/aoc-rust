use std::{fmt::Display, time::Duration};
aoc_rust::solution!(2015, 3);

fn part_one(_input: &str) -> Option<impl Display> {
    debug!("Debug grid");
    std::thread::sleep(Duration::from_millis(50));
    Some(1u64)
}

fn part_two(_input: &str) -> Option<impl Display> {
    None::<u64>
}
