# Rust-Analytics-GUI

# Rust Analytics GUI

**Rust Analytics GUI** is an interactive data analytics tool with a **Rust backend** and a **HTML/JS frontend**.  
It allows users to:

- Upload CSV files
- View a **CSV preview** with **sortable columns**
- Analyze numerical columns: mean, median, min, max, std deviation
- Filter data with simple expressions (`>`, `<`, `=`)
- Display distribution charts (Histogram / Bar Chart)
- Easily extendable for exporting results or multiple columns

---

## ⚡ Technologies

- **Backend:** Rust + [Actix-web](https://actix.rs/)  
- **Frontend:** HTML, JavaScript, [Chart.js](https://www.chartjs.org/)  
- **CSV Parsing:** Rust `csv` crate  
- **JSON Serialization:** `serde` and `serde_json`

---

## 🚀 Getting Started

### Prerequisites

- Rust toolchain installed ([Rustup](https://www.rust-lang.org/tools/install))  
- Cargo (comes with Rust)  

### Installation

1. Clone the repository:

```bash
git clone https://github.com/yourusername/rust-analytics-gui.git
cd rust-analytics-gui
