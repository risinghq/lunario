//! An iCalendar file (RFC 5545), which phones and web calendars import.

use lunario::calendar::{Event, Phenomenon};
use lunario::{Instant, Span, Year, peru, spanish};

use crate::when::iso;

/// RFC 5545 folds a line longer than this many bytes.
const LINE_BYTES: usize = 75;

pub fn render(year: &Year, events: &[Event]) -> String {
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        "PRODID:-//risinghq//lunario//ES".to_owned(),
        format!("X-WR-CALNAME:Calendario astronómico {}", year.number()),
    ];
    lines.extend(events.iter().flat_map(|event| entry(year, event)));
    lines.push("END:VCALENDAR".to_owned());

    lines
        .iter()
        .map(|line| format!("{}\r\n", fold(line)))
        .collect()
}

fn entry(year: &Year, event: &Event) -> Vec<String> {
    let stamp = |instant| iso(year, instant).replace(['-', ':'], "");
    let summary = spanish::describe(event, year);
    let peak = stamp(event.instant);
    let mut lines = vec![
        "BEGIN:VEVENT".to_owned(),
        // The day and the words tell every event of a calendar apart, and stay
        // the same when a later version moves it by seconds.
        format!("UID:{}-{}@lunario", &peak[..8], slug(&summary)),
        // The file says the same whenever it is made.
        format!("DTSTAMP:{}", stamp(year.start())),
    ];

    match span(year, event) {
        Some(Span { start, end }) => {
            lines.push(format!("DTSTART:{}", stamp(start)));
            lines.push(format!("DTEND:{}", stamp(end)));
        }
        None => lines.push(format!("DTSTART:{peak}")),
    }
    lines.push(format!("SUMMARY:{summary}"));
    if span(year, event).is_some() {
        lines.push(format!("DESCRIPTION:{}", maximum(year, event.instant)));
    }
    // The event leaves the reader's time free.
    lines.push("TRANSP:TRANSPARENT".to_owned());
    lines.push("END:VEVENT".to_owned());
    lines
}

/// How long to show an event that is not a single moment: an eclipse or an
/// occultation from its first contact on the Earth to its last, and a shower on
/// its best night in Lima.
fn span(year: &Year, event: &Event) -> Option<Span> {
    match event.phenomenon {
        Phenomenon::SolarEclipse(eclipse) => Some(eclipse.penumbra.touching),
        Phenomenon::LunarEclipse(eclipse) => Some(eclipse.penumbra.touching),
        Phenomenon::Occultation(occultation) => Some(occultation.span),
        Phenomenon::MeteorShower(peak) => peak.night(peru::LIMA.place, year.clock()),
        _ => None,
    }
}

fn maximum(year: &Year, instant: Instant) -> String {
    let at = crate::when::to_minute(year, crate::when::in_peru(instant));
    format!(
        "Máximo: {} de {}\\, {:02}:{:02} (hora del Perú).",
        at.day,
        spanish::MONTHS[at.month as usize - 1],
        at.hour,
        at.minute
    )
}

/// Letters and digits, with everything else as a hyphen.
fn slug(text: &str) -> String {
    let plain = text.to_lowercase();
    let words = plain
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty());

    words.collect::<Vec<_>>().join("-")
}

/// Break a long line as the format asks: a line end and a space, never inside a
/// character.
fn fold(line: &str) -> String {
    let mut folded = String::new();
    let mut bytes = 0;

    for character in line.chars() {
        if bytes + character.len_utf8() > LINE_BYTES {
            folded.push_str("\r\n ");
            bytes = 1;
        }
        folded.push(character);
        bytes += character.len_utf8();
    }
    folded
}
