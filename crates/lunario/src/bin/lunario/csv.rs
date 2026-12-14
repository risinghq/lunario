//! One row per event, for a spreadsheet.

use std::fmt::Write;

use lunario::calendar::Event;
use lunario::{DateTime, Year, spanish};

use crate::when::{in_peru, iso_date, to_minute};

/// Excel reads a CSV file as UTF-8 only when it starts with this mark.
const BYTE_ORDER_MARK: char = '\u{feff}';

pub fn render(year: &Year, events: &[Event]) -> String {
    let mut text = format!("{BYTE_ORDER_MARK}fecha_ut,hora_ut,fecha_peru,hora_peru,fenomeno\r\n");

    for event in events {
        let universal = date_and_hour(to_minute(year, event.instant));
        let local = date_and_hour(to_minute(year, in_peru(event.instant)));
        let phenomenon = spanish::describe(event, year);
        // No description has a comma or a quote.
        write!(text, "{universal},{local},{phenomenon}\r\n").expect("a String takes any write");
    }
    text
}

fn date_and_hour(at: DateTime) -> String {
    format!("{},{:02}:{:02}", iso_date(at), at.hour, at.minute)
}
