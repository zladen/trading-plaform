fn main() {
    let quantity: u64 = 3;
    let entry_price: u64 = 4_200_000;

    print_report(entry_price, 4_300_000, quantity);
    print_report(entry_price, 4_200_000, quantity);
    print_report(entry_price, 4_100_000, quantity);
}

const FEE_BPS: u64 = 10;

fn print_report(entry_price_cents: u64, exit_price_cents: u64, quantity: u64) {
    let entry_notional = notional_cents(entry_price_cents, quantity);
    let entry_fee = fee_cents(entry_notional, FEE_BPS);
    let entry_total = total_cents(entry_notional, entry_fee);
    println!("entry fee {entry_fee}, total {entry_total}");

    let exit_notional = notional_cents(exit_price_cents, quantity);
    let exit_fee = fee_cents(exit_notional, FEE_BPS);
    let exit_total = total_cents(exit_notional, exit_fee);
    println!("exit fee {exit_fee}, total {exit_total}");

    let net = net_pnl_cents(exit_total, entry_total);
    let class = classify(net);
    println!("net {net}, Class {class}");

    let bps = fee_bps_for(entry_notional);
    println!("bps {bps}")
}

// стоимость позиции
fn notional_cents(price_cents: u64, quantity: u64) -> u64 {
    price_cents * quantity
}

//  комиссия
fn fee_cents(notional_cents: u64, fee_bps: u64) -> u64 {
    (notional_cents * fee_bps) / 10_000
}

//  Итоговая стоимость с комиссией
fn total_cents(notional_cents: u64, fee_cents: u64) -> u64 {
    notional_cents + fee_cents
}

// Разница между суммой выхода и входа в сделку
fn net_pnl_cents(exit_total: u64, entry_total: u64) -> i64 {
    if exit_total >= entry_total {
        (exit_total - entry_total) as i64
    } else {
        -((entry_total - exit_total) as i64)
    }
}

fn classify(net: i64) -> char {
    match net {
        n if n > 0 => 'P',
        n if n < 0 => 'L',
        _ => 'F',
    }
}

fn fee_bps_for(notional_cents: u64) -> u64 {
    if notional_cents >= 1_000_000 { 8 } else { 10 }
}
