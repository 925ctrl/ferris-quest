/// Sum of amount × price over every valid "amount price" line.
pub fn receipt_total(note: &str) -> u32 {
    let mut total = 0;
    for line in note.lines() {
        let mut words = line.split_whitespace();
        let amount = words.next().map(|w| w.parse::<u32>());
        let price = words.next().map(|w| w.parse::<u32>());
        if let (Some(Ok(amount)), Some(Ok(price))) = (amount, price) {
            total += amount * price;
        }
    }
    total
}
