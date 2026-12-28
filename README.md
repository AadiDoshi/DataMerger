<img src="assets/logo.png" alt="Day logo" width="96">

# Day

A fast, lightweight desktop app built with **Rust** and **egui** (`eframe`) for merging data from multiple file formats, combining unlimited PDFs into one, and compressing PDF files—with drag-and-drop support and a customizable UI.

---

## ✨ Features

* **📊 Data Merge (Home):** Extract and merge structured data by `Name` from multiple files into a single table, then preview or export as **PDF**, **Excel (`.xlsx`)**, or **CSV**.
  * **Supported formats:** `.txt`, `.csv`, `.pdf`, `.docx`, `.xlsx`, `.xls`, `.ods`, and images (`.jpg`, `.jpeg`, `.png`, `.bmp`, `.tif`, `.tiff`) via built-in **Windows OCR** (Windows only).
  * **Conflict detection:** Flags duplicate values for the same name/column and skips unrecognized lines with clear notes.
* **📎 Merge PDFs:** Add or drag-and-drop as many PDFs as you want, reorder them with **⬆ / ⬇**, remove files with **✖**, and combine them into a single compressed PDF while preserving page layout.
* **🗜 Shrink PDF:** Pick or drag-and-drop a PDF to prune unused objects, delete zero-length streams, and compress the output—displaying before/after file sizes and percentage saved.
* **🎨 Customizable UI & Left Sidebar:** Fixed left sidebar (**Home**, **Merge PDFs**, **Shrink PDF**, **Settings**) with Dark/Light themes, UI zoom (Small / Medium / Large), custom app title, accent and button colors, default export format, and an option to auto-open files after saving. Settings persist in `settings.txt` next to the executable.

---

## 🖥️ Platform Support

| Platform | Status | Notes |
| :--- | :--- | :--- |
| **Windows** | Supported | Full support, including built-in Windows OCR for images |
| **Linux** | Supported | Opens files with `xdg-open`; image OCR is Windows-only |
| **macOS** | Supported | Opens files with `open`; image OCR is Windows-only |

---

## 🚀 Building from Source

### Requirements
* [Rust toolchain](https://rustup.rs/) (`cargo` and `rustc`)

### Steps
1. Clone this repository:
   ```bash
   git clone https://github.com/AadiDoshi/DayDataMerger.git
   cd DayDataMerger
   ```
2. Build the release binary (on Windows you can also double-click `build.bat`):
   ```bash
   cargo build --release
   ```
3. Run the compiled app from:
   * **Windows:** `target\release\Day.exe`
   * **Linux / macOS:** `./target/release/Day`

---

## 📝 Input Formats (Data Merge)

Day supports two simple layouts:
* **Table layout** (first column header named `Name`):
  ```csv
  Name,Salary,City
  Alice,5000,Mumbai
  Bob,6000,Delhi
  ```
* **Key-value layout** (field name on line 1, followed by `Name - Value`, `Name: Value`, `Name,Value`, or `Name = Value`):
  ```text
  Salary
  Alice - 5000
  Bob: 6000
  ```

---

## 🛠️ Built With

* [`eframe` / `egui`](https://github.com/emilk/egui) — Desktop GUI
* [`lopdf`](https://github.com/J-F-Liu/lopdf) — PDF creation, merging, and compression
* [`pdf-extract`](https://github.com/jrmuizel/pdf-extract) — PDF text extraction
* [`calamine`](https://github.com/tafia/calamine) — Reading Excel / ODS spreadsheets
* [`rust_xlsxwriter`](https://github.com/jmcnamara/rust_xlsxwriter) — Writing `.xlsx` files
* [`zip`](https://github.com/zip-rs/zip2) — Reading `.docx` Word files
* [`rfd`](https://github.com/PolyMeilex/rfd) — Native file open/save dialogs
* [`windows`](https://github.com/microsoft/windows-rs) — Built-in Windows OCR engine (Windows target only)

---

## 📄 Notes

* **Shrink PDF** compresses PDF streams and removes unreferenced objects. Text-heavy or uncompressed PDFs typically see the biggest reductions; already-optimized image-heavy PDFs may shrink only slightly.
* **Image OCR** currently requires Windows 10/11 (`windows::Media::Ocr`). On Linux and macOS, trying to read an image file returns a clean error message while all other features work normally.
