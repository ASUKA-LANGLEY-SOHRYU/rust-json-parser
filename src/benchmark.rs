use std::{
    error::Error,
    hint::black_box,
    io::{self, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use jsonparser::JsonParser;
use sysinfo::{ProcessesToUpdate, System, get_current_pid};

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

    // Measure throughput without a sampler running, so memory measurement
    // cannot affect these timings.
    let mut iteration_times = Vec::with_capacity(iterations);
    let mut progress_reported_at = Instant::now();
    for index in 0..iterations {
        let start = Instant::now();
        black_box(JsonParser::from_file(path)?.parse()?);
        iteration_times.push(start.elapsed());
        report_progress("Speed", index + 1, iterations, &mut progress_reported_at)?;
    }

    let total_elapsed: Duration = iteration_times.iter().copied().sum();
    let min_time = *iteration_times
        .iter()
        .min()
        .expect("at least one iteration");
    let max_time = *iteration_times
        .iter()
        .max()
        .expect("at least one iteration");
    let average_time = total_elapsed / u32::try_from(iterations)?;

    // Run a separate pass for memory. Each iteration records an estimated
    // sampled peak RSS; short-lived peaks between samples may be missed.
    let pid = get_current_pid()?;
    let mut system = System::new()?;
    system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
    let initial_rss = system.process(pid).map_or(0, |process| process.memory());
    let iteration_peaks = Arc::new(
        (0..iterations)
            .map(|_| AtomicU64::new(initial_rss))
            .collect::<Vec<_>>(),
    );
    let active_iteration = Arc::new(AtomicUsize::new(0));
    let sampling = Arc::new(AtomicBool::new(true));
    let sampler_peaks = Arc::clone(&iteration_peaks);
    let sampler_iteration = Arc::clone(&active_iteration);
    let sampler_sampling = Arc::clone(&sampling);
    let sampler = thread::spawn(move || {
        while sampler_sampling.load(Ordering::Relaxed) {
            let active = sampler_iteration.load(Ordering::Acquire);
            if active != 0 {
                system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
                if let Some(process) = system.process(pid)
                    && sampler_iteration.load(Ordering::Acquire) == active
                {
                    sampler_peaks[active - 1].fetch_max(process.memory(), Ordering::Relaxed);
                }
            }
            thread::sleep(Duration::from_millis(10));
        }
    });

    let memory_result = (|| -> Result<(), Box<dyn Error>> {
        let mut progress_reported_at = Instant::now();
        for index in 0..iterations {
            active_iteration.store(index + 1, Ordering::Release);
            let result = JsonParser::from_file(path)?.parse()?;
            black_box(result);
            active_iteration.store(0, Ordering::Release);
            report_progress("Memory", index + 1, iterations, &mut progress_reported_at)?;
        }
        Ok(())
    })();

    active_iteration.store(0, Ordering::Release);
    sampling.store(false, Ordering::Relaxed);
    sampler
        .join()
        .map_err(|_| io::Error::other("memory sampler thread panicked"))?;
    memory_result?;

    let file_size = std::fs::metadata(path)?.len();
    let total_bytes = file_size * iterations as u64;
    let memory_values: Vec<u64> = iteration_peaks
        .iter()
        .map(|peak| peak.load(Ordering::Relaxed))
        .collect();
    let min_memory = *memory_values.iter().min().expect("at least one iteration");
    let max_memory = *memory_values.iter().max().expect("at least one iteration");
    let average_memory =
        memory_values.iter().map(|&value| value as f64).sum::<f64>() / iterations as f64;

    println!("JSON parser benchmark");
    println!("Input: {path} ({file_size} bytes)");
    println!("Iterations: {iterations}");
    println!("File read + parse timings (memory sampling disabled):");
    println!("  Total: {total_elapsed:.3?}");
    println!("  Minimum: {min_time:.3?}");
    println!("  Maximum: {max_time:.3?}");
    println!("  Average: {average_time:.3?} per iteration");
    println!(
        "  Throughput: {:.2} MiB/s",
        total_bytes as f64 / total_elapsed.as_secs_f64() / 1_048_576.0
    );
    println!("Sampled peak process memory (RSS), separate pass:");
    println!("  Minimum: {:.2} MiB", min_memory as f64 / 1_048_576.0);
    println!("  Maximum: {:.2} MiB", max_memory as f64 / 1_048_576.0);
    println!("  Average: {:.2} MiB", average_memory / 1_048_576.0);

    Ok(())
}

fn report_progress(
    phase: &str,
    completed: usize,
    total: usize,
    last_reported_at: &mut Instant,
) -> io::Result<()> {
    if last_reported_at.elapsed() >= Duration::from_millis(250) || completed == total {
        print!("\r{phase} pass: {completed}/{total} iterations");
        io::stdout().flush()?;
        *last_reported_at = Instant::now();
        if completed == total {
            println!();
        }
    }

    Ok(())
}
