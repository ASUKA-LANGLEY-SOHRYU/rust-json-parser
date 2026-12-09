use std::{
    error::Error,
    hint::black_box,
    io::{self, Write},
    time::{Duration, Instant},
};

use jsonparser::JsonParser;

/// Benchmarks reading and parsing a file.
///
/// `JsonParser::from_file` is called on every iteration, so each measurement
/// includes reading the file as well as parsing it. Pass the input path and
/// iteration count.
pub fn run(path: &str, iterations: usize) -> Result<(), Box<dyn Error>> {
    if iterations == 0 {
        return Err("iteration count must be greater than zero".into());
    }

    black_box(JsonParser::from_file(path)?.parse()?);

    let start = Instant::now();
    let mut last_report = start;
    let mut last_reported_iteration = 0;
    for completed in 1..=iterations {
        black_box(JsonParser::from_file(path)?.parse()?);

        let now = Instant::now();
        if now.duration_since(last_report) >= Duration::from_millis(250)
            || completed == iterations
        {
            let interval_iterations = completed - last_reported_iteration;
            let interval_seconds = now.duration_since(last_report).as_secs_f64();
            let speed = interval_iterations as f64 / interval_seconds;
            print!(
                "\rProgress: {completed}/{iterations} iterations | {speed:.1} iterations/s"
            );
            io::stdout().flush()?;
            last_report = now;
            last_reported_iteration = completed;
        }
    }
    println!();
    let elapsed = start.elapsed();

    let iteration_count = u32::try_from(iterations)?;
    let file_size = std::fs::metadata(path)?.len();
    let total_bytes = file_size * iterations as u64;

    println!("JSON parser benchmark");
    println!("Input: {path} ({file_size} bytes)");
    println!("Iterations: {iterations}");
    println!("File read + parse (from_file on every iteration):");
    println!("  Total: {elapsed:.3?}");
    println!("  Average: {:.3?} per iteration", elapsed / iteration_count);
    println!(
        "  Throughput: {:.2} MiB/s",
        total_bytes as f64 / elapsed.as_secs_f64() / 1_048_576.0
    );

    Ok(())
}
