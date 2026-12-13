use std::path::PathBuf;
use std::time::Instant;

/// Runs a closure, prints its elapsed time, and returns its result.
/// Mirrors the `@timeit` decorator in `util/utils.py`.
pub fn timeit<F, T>(label: &str, f: F) -> T
where
    F: FnOnce() -> T,
{
    let start = Instant::now();
    let result = f();
    let elapsed = start.elapsed();
    println!("{label} took {:.6}s", elapsed.as_secs_f64());
    result
}

/// Resolves a file inside the repo's shared `problem_data/` directory.
pub fn problem_data_path(filename: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("problem_data")
        .join(filename)
}
