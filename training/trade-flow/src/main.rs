fn main() {
    const MIN_PRICE: f64 = 50_000.0;
    let price: f64 = 42_000.75;
    let size = if price >= MIN_PRICE { 100 } else { 10 };
    println!("size {size}");

    let side: char = 'B';
    let label = match side {
        'B' => "buy",
        'S' => "sell",
        _ => "unknown",
    };

    println!("{}", label);

    let code: u16 = 200;
    let codes = match code {
        200 => "ok",
        400 => "rejected",
        _ => "other",
    };
    println!("{}", codes);

    for i in 1..=5 {
        println!("{} ", i);
    }

    let mut attempts = 0;

    while attempts < 3 {
        attempts += 1;
    }
    println!("attempts {attempts} ");

    let mut number = 0;

    let result = loop {
        number += 1;

        if number % 7 == 0 {
            break number;
        }
    };
    println!("first multiple {result}");

    let notional: u64 = 100;
    const MIN_NOTIONAL: u64 = 100;
    let allowed = notional >= MIN_NOTIONAL;
    println!("allowed {allowed}");

    let mut count = 0;

    for i in 1..=20 {
        if i % 3 == 0 {
            count += 1
        }
    }
    println!("divisible by 3: {count}")
}
