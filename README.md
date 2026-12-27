# 🔥 Data Merge

A fast, lightweight Windows desktop app built with **Rust** and **egui** (`eframe`) for merging data from multiple file formats, combining unlimited PDFs into one, and compressing PDF files—all with drag-and-drop support and a customizable UI.

---

## ✨ Features

* **📊 Data Merge (Home):** Extract and merge structured data by `Name` from multiple files into a single table, then preview or export as **PDF**, **Excel (`.xlsx`)**, or **CSV**[cite: 14, 16].
  * **Supported formats:** `.txt`, `.csv`, `.pdf`, `.docx`, `.xlsx`, `.xls`, `.ods`, and images (`.jpg`, `.jpeg`, `.png`, `.bmp`, `.tif`, `.tiff`) via built-in **Windows OCR**[cite: 14].
  * **Conflict detection:** Flags duplicate values for the same name/column and skips unrecognized lines with clear notes[cite: 14].
* **📎 Merge PDFs:** Add or drag-and-drop as many PDFs as you want, reorder them with **⬆ / ⬇**, remove files with **✖**, and combine them into a single compressed PDF while preserving page layout[cite: 14, 16].
* **🗜 Shrink PDF:** Pick or drag-and-drop a PDF to prune unused objects, delete zero-length streams, and compress the output—displaying before/after file sizes and percentage saved[cite: 14, 16].
* **🎨 Customizable UI & Sidebar Navigation:** Left-side navigation panel (**Home**, **Merge PDFs**, **Shrink PDF**, **Settings**) with Dark/Light themes, UI zoom (Small / Medium / Large), custom app title, accent and button colors, default export format, and an option to auto-open files after saving[cite: 16]. Settings persist in `settings.txt` next to the executable[cite: 16].

---

## 🖥️ Requirements

* **OS:** Windows 10/11 (uses Windows Media OCR APIs for reading text from images and `explorer` for previewing/opening files)[cite: 14, 16].
* **Build tools:** Rust toolchain (MSVC) installed via `rustup`[cite: 8].

---

## 🚀 Building from Source

1. Clone this repository:
   ```bash
   git clone [https://github.com/YOUR_USERNAME/datamerge.git](https://github.com/YOUR_USERNAME/datamerge.git)
   cd datamerge
