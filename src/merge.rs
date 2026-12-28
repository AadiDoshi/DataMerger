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
    pub loose: bool,         // the person chose to continue with messy files
    pub unsure: Vec<String>, // files that did not fit the expected layout
    pub columns: Vec<String>,
    pub rows: Vec<(String, Vec<String>)>, // name, values
    pub notes: Vec<String>,
}

impl Table {
    /// For messy files: keep every line, and split off the numbers into their own columns
    fn rough(&mut self, text: &str) {
        let is_number = |w: &str| w.chars().any(|c| c.is_ascii_digit())
            && w.chars().all(|c| c.is_ascii_digit() || ",.-/%()".contains(c));
        let mut waiting: Vec<String> = Vec::new(); // wrapped text above a row of numbers
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let words: Vec<&str> = line.split_whitespace().collect();
            let start = words.len() - words.iter().rev().take_while(|w| is_number(w) || **w == "-").count();
            if words.len() - start >= 2 {
                waiting.push(words[..start].join(" "));
                let label = waiting.join(" ").trim().to_string();
                let label = if label.is_empty() { "(no label)".to_string() } else { label };
                for (i, value) in words[start..].iter().enumerate() {
                    self.set(&label, &format!("Value {}", i + 1), value);
                }
                waiting.clear();
            } else {
                waiting.push(line.to_string());
                if waiting.len() > 3 { waiting.remove(0); }
            }
        }
    }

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
            self.notes.push(format!("{name} has two values for {column}: {} and {value} (kept both)", values[c]));
        }
        // Keep both when files disagree, so nothing is silently replaced
        if values[c].is_empty() {
            values[c] = value.to_string();
        } else if !values[c].split(" / ").any(|v| v == value) {
            values[c] = format!("{} / {value}", values[c]);
        }
    }

    pub fn read(&mut self, path: &str) -> Result<(), Box<dyn Error>> {
        let text = extract(path)?;
        let lower = path.to_lowercase();
        if [".jpg", ".jpeg", ".png", ".bmp", ".tif", ".tiff"].iter().any(|e| lower.ends_with(e)) {
            self.notes.push(format!("Please check the values read from {path}"));
        }
        let mut lines = text.trim_start_matches('\u{feff}')
            .lines().map(str::trim).filter(|l| !l.is_empty());
        let Some(first) = lines.next() else {
            return Err("no readable text found (scanned or image PDF?)".into());
        };
        let header = csv_cells(first);

        if header.len() > 1 && header[0].eq_ignore_ascii_case("name") {
            // Table layout: Name,Salary,City
            let lines: Vec<&str> = lines.collect();
            let uneven = lines.iter().any(|l| {
                let cells = csv_cells(l);
                cells.len() != header.len() || cells[0].is_empty()
            });
            if uneven {
                self.unsure.push(path.to_string());
                if !self.loose { return Ok(()); }
            }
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
            let lines: Vec<&str> = lines.collect();
            // Refuse the whole file unless most lines really are "Name - value"
            let good = lines.iter().filter(|line| {
                let line = line.trim_end_matches(',').trim_start_matches('"').replace("\",\"", ",");
                name_value(&line).is_some_and(|(name, _)| {
                    name.chars().count() <= 40 && name.chars().filter(char::is_ascii_digit).count() < 4
                })
            }).count();
            if column.chars().count() > 40 || lines.is_empty() || good < lines.len() {
                self.unsure.push(path.to_string());
                if self.loose { self.rough(&text); }
                return Ok(());
            }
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

    /// Save the merged data as a neat PDF table (A4 landscape)
    pub fn save_pdf(&self, path: &Path) -> Result<(), Box<dyn Error>> {
        let clean = |s: &str| -> String {
            s.chars().map(|c| if c == ' ' || c.is_ascii_graphic() { c } else { '?' }).collect()
        };
        let mut grid: Vec<Vec<String>> = vec![std::iter::once("Name".to_string())
            .chain(self.columns.iter().map(|c| clean(c))).collect()];
        for (name, values) in &self.rows {
            grid.push(std::iter::once(clean(name))
                .chain((0..self.columns.len()).map(|i| clean(values.get(i).map_or("", String::as_str))))
                .collect());
        }
        // Share the 770 points of width according to the longest text in each column
        let longest: Vec<f32> = (0..grid[0].len())
            .map(|c| grid.iter().map(|r| r[c].len()).max().unwrap_or(0).clamp(8, 36) as f32)
            .collect();
        let total: f32 = longest.iter().sum();
        let widths: Vec<f32> = longest.iter().map(|l| l / total * 770.0).collect();
        let size = (770.0 / (total * 0.6 + grid[0].len() as f32 * 1.5)).min(11.0);
        let step = size * 1.35;

        // Break long text over several lines instead of letting it overlap
        let wrap = |text: &str, width: f32| -> Vec<String> {
            let room = (((width - 12.0) / (size * 0.6)) as usize).max(1);
            let mut lines = vec![String::new()];
            for word in text.split_whitespace() {
                for part in word.as_bytes().chunks(room) {
                    let part = String::from_utf8_lossy(part);
                    let last = lines.last_mut().unwrap();
                    if last.is_empty() {
                        last.push_str(&part);
                    } else if last.len() + 1 + part.len() <= room {
                        last.push(' ');
                        last.push_str(&part);
                    } else {
                        lines.push(part.into_owned());
                    }
                }
            }
            lines
        };
        let write = |text: &str, x: f32, y: f32, font: &str, size: f32, grey: f32| {
            let safe = text.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)");
            format!("BT /{font} {size} Tf {grey} g {x} {y} Td ({safe}) Tj ET\n")
        };
        // Draw one row whose top edge is at `top`; returns the content and the row height
        let row = |cells: &[String], top: f32, head: bool, shade: bool| -> (String, f32) {
            let wrapped: Vec<Vec<String>> = cells.iter().zip(&widths).map(|(c, w)| wrap(c, *w)).collect();
            let height = wrapped.iter().map(Vec::len).max().unwrap_or(1) as f32 * step + 9.0;
            let bottom = top - height;
            let mut out = String::new();
            if head {
                out += &format!("0.12 0.31 0.47 rg 36 {bottom} 770 {height} re f\n");
            } else if shade {
                out += &format!("0.94 0.96 0.98 rg 36 {bottom} 770 {height} re f\n");
            }
            let mut x = 36.0;
            for (lines, w) in wrapped.iter().zip(&widths) {
                for (i, text) in lines.iter().enumerate() {
                    let number = !head && !text.is_empty()
                        && text.chars().all(|c| c.is_ascii_digit() || ",.-".contains(c));
                    // Right-align numbers using Helvetica's character widths
                    let left = if number {
                        let used: f32 = text.chars()
                            .map(|c| if c.is_ascii_digit() { 0.556 } else if c == '-' { 0.333 } else { 0.278 })
                            .sum();
                        x + w - 6.0 - used * size
                    } else {
                        x + 6.0
                    };
                    let y = top - 4.0 - size - step * i as f32;
                    out += &write(text, left, y, if head { "F2" } else { "F1" }, size, if head { 1.0 } else { 0.1 });
                }
                x += w;
            }
            out += &format!("0.8 G 0.5 w 36 {bottom} m 806 {bottom} l S\n");
            (out, height)
        };

        // Fill pages, repeating the heading row on each one
        let start = |content: &mut String| {
            *content = write("Merged data", 36.0, 552.0, "F2", 18.0, 0.1);
            *content += &write(&format!("{} records", self.rows.len()), 36.0, 536.0, "F1", 10.0, 0.4);
            let (head, height) = row(&grid[0], 522.0, true, false);
            *content += &head;
            522.0 - height
        };
        let mut pages = Vec::new();
        let mut content = String::new();
        let mut y = start(&mut content);
        for (i, cells) in grid.iter().skip(1).enumerate() {
            let (mut drawn, mut height) = row(cells, y, false, i % 2 == 1);
            if y - height < 40.0 && y < 470.0 {
                pages.push(std::mem::take(&mut content));
                y = start(&mut content);
                (drawn, height) = row(cells, y, false, i % 2 == 1);
            }
            content += &drawn;
            y -= height;
        }
        pages.push(content);

        let mut doc = Document::with_version("1.7");
        let pages_id = doc.new_object_id();
        let font = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica" });
        let bold = doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica-Bold" });
        let count = pages.len();
        let mut kids: Vec<Object> = Vec::new();
        for (i, mut content) in pages.into_iter().enumerate() {
            content += &write(&format!("Page {} of {count}", i + 1), 745.0, 20.0, "F1", 9.0, 0.4);
            let stream = doc.add_object(Stream::new(dictionary! {}, content.into_bytes()));
            let page = doc.add_object(dictionary! {
                "Type" => "Page", "Parent" => pages_id, "Contents" => stream,
                "MediaBox" => vec![0.into(), 0.into(), 842.into(), 595.into()],
                "Resources" => dictionary! { "Font" => dictionary! { "F1" => font, "F2" => bold } },
            });
            kids.push(page.into());
        }
        doc.objects.insert(pages_id, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count as i64 }));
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
