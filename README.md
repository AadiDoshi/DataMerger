# 🔥 DayDataMerger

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
   git clone [https://github.com/AadiDoshi/DayDataMerger.git](https://github.com/AadiDoshi/DayDataMerger.git)
   cd DayDataMerger
