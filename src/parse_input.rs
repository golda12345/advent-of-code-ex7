use crate::cards::{self};
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct HandBid {
    pub(crate) hand: cards::Hand,
    pub(crate) bid: u32,
}

impl HandBid {
    fn new(cards_str: &str, bid: u32) -> Self {
        Self {
            hand: cards::Hand::new(cards_str),
            bid,
        }
    }
}

pub(crate) fn parse(file_path: &str) -> Result<Vec<HandBid>, Box<dyn Error>> {
    let reader = BufReader::new(File::open(file_path)?);

    let mut result: Vec<HandBid> = Vec::new();
    for l in reader.lines() {
        let line = l?;
        let Some((cards_str, bid)) = line.split_once(" ") else {
            return Err("bad data".into());
        };

        result.push(HandBid::new(cards_str, bid.parse::<u32>().unwrap()));
    }

    Ok(result)
}
