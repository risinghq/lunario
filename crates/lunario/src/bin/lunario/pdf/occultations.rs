//! The occultations of the year, and the hours of those that Peru sees.

use lunario::calendar::{Event, Phenomenon};
use lunario::occultations::{Contact, Occultation};
use lunario::{Instant, Year, peru, spanish};
use serde_json::{Value, json};

use super::data::{day, day_in_words, minute, minute_in_peru};
use crate::when::in_peru;

pub fn section(year: &Year, events: &[Event]) -> Value {
    let occultations: Vec<_> = events
        .iter()
        .filter_map(|event| match &event.phenomenon {
            Phenomenon::Occultation(occultation) => Some(occultation),
            _ => None,
        })
        .collect();
    let rows: Vec<_> = occultations
        .iter()
        .map(|occultation| {
            [
                day(year, occultation.maximum),
                minute(year, occultation.maximum),
                spanish::object_name(occultation.object).to_owned(),
                spanish::visibility(peru::sees_occultation(occultation, year.clock())).to_owned(),
            ]
        })
        .collect();
    let seen: Vec<_> = occultations
        .iter()
        .filter_map(|occultation| seen_from_peru(year, occultation))
        .collect();

    json!({ "rows": rows, "seen": seen })
}

/// The contacts in each city that sees one of them, in Peru time.
fn seen_from_peru(year: &Year, occultation: &Occultation) -> Option<Value> {
    let views: Vec<_> = peru::CITIES
        .iter()
        .filter_map(|city| {
            let view = occultation.seen_from(city.place, year.clock())?;
            view.is_visible().then_some((city.name, view))
        })
        .collect();
    let start = views.first()?.1.disappearance.instant;
    let rows: Vec<_> = views
        .iter()
        .map(|(name, view)| {
            let [disappearance, reappearance] = view.contacts();
            [
                (*name).to_owned(),
                cell(year, &disappearance, start),
                cell(year, &reappearance, start),
            ]
        })
        .collect();

    Some(json!({
        "object": spanish::object_name(occultation.object),
        "day": day_in_words(year, in_peru(start)),
        "rows": rows,
    }))
}

/// `23:34, a 18° de altura`, or why the contact is not seen.
fn cell(year: &Year, contact: &Contact, start: Instant) -> String {
    if !contact.is_up() {
        return "Bajo el horizonte".to_owned();
    }
    let hour = minute_in_peru(year, contact.instant, start);
    if contact.is_by_day() {
        return format!("{hour}, de día");
    }
    let altitude = contact.altitude.to_degrees().max(0.0);
    format!("{hour}, a {altitude:.0}° de altura")
}
