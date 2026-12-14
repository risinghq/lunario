//! The calendar of the year as Lima sees it, in Spanish and in full.

use lunario::advice::{Language, Reader};
use lunario::calendar::Event;
use lunario::topic::Topic;
use lunario::{Year, ical, peru};

use crate::when::{in_peru, to_minute};

pub fn render(year: &Year, events: &[Event]) -> String {
    let local = |instant| to_minute(year, in_peru(instant));
    let reader = Reader {
        place: peru::LIMA.place,
        name: peru::LIMA.name,
        language: Language::Spanish,
        local: &local,
    };
    let name = format!("lunario · {}", peru::LIMA.name);

    ical::render(&name, &reader, &Topic::ALL, &[(year, events)])
}
