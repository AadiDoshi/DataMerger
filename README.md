<div align="center">
  <img src="logo.png" alt="Day Logo" width="120" style="border-radius: 24px;" />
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

- **📊 Data Merge (Home)** — Extract and merge structured data by `Name` from `.txt`, `.csv`, `.pdf`, `.docx`, `.xlsx`, `.xls`, `.ods`, and images (via Windows OCR). Automatically flags duplicate conflicts and exports to **PDF**, **Excel (`.xlsx`)**, or **CSV**.
- **📎 Merge Unlimited PDFs** — Drag and drop as many PDFs as you need, reorder with **⬆ / ⬇**, remove with **✖**, and combine them into a single compressed PDF while keeping page layouts intact.
- **🗜 Shrink PDF** — Prune unreferenced objects, delete zero-length streams, and compress PDF streams with exact before/after file sizes and percentage saved.
- **🎨 Customizable UI** — Switch between Dark and Light themes, adjust UI zoom (Small / Medium / Large), customize the app title and colors, and toggle auto-open after saving. Preferences persist in `settings.txt`.

---

## 💻 Platform Support

| Platform | Status | Notes |
| :--- | :--- | :--- |
| **Windows** | ✅ Supported | Full support, including built-in **Windows OCR** (`windows::Media::Ocr`) for images |
| **Linux** | ✅ Supported | Full data merge, PDF merge, and shrink support (uses `xdg-open`). Image OCR is Windows-only |
| **macOS** | ✅ Supported | Full data merge, PDF merge, and shrink support (uses `open`). Image OCR is Windows-only |

---

## 📥 Download & Setup

### Option 1: Pre-built Executable (Windows — Recommended)
1. Go to the [GitHub Releases page](https://github.com/AadiDoshi/DayDataMerger/releases/latest).
2. Download the latest Windows release (`.exe` or `.zip`).
3. Extract if zipped, then double-click `datamerge.exe`—no installer needed.

### Option 2: Build from Source (Windows / Linux / macOS)
Requires the [Rust toolchain](https://rustup.rs/) (`cargo` & `rustc`).

```bash
git clone https://github.com/AadiDoshi/DayDataMerger.git
cd DayDataMerger
cargo build --release
```

Run the compiled binary:
- **Windows:** `target\release\datamerge.exe`
- **Linux / macOS:** `./target/release/datamerge`

---

## 📄 Supported Data Layouts

**Table Layout** (first column header must be `Name`):
```csv
Name,Salary,City
Alice,5000,Mumbai
Bob,6000,Delhi
```

**Key-Value Layout** (field name on line 1, followed by `Name - Value`, `Name: Value`, `Name,Value`, or `Name = Value`):
```text
Salary
Alice - 5000
Bob: 6000
```

---

## 📚 Documentation

For the full interactive preview, step-by-step usage guide, and FAQ, visit the **[Day Website & Guide](https://aadidoshi.github.io/DayDataMerger/)**.

---

## 🛠 Tech Stack

- **Language:** Rust
- **GUI Framework:** egui