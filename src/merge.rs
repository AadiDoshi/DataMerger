//! Reading and merging files.
use calamine::Reader;
use lopdf::{dictionary, Document, Object, Stream};
use std::{error::Error, fs, io, path::{Path, PathBuf}};

/// Get the text out of any supported file
fn extract(path: &str) -> Result<String, Box<dyn Error>> {
    let ext = Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    Ok(match ext.as_str() {
        "txt" | "csv" => fs::read_to_string(path)?,
        "pdf" => pdf_extract::extract_text(path)?,
        "docx" => word(path)?,
        "jpg" | "jpeg" | "png" | "bmp" | "tif" | "tiff" => ocr(path)?,
        "xlsx" | "xls" | "ods" => {
            let mut book = calamine::open_workbook_auto(path)?;
            let sheet = book.worksheet_range_at(0).ok_or("no sheet found")??;
            sheet.rows().map(|row| {
                row.iter()
                    .map(|c| format!("\"{}\"", c.to_string().replace('"', "\"\"")))
                    .collect::<Vec<_>>()
                    .join(",")
                    .replace(",\"\"", ",")
            }).collect::<Vec<_>>().join("\n")
        }
        _ => return Err("this file type is not supported".into()),
    })
}

/// Read text from a Word (.docx) file, including simple tables
fn word(path: &str) -> Result<String, Box<dyn Error>> {
    let mut archive = zip::ZipArchive::new(fs::File::open(path)?)?;
    let mut xml = String::new();
    io::Read::read_to_string(&mut archive.by_name("word/document.xml")?, &mut xml)?;
    let xml = xml.replace("</w:p></w:tc>", ",</w:tc>")
        .replace("</w:tr>", "\n</w:tr>")
        .replace("</w:p>", "\n</w:p>")
        .replace("<w:tab/>", "\t");
    // Keep only the text outside the XML tags
    let mut text = String::new();
    let mut in_tag = false;
    for c in xml.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    Ok(text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"")
        .replace("&apos;", "'").replace("&amp;", "&")
        .replace(['\u{2013}', '\u{2014}'], "-"))
}

/// Read printed text from a photo using the reader built into Windows
#[cfg(target_os = "windows")]
fn ocr(path: &str) -> Result<String, Box<dyn Error>> {
    let full = std::path::absolute(path)?.to_string_lossy().replace('/', "\\");
    // Run on a separate thread so it does not clash with the window
    let text = std::thread::spawn(move || windows_ocr(&full))
        .join()
        .map_err(|_| "the photo reader stopped unexpectedly")??;
    Ok(text.replace(['\u{2013}', '\u{2014}'], "-"))
}

#[cfg(target_os = "windows")]
fn windows_ocr(path: &str) -> windows::core::Result<String> {
    use windows::{core::HSTRING, Graphics::Imaging::BitmapDecoder, Media::Ocr::OcrEngine,
        Storage::{FileAccessMode, StorageFile}};
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(path))?.get()?;
    let stream = file.OpenAsync(FileAccessMode::Read)?.get()?;
    let bitmap = BitmapDecoder::CreateAsync(&stream)?.get()?.GetSoftwareBitmapAsync()?.get()?;
    let result = OcrEngine::TryCreateFromUserProfileLanguages()?.RecognizeAsync(&bitmap)?.get()?;
    let mut text = String::new();
    for line in result.Lines()? {
        text.push_str(&line.Text()?.to_string());
        text.push('\n');
    }
    Ok(text)
}

#[cfg(not(target_os = "windows"))]
fn ocr(path: &str) -> Result<String, Box<dyn Error>> {
    // Linux and macOS use the free Tesseract program
    let out = std::process::Command::new("tesseract").args([path, "stdout"]).output()
        .map_err(|_| "Install Tesseract to read photos on Linux or macOS")?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned().into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).replace(['\u{2013}', '\u{2014}'], "-"))
}

/// Split one CSV line, keeping commas that are inside quotes
fn csv_cells(line: &str) -> Vec<String> {
    let (mut cells, mut cell, mut quoted) = (Vec::new(), String::new(), false);
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => { cell.push('"'); chars.next(); }
            '"' => quoted = !quoted,
            ',' if !quoted => { cells.push(cell.trim().to_string()); cell.clear(); }
            _ => cell.push(c),
        }
    }
    cells.push(cell.trim().to_string());
    cells
}

/// Split "Aadi - 5000", "Aadi: 5000", "Aadi,5000" or "Aadi = 5000"
fn name_value(line: &str) -> Option<(&str, &str)> {
    let (n, v) = line.split_once(" - ")
        .or_else(|| line.split_once([':', ',', '=', '-', '\t']))?;
    let (n, v) = (n.trim(), v.trim().trim_matches('"'));
    (!n.is_empty() && !v.is_empty()).then_some((n, v))
}

#[derive(Default)]
pub struct Table {
    pub columns: Vec<String>,
    pub rows: Vec<(String, Vec<String>)>, // name, values
    pub notes: Vec<String>,
}

impl Table {
    fn set(&mut self, name: &str, column: &str, value: &str) {
        if value.is_empty() { return; }
        let c = match self.columns.iter().position(|x| x.eq_ignore_ascii_case(column)) {
            Some(i) => i,
            None => { self.columns.push(column.to_string()); self.columns.len() - 1 }
        };
        let r = match self.rows.iter().position(|x| x.0.to_lowercase() == name.to_lowercase()) {
            Some(i) => i,
            None => { self.rows.push((name.to_string(), Vec::new())); self.rows.len() - 1 }
        };
        let values = &mut self.rows[r].1;
        if values.len() <= c { values.resize(c + 1, String::new()); }
        if !values[c].is_empty() && values[c] != value {
            self.notes.push(format!("{name} has two values for {column}: {} and {value} (kept {value})", values[c]));
        }
        values[c] = value.to_string();
    }

    pub fn read(&mut self, path: &str) -> Result<(), Box<dyn Error>> {
        let text = extract(path)?;
        let lower = path.to_lowercase();
        if [".jpg", ".jpeg", ".png", ".bmp", ".tif", ".tiff"].iter().any(|e| lower.ends_with(e)) {
            self.notes.push(format!("Please check the values read from {path}"));
        }
        let mut lines = text.trim_start_matches('\u{feff}')
            .lines().map(str::trim).filter(|l| !l.is_empty());
        let Some(first) = lines.next() else { return Ok(()) };
        let header = csv_cells(first);

        if header.len() > 1 && header[0].eq_ignore_ascii_case("name") {
            // Table layout: Name,Salary,City
            for line in lines {
                let cells = csv_cells(line);
                if cells[0].is_empty() { continue; }
                for (column, value) in header.iter().zip(&cells).skip(1) {
                    self.set(&cells[0], column, value);
                }
            }
        } else {
            // Simple layout: field name on line 1, then "Aadi - 5000"
            let column = first.trim_matches([':', ',', '"', ' ']);
            for line in lines {
                let line = line.trim_end_matches(',').trim_start_matches('"').replace("\",\"", ",");
                let line = line.as_str();
                match name_value(line) {
                    Some((name, value)) => self.set(name, column, value),
                    None => self.notes.push(format!("Skipped line in {path}: {line}")),
                }
            }
        }
        Ok(())
    }

    /// Save the merged data as a PDF table (A4 landscape)
    pub fn save_pdf(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        // Build all rows, heading first
        let mut grid = vec![[vec!["Name".to_string()], self.columns.clone()].concat()];
        for (name, values) in &self.rows {
            let mut row = vec![name.clone()];
            row.extend((0..self.columns.len()).map(|i| values.get(i).cloned().unwrap_or_default()));
            grid.push(row);
        }
        // Column widths in characters; shrink the font if the table is wide
        let widths: Vec<usize> = (0..grid[0].len())
            .map(|c| grid.iter().map(|r| r[c].chars().count()).max().unwrap_or(0) + 3)
            .collect();
        let size = (770.0 / (widths.iter().sum::<usize>() as f32 * 0.6)).min(12.0);

        let mut doc = Document::with_version("1.7");
        let pages_id = doc.new_object_id();
        let font = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Courier" });
        let bold = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Courier-Bold" });

        let line = |row: &[String], y: f32, f: &str| {
            let mut x = 36.0;
            let mut out = format!("36 {} m 806 {} l S\n", y - 7.0, y - 7.0);
            for (cell, w) in row.iter().zip(&widths) {
                let safe: String = cell.chars()
                    .map(|c| if c == ' ' || c.is_ascii_graphic() { c } else { '?' })
                    .collect();
                let safe = safe.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)");
                out += &format!("BT /{f} {size} Tf {x} {y} Td ({safe}) Tj ET\n");
                x += *w as f32 * size * 0.6;
            }
            out
        };

        let mut kids: Vec<Object> = Vec::new();
        let body: Vec<&[Vec<String>]> = if grid.len() > 1 { grid[1..].chunks(20).collect() } else { vec![&[]] };
        for chunk in body {
            let mut content = String::from("BT /F2 18 Tf 36 550 Td (Merged data) Tj ET\n");
            content += &line(&grid[0], 510.0, "F2");
            for (i, row) in chunk.iter().enumerate() {
                content += &line(row, 486.0 - 23.0 * i as f32, "F1");
            }
            let stream = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
            let page = doc.add_object(dictionary! {
                "Type" => "Page", "Parent" => pages_id, "Contents" => stream,
                "MediaBox" => vec![0.into(), 0.into(), 842.into(), 595.into()],
                "Resources" => dictionary! { "Font" => dictionary! { "F1" => font, "F2" => bold } },
            });
            kids.push(page.into());
        }
        let count = kids.len() as i64;
        doc.objects.insert(pages_id, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }));
        let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
        doc.trailer.set("Root", catalog);
        doc.save(path)?;
        Ok(())
    }

    pub fn to_csv(&self) -> String {
        let quote = |s: &str| if s.contains([',', '"']) {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        };
        let mut out = String::from("Name");
        for c in &self.columns { out += &format!(",{}", quote(c)); }
        out.push('\n');
        for (name, values) in &self.rows {
            out += &quote(name);
            for i in 0..self.columns.len() {
                out += &format!(",{}", quote(values.get(i).map_or("", String::as_str)));
            }
            out.push('\n');
        }
        out
    }
}

/// Merge any number of PDF files into a single PDF document.
pub fn merge_pdfs(paths: &[PathBuf], out: &Path) -> Result<(), Box<dyn Error>> {
    if paths.is_empty() {
        return Err("No PDF files selected".into());
    }

    let mut merged = Document::with_version("1.7");
    let pages_id = merged.new_object_id();
    let mut all_page_ids: Vec<Object> = Vec::new();
    let mut max_id: u32 = pages_id.0 + 1;

    for path in paths {
        let mut doc = Document::load(path)
            .map_err(|e| format!("Failed to open {}: {e}", path.display()))?;

        // Renumber objects so IDs never collide across files
        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        // Collect all page object IDs in order
        let page_ids: Vec<_> = doc.get_pages().into_values().collect();
        for page_id in page_ids {
            // Pages can inherit size and fonts from parent nodes: copy them onto the page
            let mut page = doc.get_dictionary(page_id)?.clone();
            for key in ["Resources", "MediaBox", "CropBox", "Rotate"] {
                let mut node = page.clone();
                while !page.has(key.as_bytes()) {
                    if let Ok(value) = node.get(key.as_bytes()) {
                        page.set(key, value.clone());
                    } else if let Ok(up) = node.get(b"Parent").and_then(Object::as_reference) {
                        node = doc.get_dictionary(up)?.clone();
                    } else {
                        break;
                    }
                }
            }
            doc.objects.insert(page_id, Object::Dictionary(page));
            // Point each page's Parent to the new merged Pages node
            if let Ok(Object::Dictionary(ref mut dict)) = doc.get_object_mut(page_id) {
                dict.set("Parent", pages_id);
            }
            all_page_ids.push(Object::Reference(page_id));
        }

        // Copy all objects except the old Catalog and root Pages nodes
        for (id, object) in doc.objects {
            if let Ok(dict) = object.as_dict() {
                if let Ok(t) = dict.get(b"Type").and_then(Object::as_name) {
                    if t == b"Catalog" || t == b"Pages" {
                        continue;
                    }
                }
            }
            merged.objects.insert(id, object);
        }
    }

    let page_count = all_page_ids.len() as i64;
    merged.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => all_page_ids,
            "Count" => page_count,
        }),
    );

    // Must be set before add_object, or the catalog overwrites a page object
    merged.max_id = max_id;
    let catalog_id = merged.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    merged.trailer.set("Root", catalog_id);

    merged.compress();
    merged.save(out)?;
    Ok(())
}

/// Shrink a PDF by compressing streams and removing unused objects.
/// Returns (original_bytes, new_bytes).
pub fn shrink_pdf(input: &Path, out: &Path) -> Result<(u64, u64), Box<dyn Error>> {
    let before = fs::metadata(input)?.len();
    let mut doc = Document::load(input)
        .map_err(|e| format!("Failed to open {}: {e}", input.display()))?;

    doc.prune_objects();
    doc.delete_zero_length_streams();
    doc.compress();
    doc.save(out)?;

    let after = fs::metadata(out)?.len();
    Ok((before, after))
}
