//! What a subscription holds: two years, the chosen topics, the place's hours.

use lunario_web::{Calendar, Selection, calendar_file};

/// Sidi Barrani.
fn selection(language: &str, topics: &str) -> Selection {
    Selection::new(
        31.6,
        25.916667,
        "Sidi Barrani".to_owned(),
        language.to_owned(),
        topics.to_owned(),
    )
}

#[test]
fn a_feed_holds_the_chosen_topics_of_both_years_in_local_hours() {
    let years = [2006, 2007].map(|year| Calendar::new(year).unwrap());
    let file = |selection: &Selection| {
        calendar_file(&[&years[0], &years[1]], selection, &|_| 120.0).replace("\r\n ", "")
    };

    let eclipses = file(&selection("en", "eclipses"));
    assert!(eclipses.contains("\r\nX-WR-CALNAME:lunario · Sidi Barrani\r\n"));
    assert!(eclipses.contains("UID:2006-03-29-solar-eclipse"));
    // NASA's row for the city: deepest at 10:41:23.6 UT, two hours behind.
    assert!(eclipses.contains("The best time is 12:41"), "{eclipses}");
    assert!(eclipses.contains("UID:2007-03-03-lunar-eclipse"));
    assert!(!eclipses.contains("meteor-shower"));

    let highlights = file(&selection("es", ""));
    assert!(highlights.contains("meteor-shower"));
    assert!(highlights.contains("Desde Sidi Barrani"));
    assert!(!highlights.contains("-conjunction-"));
}
