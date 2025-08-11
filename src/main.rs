// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2025 Jesse Kane

const WITNESSES_2_047: [u64; 1] = [1];
const WITNESSES_1_373_653: [u64; 2] = [2, 3];
const WITNESSES_9_080_191: [u64; 2] = [31, 73];
const WITNESSES_25_326_001: [u64; 3] = [2, 3, 5];
const WITNESSES_3_215_031_751: [u64; 4] = [2, 3, 5, 7];
const WITNESSES_4_759_123_141: [u64; 3] = [2, 7, 61];
const WITNESSES_1_122_004_669_633: [u64; 4] = [2, 13, 23, 1662803];
const WITNESSES_2_152_302_898_747: [u64; 5] = [2, 3, 5, 7, 11];
const WITNESSES_3_474_749_660_383: [u64; 6] = [2, 3, 5, 7, 11, 13];
const WITNESSES_341_550_071_728_321: [u64; 7] = [2, 3, 5, 7, 11, 13, 17];
const WITNESSES_3_825_123_056_546_413_051: [u64; 9] = [2, 3, 5, 7, 11, 13, 17, 19, 23];
const WITNESSES_18_446_744_073_709_551_616: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

const SIEVE_PRIMES: [u64; 58] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97, 101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181, 191, 193, 197, 199, 211, 223, 227, 229, 233, 239, 241, 251, 257, 263, 269, 271];

fn get_witnesses(n: u64) -> &'static[u64] {
    if n < 2_047 {
        return &WITNESSES_2_047[..];
    } else if n < 1_373_653 {
        return &WITNESSES_1_373_653[..];
    } else if n < 9_080_191 {
        return &WITNESSES_9_080_191[..];
    } else if n < 25_326_001 {
        return &WITNESSES_25_326_001[..];
    } else if n < 3_215_031_751 {
        return &WITNESSES_3_215_031_751[..];
    } else if n < 4_759_123_141 {
        return &WITNESSES_4_759_123_141[..];
    } else if n < 1_122_004_669_633 {
        return &WITNESSES_1_122_004_669_633[..];
    } else if n < 2_152_302_898_747 {
        return &WITNESSES_2_152_302_898_747[..];
    } else if n < 3_474_749_660_383 {
        return &WITNESSES_3_474_749_660_383[..];
    } else if n < 341_550_071_728_321 {
        return &WITNESSES_341_550_071_728_321[..];
    } else if n < 3_825_123_056_546_413_051 {
        return &WITNESSES_3_825_123_056_546_413_051[..];
    } else {
        return &WITNESSES_18_446_744_073_709_551_616[..];
    }
}

fn sieve(n: u64) -> bool {
    for prime in SIEVE_PRIMES {
        if ((n % prime) == 0) && (n != prime) {
            // failed to pass the sieve
            return false;
        }
    }
    // passed the sieve
    return true;
}

// run the miller rabin test for one witness and one n
fn miller_rabin(n: u64, witness: u64) -> bool {
    let m = ((n - 1) as f64).log2() as u32;
    let d = (n - 1)/(2_u64.pow(m));
    let mut result = witness;
    for _i in 0..d {
        result *= result;
        result %= n;
    }
    return result == 1;
}

// Deterministic primality test for u64, based on deterministic miller rabin tests
// Should be run AFTER a trial sieve
fn dmr_u64(n: u64) -> bool {
    let witnesses = get_witnesses(n);
    for witness in witnesses {
        if !miller_rabin(n, *witness) {
            return false;
        }
    }
    return true;
}


fn isprime(n: u64) -> bool {
    if !sieve(n) {
        return false;
    } else {
        return dmr_u64(n);
    }
}
fn main() {
    println!("{}",isprime(382938434));

    println!("{}",isprime(3839220));

    println!("{}",isprime(117));

    println!("{}",isprime(33));

    println!("{}",isprime(91));

    println!("{}",isprime(107));

    println!("{}",isprime(38294));

    println!("{}",isprime(38434));

    println!("{}",isprime(382938));
}
