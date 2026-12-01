fn main() {
    const MIN_POSITION_SIZE: u32 = 10;
	const MAX_TRADES: u32 = 100;

    let position_size: u16 = 500;

    let mut trade_counter = 0;
	let entry_price: u8 = 100;
	let mut cancelled_trade_counert = 0;

	if cancelled_trade_counert <= MAX_TRADES {
		trade_counter += 1;
		cancelled_trade_counert += 1;
		println!("Количество отменненых сделок {cancelled_trade_counert}, Старая цена {entry_price}, Всего сделок {trade_counter}")
	}

	if cancelled_trade_counert <= MAX_TRADES {
		trade_counter += 1;
		cancelled_trade_counert += 1;
		let entry_price = entry_price + 50;
		println!("Количество отменненых сделок {cancelled_trade_counert}, Новая цена {entry_price}, Всего сделок {trade_counter}")
	}	

    println!("Минимальный размер позиции {MIN_POSITION_SIZE}, Размер позициии {position_size}");
}
