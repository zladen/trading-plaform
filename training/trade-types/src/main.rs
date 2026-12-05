fn main() {
    let symbol: &str = "BTC/USDT";
    let owned_symbol = String::from("ETH/USDT");
    println!("{symbol} / {owned_symbol}");

    let price: f64 = 42_000.75;
    let whole_price = price as u64;
    let quantity: u32 = 3;
    println!("price: {price} -> {whole_price}, qty: {quantity}");

    let notional = whole_price * quantity as u64;
    let fee = notional * 10 / 10_000;
    println!("notional {notional}, fee {fee}");

    let net_pnl: i64 = -250;
    const MIN_NOTIONAL: u64 = 100;

    let profitable = net_pnl > 0;
    let large_enough = notional >= MIN_NOTIONAL;
    println!("pnl {net_pnl}, profitable {profitable} large enough {large_enough}");

    let summary = symbol;
    let summary = summary.len();
    println!("symbol len {summary}");
}
