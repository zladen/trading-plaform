fn main() {
    let symbol = String::from("btcusdt");
    let symbol = pass_through(symbol);
    println!("returned {symbol}");
    print_symbol(symbol);
    // println!("after move {symbol}");

    let quantity = 3;
    print_quantity(quantity);
    println!("quantity again {quantity}");
}

fn print_symbol(symbol: String) {
    println!("printing {symbol}");
}

fn pass_through(symbol: String) -> String {
    println!("processing {symbol}");
    symbol // возвращение владения вызывающей
}

fn print_quantity(quantity: u64) {
    println!("quantity {quantity}")
}
