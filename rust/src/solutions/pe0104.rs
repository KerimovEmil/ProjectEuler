fn is_1_to_9_pandigital(mut n: u64) -> bool {
    if !n.is_multiple_of(9) || !(123_456_789..=987_654_321).contains(&n) {
        return false;
    }
    let mut mask = 0u16;
    while n > 0 {
        let d = (n % 10) as u16;
        if d == 0 {
            return false;
        }
        mask |= 1 << d;
        n /= 10;
    }
    mask == 0b11_1111_1110
}

fn get_leading_nine_digits(k: u64, log10_phi: f64, log10_sqrt5: f64) -> u64 {
    let t = (k as f64) * log10_phi - log10_sqrt5;
    let frac = t - t.floor();
    10.0_f64.powf(frac + 8.0) as u64
}

pub fn solve() -> u64 {
    let sqrt5 = 5.0_f64.sqrt();
    let phi = (sqrt5 + 1.0) / 2.0;
    let log10_phi = phi.log10();
    let log10_sqrt5 = sqrt5.log10();

    let mut a: u64 = 1;
    let mut b: u64 = 1;
    let mut k: u64 = 2;
    const MOD: u64 = 1_000_000_000;

    loop {
        k += 1;
        let next = (a + b) % MOD;
        a = b;
        b = next;
        if is_1_to_9_pandigital(b) {
            let lead = get_leading_nine_digits(k, log10_phi, log10_sqrt5);
            if is_1_to_9_pandigital(lead) {
                return k;
            }
        }
    }
}

pub fn solve_default() -> String {
    solve().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_first_nine_digits() {
        let sqrt5 = 5.0_f64.sqrt();
        let phi = (sqrt5 + 1.0) / 2.0;
        let lead = get_leading_nine_digits(2749, phi.log10(), sqrt5.log10());
        assert_eq!(143_726_895, lead);
        assert!(is_1_to_9_pandigital(lead));
    }

    #[test]
    fn test_solution() {
        assert_eq!("329468", solve_default());
    }
}
