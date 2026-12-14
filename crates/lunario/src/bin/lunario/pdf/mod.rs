//! The calendar as a printed document in Spanish. `data` lays the year out as
//! strings and `calendar.typ` sets them on pages.

mod angle;
mod data;
mod drawing;
mod eclipses;
mod occultations;

use std::collections::HashMap;
use std::error::Error;

use lunario::Year;
use lunario::calendar::Event;
use typst::diag::{FileError, FileResult, SourceDiagnostic};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;
use typst_pdf::PdfOptions;

const TEMPLATE: &str = include_str!("calendar.typ");

pub fn render(year: &Year, events: &[Event]) -> Result<Vec<u8>, Box<dyn Error>> {
    let data = serde_json::to_vec(&data::document(year, events))?;
    let mut files = vec![("/data.json".to_owned(), data)];
    files.extend(eclipses::figures(year, events));
    let world = Template::new(files)?;
    let document = typst::compile::<PagedDocument>(&world)
        .output
        .map_err(|errors| messages(&errors))?;

    Ok(typst_pdf::pdf(&document, &PdfOptions::default()).map_err(|errors| messages(&errors))?)
}

fn messages(errors: &[SourceDiagnostic]) -> String {
    errors
        .iter()
        .map(|error| error.message.as_str())
        .collect::<Vec<_>>()
        .join("; ")
}

/// All that Typst may read: the template, the year's data and figures, and the
/// built-in fonts.
struct Template {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    source: Source,
    files: HashMap<FileId, Bytes>,
}

impl Template {
    fn new(files: Vec<(String, Vec<u8>)>) -> Result<Self, Box<dyn Error>> {
        let fonts: Vec<Font> = typst_assets::fonts()
            .flat_map(|data| Font::iter(Bytes::new(data)))
            .collect();
        let files = files
            .into_iter()
            .map(|(path, data)| Ok((file_id(&path)?, Bytes::new(data))))
            .collect::<Result<_, Box<dyn Error>>>()?;

        Ok(Self {
            library: LazyHash::new(Library::default()),
            book: LazyHash::new(FontBook::from_fonts(&fonts)),
            fonts,
            source: Source::new(file_id("/calendar.typ")?, TEMPLATE.to_owned()),
            files,
        })
    }
}

fn file_id(path: &str) -> Result<FileId, Box<dyn Error>> {
    let path = VirtualPath::new(path).map_err(|why| format!("{path}: {why:?}"))?;

    Ok(FileId::new(RootedPath::new(VirtualRoot::Project, path)))
}

impl World for Template {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }

    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }

    fn main(&self) -> FileId {
        self.source.id()
    }

    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.source.id() {
            Ok(self.source.clone())
        } else {
            Err(missing(id))
        }
    }

    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files.get(&id).cloned().ok_or_else(|| missing(id))
    }

    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }

    /// The calendar does not depend on the day it is printed.
    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

fn missing(id: FileId) -> FileError {
    FileError::NotFound(id.vpath().get_without_slash().into())
}
