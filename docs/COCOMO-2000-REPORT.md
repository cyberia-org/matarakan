# COCOMO II.2000 & COCOMO 81 Engineering Report — `matarakan` (`@MataraKan`)

- **Repository:** https://github.com/cyberia-org/matarakan
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/matarakan/cocomo.html
- **Reference:** [YouTube `@matarakan`](https://youtube.com/@matarakan)
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `docs/COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets (`web/assets/avatar.jpg`)

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 887 | 106 | 0 | **781** |
| Rust (`crates/*`) | 2 | 360 | 31 | 10 | **319** |
| Manifests, CI & Scripts | 5 | 90 | 10 | 0 | **80** |
| Markdown Docs (`README.md`) | 1 | 27 | 7 | 0 | **20** |
| Other Config (`.gitignore`, `LICENSE`) | 2 | 23 | 4 | 0 | **19** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **1,180** |
| **All Tracked Text Total** | **13** | — | — | — | **1,219** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 1.180$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.180 | 2.86 | 434.0 | 3.72 | 0.77 | **$32,145** | **27,32,352** |
| Basic COCOMO 81 — Semi-Detached | 1.180 | 3.61 | 548.9 | 3.92 | 0.92 | **$40,650** | **34,55,242** |
| COCOMO II.2000 — Nominal | 1.180 | 3.53 | 536.1 | 5.48 | 0.64 | **$39,703** | **33,74,779** |
| COCOMO II.2000 — Classical Calibrated | 1.180 | 1.62 | 245.8 | 4.25 | 0.38 | **$18,201** | **15,47,126** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.180 | 0.71 | 107.7 | 3.32 | 0.21 | **$7,977** | **6,78,054** |

### B. All Tracked Text ($K = 1.219$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.219 | 2.95 | 449.1 | 3.77 | 0.78 | **$33,262** | **28,27,251** |
| Basic COCOMO 81 — Semi-Detached | 1.219 | 3.74 | 569.2 | 3.97 | 0.94 | **$42,158** | **35,83,395** |
| COCOMO II.2000 — Nominal | 1.219 | 3.66 | 555.6 | 5.54 | 0.66 | **$41,149** | **34,97,638** |
| COCOMO II.2000 — Classical Calibrated | 1.219 | 1.67 | 254.1 | 4.29 | 0.39 | **$18,819** | **15,99,591** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.219 | 0.73 | 111.1 | 3.35 | 0.22 | **$8,231** | **6,99,604** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **1,180 SLOC** (`10` files) | **1,219 SLOC** (`13` files) |
| **COCOMO II.2000 — Nominal** | **3.53 PM** · 5.48 mo · **$39,703** (`33,74,779 INR`) | 3.66 PM · 5.54 mo · **$41,149** (`34,97,638 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **1.62 PM** · 4.25 mo · **$18,201** (`15,47,126 INR`) | 1.67 PM · 4.29 mo · **$18,819** (`15,99,591 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.71 PM** · 3.32 mo · **$7,977** (`6,78,054 INR`) | 0.73 PM · 3.35 mo · **$8,231** (`6,99,604 INR`) |

---

## 4. Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`, `Cost_INR = Cost_USD × 85`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
- **AI-Tools Calibrated:** `ΣSF = 5.22`, `E_exp = 0.9622`, `F = 0.29044`, `EAF = 0.205543` (`TOOL = Very High`)
