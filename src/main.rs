mod cards;
mod parse_input;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let mut hands_bids = parse_input::parse("input.txt")?;

    hands_bids.sort();
    let score = hands_bids.iter().enumerate().fold(0, |acc, (i, hand_bid)| {
        acc + ((i as u32 + 1) * hand_bid.bid)
    });

    dbg!(score);

    Ok(())
}
