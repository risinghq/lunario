//! The iCalendar file (RFC 5545) that a calendar app imports or subscribes to.

use crate::advice::{Language, Reader};
use crate::calendar::Event;
use crate::time::{DateTime, Instant, Year};
use crate::topic::{self, Topic};

/// RFC 5545 folds a line longer than this many bytes.
const LINE_BYTES: usize = 75;

/// The events of some years as the reader's place sees them: those of the chosen
/// topics that are seen there or are only a date. `years` pairs each year with
/// [`calendar::events`](crate::calendar::events) of it.
pub fn render(
    name: &str,
    reader: &Reader,
    topics: &[Topic],
    years: &[(&Year, &[Event])],
) -> String {
    let code = match reader.language {
        Language::Spanish => "ES",
        Language::English => "EN",
    };
    let mut lines = vec![
        "BEGIN:VCALENDAR".to_owned(),
        "VERSION:2.0".to_owned(),
        format!("PRODID:-//risinghq//lunario//{code}"),
        format!("X-WR-CALNAME:{}", escape(name)),
        // How often a subscribed app should ask again.
        "REFRESH-INTERVAL;VALUE=DURATION:P1D".to_owned(),
        "X-PUBLISHED-TTL:P1D".to_owned(),
    ];

    // The file says the same whenever it is made.
    let made = years
        .first()
        .map(|(year, _)| stamp(year, year.start()))
        .unwrap_or_default();
    for &(year, events) in years {
        for event in topic::for_place(events, year, reader.place) {
            let chosen = event
                .phenomenon
                .topic()
                .is_some_and(|topic| topics.contains(&topic));
            if chosen {
                lines.extend(entry(reader, year, &event, &made));
            }
        }
    }
    lines.push("END:VCALENDAR".to_owned());

    lines
        .iter()
        .map(|line| format!("{}\r\n", fold(line)))
        .collect()
}

/// The lines of one event, or none when the place misses it.
fn entry(reader: &Reader, year: &Year, event: &Event, made: &str) -> Vec<String> {
    let sighting = event.seen_from(reader.place, year.clock());
    let when = if event.phenomenon.is_date_only() {
        let date = (reader.local)(event.instant);
        vec![format!("DTSTART;VALUE=DATE:{}", day(date))]
    } else if let Some(sighting) = &sighting {
        vec![
            format!("DTSTART:{}", stamp(year, sighting.span.start)),
            format!("DTEND:{}", stamp(year, sighting.span.end)),
        ]
    } else {
        return Vec::new();
    };
    let summary = reader.language.title(event, year);
    let description = reader.advice(event, sighting.as_ref(), year.clock());

    let mut lines = vec![
        "BEGIN:VEVENT".to_owned(),
        format!("UID:{}@lunario.rising.sh", event.id(year)),
        format!("DTSTAMP:{made}"),
    ];
    lines.extend(when);
    lines.extend([
        format!("SUMMARY:{}", escape(&summary)),
        format!("DESCRIPTION:{}", escape(&description)),
        // The event leaves the reader's time free.
        "TRANSP:TRANSPARENT".to_owned(),
        "END:VEVENT".to_owned(),
    ]);
    lines
}

/// An instant in UTC, as `20270206T155927Z`.
fn stamp(year: &Year, instant: Instant) -> String {
    let at = year.clock().date_time(instant.plus(0.5));

    format!(
        "{}T{:02}{:02}{:02}Z",
        day(at),
        at.hour,
        at.minute,
        at.second as u32
    )
}

fn day(at: DateTime) -> String {
    format!("{:04}{:02}{:02}", at.year, at.month, at.day)
}

/// The characters that separate values in the format are written with a
/// backslash.
fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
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
