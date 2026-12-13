use std::hint::black_box;
use std::time::Instant;

use project_euler::solutions::{
    pe0001, pe0002, pe0003, pe0004, pe0005, pe0006, pe0007, pe0008, pe0009, pe0010,
};

fn bench<T>(name: &str, iters: u32, mut f: impl FnMut() -> T) {
    // Warm-up run
    black_box(f());

    let start = Instant::now();
    for _ in 0..iters {
        black_box(f());
    }
    let avg_us = start.elapsed().as_secs_f64() * 1_000_000.0 / f64::from(iters);
    println!("{name:<8} {avg_us:>10.2} us  (avg of {iters} runs)");
}

fn main() {
    let pe8_series = pe0008::load_series();

    bench("PE0001", 10_000, || pe0001::solve(black_box(1000)));
    bench("PE0002", 10_000, || pe0002::solve(black_box(4_000_000)));
    bench("PE0003", 1_000, || {
        pe0003::solve(black_box(600_851_475_143))
    });
    bench("PE0004", 100, || pe0004::solve(black_box(3)));
    bench("PE0005", 10_000, || pe0005::solve(black_box(20)));
    bench("PE0006", 100_000, || pe0006::solve(black_box(100)));
    bench("PE0007", 200, || pe0007::solve(black_box(10_001)));
    bench("PE0008", 10_000, || {
        pe0008::solve(black_box(&pe8_series), black_box(13))
    });
    bench("PE0009", 1_000, || pe0009::solve(black_box(1000)));
    bench("PE0010", 50, || pe0010::solve(black_box(2_000_000)));
}
