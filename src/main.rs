use std::{
    cmp::Reverse,
    io::{self, BufRead},
};

use clap::Parser;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use crate::matcher::fuzzy;

mod matcher;

#[derive(Parser)]
struct Args {
    /// Search query
    query: String,

    /// Number of results
    #[arg(short, long, default_value_t = 10)]
    limit: usize,
}

fn main() {
    let args = Args::parse();
    let stdin = io::stdin();
    let lines: Vec<String> = stdin.lock().lines().map_while(Result::ok).collect();

    let mut results: Vec<(i32, &String)> = lines
        .par_iter()
        .filter_map(|line| fuzzy::score(&args.query, line).map(|s| (s, line)))
        .collect();

    results.sort_by_key(|(score, _)| Reverse(*score));

    for (_, line) in results.into_iter().take(args.limit) {
        println!("{line}");
    }
}
