use core::fmt;

use defmt::Format;
use heapless::{String, Vec};

pub const MAX_ITEMS: usize = 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RssFeed {
    pub title: String<128>,
    pub link: String<256>,
    pub language: String<16>,
    pub items: Vec<RssItem, MAX_ITEMS>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PubDate {
    year: u16,
    month: u8,
    day: u8,
}

impl PubDate {
    pub const fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        let max_day = match month {
            2 if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            _ => return None,
        };

        if year == 0 || year > 9999 || day == 0 || day > max_day {
            return None;
        }

        Some(Self { year, month, day })
    }

    pub fn as_text(&self) -> String<10> {
        let mut text = String::new();
        for byte in [
            b'0' + (self.year / 1000) as u8,
            b'0' + (self.year / 100 % 10) as u8,
            b'0' + (self.year / 10 % 10) as u8,
            b'0' + (self.year % 10) as u8,
            b'/',
            b'0' + self.month / 10,
            b'0' + self.month % 10,
            b'/',
            b'0' + self.day / 10,
            b'0' + self.day % 10,
        ] {
            let _ = text.push(byte as char);
        }

        text
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RssItem {
    pub title: String<128>,
    pub link: String<256>,
    pub description: String<256>,
    pub author: String<128>,
    pub pub_date: Option<PubDate>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Format)]
pub enum ParseError {
    Malformed,
    TooLong,
    XmlError,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Malformed => write!(f, "malformed RSS feed"),
            ParseError::TooLong => write!(f, "field too long"),
            ParseError::XmlError => write!(f, "XML parse error"),
        }
    }
}
