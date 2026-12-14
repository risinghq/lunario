//! What the page is given about the total eclipse of 29 March 2006.

use lunario::AU_KM;
use lunario_web::{Calendar, objects, sky};
use serde_json::Value;

/// 10:11:18 UT, the greatest eclipse in NASA's catalogue.
const GREATEST: f64 = 1_143_627_078_000.0;

#[test]
fn the_eclipse_is_total_from_sidi_barrani() {
    let calendar = Calendar::new(2006).unwrap();
    let events: Vec<Value> = serde_json::from_str(&calendar.events()).unwrap();
    let index = events
        .iter()
        .position(|it| it["kind"] == "solar_eclipse" && it["variant"] == "total")
        .unwrap();
    let sighting = |latitude, longitude| -> Value {
        serde_json::from_str(&calendar.sighting(index, latitude, longitude)).unwrap()
    };

    // NASA's row for the city: deepest at 10:41:23.6 UT, with magnitude 1.051.
    let seen = sighting(31.6, 25.916667);
    let late = seen["best"].as_f64().unwrap() - GREATEST - 1_805_600.0;
    assert!(late.abs() < 1_500.0, "{late} ms");
    assert!((seen["magnitude"].as_f64().unwrap() - 1.051).abs() < 0.001);
    assert!(sighting(-12.05, -77.05).is_null());
}

#[test]
fn the_moon_stands_before_the_sun() {
    let sky = sky(GREATEST);
    let names = objects();
    let object = |name: &str| {
        let index = names.iter().position(|it| it == name).unwrap();
        &sky[1 + index * 6..][..6]
    };
    let (sun, moon) = (object("sun"), object("moon"));
    let length = |it: &[f64]| it[3].hypot(it[4]).hypot(it[5]);

    for it in [sun, moon] {
        assert!((length(it) * AU_KM / it[2] - 1.0).abs() < 1e-3, "{it:?}");
    }
    let cosine = (3..6).map(|i| sun[i] * moon[i]).sum::<f64>() / length(sun) / length(moon);
    assert!(cosine.acos().to_degrees() < 1.0, "{cosine}");
}
