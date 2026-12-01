fn main() {
	const MIN_POSITION_SIZE: u32 = 10;

	let position_size: u16 = 500;

	let _entry_price: u8 = 100;

	let mut trade_counter = 0;

	trade_counter = trade_counter + 1; // мутация trade_counter

	let entry_price: u8 = 150; // затенение 

	
    println!("{MIN_POSITION_SIZE}, {position_size}, {entry_price}, {trade_counter}");
}
