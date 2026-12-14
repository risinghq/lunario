//! The `lunario` command: write the calendar of a year to files.

mod csv;
mod ics;
mod json;
mod pdf;
mod when;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use lunario::calendar::{self, Event};
use lunario::{Clock, Year};

/// Write the astronomical calendar of a year.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// A year from 2000 to 2060.
    year: i32,
    /// A file to write. Its extension picks PDF, JSON, CSV or ICS. Repeat the
    /// option to write more than one. [default: lunario-YEAR.pdf]
    #[arg(short, long)]
    output: Vec<PathBuf>,
}

#[derive(Clone, Copy)]
enum Format {
    Pdf,
    Json,
    Csv,
    Ics,
}

fn main() -> ExitCode {
    let Cli { year, mut output } = Cli::parse();
    if output.is_empty() {
        output.push(format!("lunario-{year}.pdf").into());
    }
    match write(year, &output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("lunario: {why}");
            ExitCode::FAILURE
        }
    }
}

fn write(number: i32, outputs: &[PathBuf]) -> Result<(), Box<dyn Error>> {
    // A wrong name is reported before the seconds the calendar takes.
    let formats = outputs
        .iter()
        .map(|path| Format::of(path).map(|format| (path, format)))
        .collect::<Result<Vec<_>, _>>()?;
    let year = Year::new(number, Clock::Utc)?;
    let events = calendar::events(&year);

    for (path, format) in formats {
        std::fs::write(path, format.render(&year, &events)?)
            .map_err(|why| format!("{}: {why}", path.display()))?;
    }
    Ok(())
}

impl Format {
    fn of(path: &Path) -> Result<Self, String> {
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase);

        match extension.as_deref() {
            Some("pdf") => Ok(Format::Pdf),
            Some("json") => Ok(Format::Json),
            Some("csv") => Ok(Format::Csv),
            Some("ics") => Ok(Format::Ics),
            _ => Err(format!(
                "{}: the output must end in .pdf, .json, .csv or .ics",
                path.display()
            )),
        }
    }

    fn render(self, year: &Year, events: &[Event]) -> Result<Vec<u8>, Box<dyn Error>> {
        Ok(match self {
            Format::Pdf => pdf::render(year, events)?,
            Format::Json => json::render(year, events)?.into_bytes(),
            Format::Csv => csv::render(year, events).into_bytes(),
            Format::Ics => ics::render(year, events).into_bytes(),
        })
    }
}
