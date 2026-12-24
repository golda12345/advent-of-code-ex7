use crate::cards::{self};
use std::fs::File;
use std::io::{BufRead, BufReader};
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum ParseError {
    #[error("parsed data is invalid")]
    InvalidData,
    #[error("cant read the file")]
    Io(#[from] std::io::Error),
    #[error("parse error")]
    ParseNumError(#[from] std::num::ParseIntError),
}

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

pub(crate) fn parse(file_path: &str) -> Result<Vec<HandBid>, ParseError> {
    let reader = BufReader::new(File::open(file_path)?);

    let mut result: Vec<HandBid> = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let Some((cards_str, bid)) = line.split_once(" ") else {
            return Err(ParseError::InvalidData);
        };

        result.push(HandBid::new(cards_str, bid.parse::<u32>().unwrap()));
    }

    Ok(result)
}
