<div align="center">
  <img src="assets/logo.png" alt="Day Logo" width="120" style="border-radius: 24px;" />
  <h1>Day</h1>
  <p><strong>Drag. Drop. Done.</strong></p>
  <p>A fast, lightweight, offline-first desktop app built with Rust &amp; egui to merge structured data, combine unlimited PDFs, and shrink bloated PDFs.</p>

  <p>
    <a href="https://aadidoshi.github.io/DayDataMerger/"><strong>🌐 Live Website &amp; Guide</strong></a>
    &nbsp;•&nbsp;
    <a href="https://github.com/AadiDoshi/DayDataMerger/releases/latest"><strong>⬇ Download v0.1.0 (Windows)</strong></a>
  </p>
</div>

---

## ✨ Features

- **📊 Home (Data Merge)** — Extract and merge structured data by `Name` from `.txt`, `.csv`, `.pdf`, `.docx`, `.xlsx`, `.xls`, `.ods`, and images (`.jpg`, `.jpeg`, `.png`, `.bmp`, `.tif`, `.tiff` via Windows OCR). Automatically flags conflicting duplicate values, lets you preview the merged file before saving, and exports to **PDF** (`merged.pdf`), **Excel** (`merged.xlsx`), or **CSV** (`merged.csv`).
- **📎 Merge PDFs** — Drag and drop as many PDFs as you need, reorder them with **⬆ / ⬇**, remove files with **✖**, and combine everything into a single compressed PDF (`merged_all.pdf`) while preserving page sizes, fonts, rotations, and crop boxes.
- **🗜 Shrink PDF** — Prune unused objects, delete zero-length streams, and compress PDF streams—showing exact before/after sizes (in KB) and percentage saved (`<name>_shrunk.pdf`).
- **🎨 Settings** — Switch between **🌙 Dark** and **☀ Light** themes, adjust UI size (**Small / Medium / Large**), customize the app title, accent color, and button colors, pick a default export format, and toggle auto-opening files after saving. Preferences persist in `settings.txt` next to the executable.

---

## 💻 Platform Support

| Platform | Status | Notes |
| :--- | :--- | :--- |
| **Windows** | ✅ Supported | Full support, including built-in **Windows OCR** (`windows::Media::Ocr`) and embedded `.exe` icon via `winresource` |
| **Linux** | ✅ Supported | Full data merge, PDF merge, and shrink support (opens files with `xdg-open`). Image OCR is Windows-only |
| **macOS** | ✅ Supported | Full data merge, PDF merge, and shrink support (opens files with `open`). Image OCR is Windows-only |

---

## 📥 Download &amp; Setup

### Option 1: Pre-built Executable (Windows — Recommended)
1. Go to the [GitHub Releases page](https://github.com/AadiDoshi/DayDataMerger/releases/latest).
2. Download the latest Windows release (`.exe` or `.zip`).
3. Extract if zipped, then double-click **`Day.exe`**—no installer needed.

### Option 2: Build from Source (Windows / Linux / macOS)
Requires the [Rust toolchain](https://rustup.rs/) (`cargo` &amp; `rustc`).

```bash
git clone [https://github.com/AadiDoshi/DayDataMerger.git](https://github.com/AadiDoshi/DayDataMerger.git)
cd DayDataMerger
cargo build --release
