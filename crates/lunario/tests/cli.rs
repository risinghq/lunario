//! The `lunario` command, from a year to the files it writes.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::Value;

fn lunario(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lunario"))
        .args(args)
        .output()
        .unwrap()
}

fn file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name)
}

/// 2022 has no micromoons, so its PDF has a section without a table.
#[test]
fn a_year_alone_writes_its_pdf_to_the_current_folder() {
    let folder = file("pdf");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("lunario-2022.pdf");
    let _ = fs::remove_file(&path);

    let run = Command::new(env!("CARGO_BIN_EXE_lunario"))
        .arg("2022")
        .current_dir(&folder)
        .output()
        .unwrap();
    assert!(run.status.success(), "{run:?}");

    let pdf = fs::read(path).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(String::from_utf8_lossy(&pdf).contains("Calendario Astronómico 2022"));
}

/// The command is slow in a debug build, so one run writes every data format.
#[test]
fn one_run_writes_the_same_events_to_each_data_format() {
    let [json, csv, ics] = ["2027.json", "2027.csv", "2027.ics"].map(file);
    let run = lunario(&[
        "2027",
        "-o",
        json.to_str().unwrap(),
        "-o",
        csv.to_str().unwrap(),
        "-o",
        ics.to_str().unwrap(),
    ]);
    assert!(run.status.success(), "{run:?}");

    let json: Value = serde_json::from_slice(&fs::read(json).unwrap()).unwrap();
    let csv = fs::read_to_string(csv).unwrap();
    // Without the line breaks the format adds to long lines.
    let ics = fs::read_to_string(ics).unwrap().replace("\r\n ", "");

    let events = json["events"].as_array().unwrap();
    assert_eq!(csv.lines().count(), events.len() + 1);

    // NASA puts the greatest eclipse at 16:00:48 TD, 70 s ahead of UTC.
    let eclipse = events
        .iter()
        .find(|event| event["kind"] == "solar_eclipse")
        .unwrap();
    assert!(
        eclipse["utc"]
            .as_str()
            .unwrap()
            .starts_with("2027-02-06T15:59")
    );
    assert_eq!(eclipse["type"], "annular");

    // The penumbra misses Iquitos and Trujillo.
    let cities = eclipse["cities"].as_array().unwrap();
    let names: Vec<_> = cities.iter().map(|view| &view["city"]).collect();
    assert_eq!(names, ["Lima", "Cusco", "Tacna"]);
    assert_eq!(cities[0]["best"], "2027-02-06T15:17:26Z");

    let wording = "Eclipse anular de Sol. Visible en el Perú";
    assert!(csv.contains(&format!(
        "\r\n2027-02-06,16:00,2027-02-06,11:00,{wording}\r\n"
    )));

    // The .ics file is what Lima sees: its own hours for what it can watch, and
    // only the day for what is just a date.
    let entry = |uid: &str| {
        let start = ics
            .find(&format!("UID:{uid}@lunario.rising.sh\r\n"))
            .unwrap();
        &ics[start..start + ics[start..].find("END:VEVENT").unwrap()]
    };
    let seen = entry("2027-02-06-solar-eclipse-moon-sun");
    assert!(seen.contains("DTSTART:20270206T143236Z\r\nDTEND:20270206T160429Z\r\n"));
    assert!(seen.contains("SUMMARY:Eclipse anular de Sol\r\n"));
    assert!(seen.contains("DESCRIPTION:Desde Lima se ve de 9:33 a 11:04."));
    assert!(entry("2027-01-03-earth-apsis-sun").contains("DTSTART;VALUE=DATE:20270102\r\n"));
    // A total eclipse of Africa and Asia, which Lima misses.
    assert!(!ics.contains("UID:2027-08-02-solar-eclipse"));

    // The first hours of the year in UTC are still the last evening in Peru.
    assert!(csv.contains("\r\n2027-01-01,01:13,2026-12-31,20:13,"));
}

/// Calendar apps replace an event that shares its UID with another.
#[test]
fn calendar_entries_are_unique_and_fit_the_line_limit() {
    let path = file("2028.ics");
    assert!(
        lunario(&["2028", "-o", path.to_str().unwrap()])
            .status
            .success()
    );
    let ics = fs::read_to_string(path).unwrap();

    let lines: Vec<&str> = ics.split("\r\n").collect();
    assert!(
        lines
            .iter()
            .all(|line| line.len() <= 75 && !line.contains('\n'))
    );

    let unfolded = ics.replace("\r\n ", "");
    let mut uids: Vec<&str> = unfolded
        .lines()
        .filter(|line| line.starts_with("UID:"))
        .collect();
    let total = uids.len();
    uids.sort_unstable();
    uids.dedup();
    assert_eq!(uids.len(), total);
}

#[test]
fn a_bad_request_names_its_problem_and_writes_nothing() {
    let path = file("outside.csv");
    let outside = lunario(&["1999", "-o", path.to_str().unwrap()]);
    assert!(!outside.status.success());
    assert!(String::from_utf8_lossy(&outside.stderr).contains("2000-2060"));
    assert!(!path.exists());

    let unknown = lunario(&["2027", "-o", "calendar.txt"]);
    assert!(!unknown.status.success());
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("calendar.txt"));
}
