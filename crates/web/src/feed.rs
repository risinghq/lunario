//! The calendar a reader subscribes to.

use js_sys::Function;
use lunario::advice::{Language, Reader};
use lunario::topic::Topic;
use lunario::{Instant, ical};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::{CLOCK, Calendar, milliseconds, place};

/// Where a feed is read from, and what it holds.
#[wasm_bindgen(getter_with_clone)]
pub struct Selection {
    pub latitude: f64,
    pub longitude: f64,
    pub city: String,
    /// `en`, and Spanish for anything else.
    pub language: String,
    /// The slugs of the topics, separated by commas. None means the highlights.
    pub topics: String,
}

#[wasm_bindgen]
impl Selection {
    #[wasm_bindgen(constructor)]
    pub fn new(
        latitude: f64,
        longitude: f64,
        city: String,
        language: String,
        topics: String,
    ) -> Self {
        Self {
            latitude,
            longitude,
            city,
            language,
            topics,
        }
    }
}

/// Every topic a reader can subscribe to, as JSON, in the order they are
/// offered. A highlighted one is in a feed that names no topics.
#[wasm_bindgen]
pub fn topics() -> String {
    let topics: Vec<_> = Topic::ALL
        .into_iter()
        .map(|topic| {
            serde_json::json!({
                "slug": topic.slug(),
                "highlighted": Topic::HIGHLIGHTS.contains(&topic),
            })
        })
        .collect();

    serde_json::Value::Array(topics).to_string()
}

/// The iCalendar file of two years. `offset` gives the minutes that the place's
/// clocks are ahead of UTC at a Unix time in milliseconds.
#[wasm_bindgen]
pub fn feed(
    current: &Calendar,
    next: &Calendar,
    selection: &Selection,
    offset: &Function,
) -> Result<String, JsValue> {
    let minutes = |milliseconds: f64| -> Result<f64, JsValue> {
        let minutes = offset.call1(&JsValue::NULL, &milliseconds.into())?;
        minutes
            .as_f64()
            .ok_or_else(|| "the offset is not a number".into())
    };
    // A time zone that fails does so for every instant.
    minutes(milliseconds(current.year.start()))?;

    Ok(calendar_file(&[current, next], selection, &|at| {
        minutes(at).unwrap_or_default()
    }))
}

/// [`feed`] with the offset as a Rust function.
pub fn calendar_file(
    calendars: &[&Calendar],
    selection: &Selection,
    offset: &dyn Fn(f64) -> f64,
) -> String {
    let local = |instant: Instant| {
        let ahead = offset(milliseconds(instant)) * 60.0;
        CLOCK.date_time(instant.plus(ahead))
    };
    let reader = Reader {
        place: place(selection.latitude, selection.longitude),
        name: &selection.city,
        language: if selection.language == "en" {
            Language::English
        } else {
            Language::Spanish
        },
        local: &local,
    };
    let mut topics: Vec<_> = selection
        .topics
        .split(',')
        .filter_map(Topic::from_slug)
        .collect();
    if topics.is_empty() {
        topics = Topic::HIGHLIGHTS.to_vec();
    }
    let years: Vec<_> = calendars
        .iter()
        .map(|calendar| (&calendar.year, calendar.events.as_slice()))
        .collect();

    ical::render(
        &format!("lunario · {}", selection.city),
        &reader,
        &topics,
        &years,
    )
}
