# TexCraft

**Create publication-ready statistical tables for academic journals — no coding required.**

TexCraft helps researchers convert statistical output (from Stata, R, SPSS, Python) into professionally formatted LaTeX tables that meet journal requirements.

---

## What Does This Tool Do?

1. **You upload** your statistical output file (the results you copy from Stata, R, etc.)
2. **TexCraft detects** what type of analysis you ran (regression, survival analysis, etc.)
3. **You get** a ready-to-use LaTeX table formatted for your target journal (AMJ, SMJ, etc.)
4. **You copy** the table into your paper

**No programming knowledge required.** The tool runs entirely on your computer — your data never leaves your machine.

---

## Quick Start (5 Minutes)

### Step 1: Download TexCraft

Go to the [**Releases page**](https://github.com/cyborg-entrepreneur/texcraft/releases) and download the file for your computer:

| Your Computer | Download This File |
|---------------|-------------------|
| Mac (M1/M2/M3 chip) | `texcraft-macos-aarch64.tar.gz` |
| Mac (Intel chip) | `texcraft-macos-x86_64.tar.gz` |
| Windows | `texcraft-windows-x86_64.zip` |
| Linux | `texcraft-linux-x86_64.tar.gz` |

> **Not sure which Mac you have?** Click the Apple menu () → "About This Mac". If it says "Apple M1" or "M2" or "M3", download the `aarch64` version. If it says "Intel", download the `x86_64` version.

### Step 2: Install TexCraft

#### On Mac:

1. **Find the downloaded file** in your Downloads folder
2. **Double-click** to extract it (creates a file called `texcraft`)
3. **Open Terminal** (press `Cmd + Space`, type "Terminal", press Enter)
4. **Type these commands** (copy and paste each line, press Enter after each):

```bash
cd ~/Downloads
sudo mv texcraft /usr/local/bin/
```

5. **Enter your password** when asked (you won't see the characters as you type — that's normal)
6. **Verify it worked** by typing:

```bash
texcraft --version
```

You should see something like `texcraft 0.1.0`

#### On Windows:

1. **Find the downloaded file** in your Downloads folder
2. **Right-click** the `.zip` file → "Extract All..."
3. **Move the `texcraft.exe` file** to a folder you'll remember (like `C:\Program Files\texcraft\`)
4. **Add to PATH** (so you can run it from anywhere):
   - Press `Windows + R`, type `sysdm.cpl`, press Enter
   - Click "Advanced" tab → "Environment Variables"
   - Under "User variables", find "Path", click "Edit"
   - Click "New" and add the folder path (e.g., `C:\Program Files\texcraft`)
   - Click OK on all windows
5. **Open Command Prompt** (press `Windows + R`, type `cmd`, press Enter)
6. **Verify it worked**:

```cmd
texcraft --version
```

### Step 3: Run the Table Generator

1. **Open Terminal** (Mac) or **Command Prompt** (Windows)
2. **Type this command**:

```bash
texcraft stats form
```

3. **Your web browser will open** automatically with the TexCraft interface
4. **Follow the steps in the browser** to create your table

---

## Using TexCraft (Detailed Guide)

### The Web Interface

When you run `texcraft stats form`, a browser window opens with three steps:

#### Step 1: Upload Your Output

- **Drag and drop** your statistical output file onto the upload area, OR
- **Click** to browse and select a file

**What file should I upload?**

| Software | How to Get the File |
|----------|-------------------|
| **Stata** | After running your analysis, go to File → Log → Save As... |
| **R** | Copy your console output and paste into a .txt file |
| **SPSS** | File → Export Output → Text file |
| **Python** | Copy your output and paste into a .txt file |

#### Step 2: Configure Your Table

After uploading, TexCraft will:
- **Detect your software** (Stata, R, etc.)
- **Identify the analysis type** (regression, survival analysis, etc.)

You can then:
- **Select your target journal** (AMJ, SMJ, etc.) for proper formatting
- **Add a table title** (e.g., "Regression Results Predicting Firm Performance")
- **Add notes** (e.g., "Robust standard errors in parentheses")

#### Step 3: Edit and Export

You'll see the generated LaTeX code. You can:
- **Edit directly** in the text box to customize
- **Copy to clipboard** to paste into your LaTeX document
- **Download as .tex file** to include in your project

---

## Supported Analysis Types

TexCraft includes templates for 44 different statistical analyses:

### Basic Analyses
- Descriptive Statistics
- Correlation Matrix
- T-Test
- ANOVA
- Chi-Square Test
- Reliability (Cronbach's Alpha)

### Regression Models
- OLS Regression
- Logistic Regression
- Ordered Logit/Probit
- Multinomial Logistic
- Poisson Regression
- Negative Binomial
- Tobit Regression
- Quantile Regression

### Panel Data / Longitudinal
- Fixed Effects
- Random Effects
- Hausman Test
- Dynamic Panel GMM (Arellano-Bond)
- Difference-in-Differences
- GEE

### Causal Inference
- Instrumental Variables (2SLS)
- Heckman Selection Model
- Propensity Score Matching
- Regression Discontinuity

### Survival Analysis
- Cox Proportional Hazards
- Kaplan-Meier
- Parametric Survival
- Competing Risks

### SEM / Multilevel
- Multilevel/HLM
- Confirmatory Factor Analysis (CFA)
- Structural Equation Modeling (SEM)
- Mediation Analysis
- Moderation Analysis

---

## Supported Journals

Tables are formatted according to each journal's style guidelines:

- Academy of Management Journal (AMJ)
- Strategic Management Journal (SMJ)
- Administrative Science Quarterly (ASQ)
- American Sociological Review (ASR)
- Organization Science
- Journal of Management
- Management Science
- Journal of Applied Psychology
- And more...

---

## Installing LaTeX (Optional)

To compile LaTeX documents into PDFs, you need a LaTeX distribution:

### Mac
```bash
brew install --cask mactex
```

Or for a smaller installation:
```bash
brew install basictex
```

> **Don't have Homebrew?** Visit [brew.sh](https://brew.sh) and follow the installation instructions first.

### Windows
Download and install [MiKTeX](https://miktex.org/download) (click "Download" and run the installer).

### Linux (Ubuntu/Debian)
```bash
sudo apt install texlive-full
```

---

## Frequently Asked Questions

### Do I need to know LaTeX?

No! TexCraft generates the LaTeX code for you. You just copy and paste it into your document.

### Is my data sent anywhere?

No. Everything runs on your computer. Your statistical output never leaves your machine.

### The browser didn't open automatically

Try opening your browser and going to: `http://localhost:3001`

### I get "command not found"

Make sure you completed the installation steps, especially adding TexCraft to your PATH.

### How do I stop the server?

Press `Ctrl + C` in the Terminal/Command Prompt window where you ran the command.

### Can I use this with Overleaf?

Yes! Copy the generated LaTeX and paste it into your Overleaf document.

---

## Command Reference

For users comfortable with the command line:

```bash
# Open the web interface
texcraft stats form

# List all available analysis types
texcraft stats list

# Generate a template directly (without web interface)
texcraft stats template regression -j amj -o my_table.tex

# Analyze an output file
texcraft stats format stata_output.log -j amj

# Show help
texcraft stats guide

# Compile a LaTeX document to PDF
texcraft build paper.tex

# Watch for changes and auto-compile with live preview
texcraft watch paper.tex
```

---

## Building from Source (Advanced)

If you prefer to build from source code:

1. **Install Rust**: Visit [rustup.rs](https://rustup.rs) and follow the instructions

2. **Clone and build**:
```bash
git clone https://github.com/cyborg-entrepreneur/texcraft.git
cd texcraft
cargo install --path .
```

---

## Getting Help

- **Issues or bugs**: [Open an issue](https://github.com/cyborg-entrepreneur/texcraft/issues)
- **Feature requests**: [Open an issue](https://github.com/cyborg-entrepreneur/texcraft/issues) with the label "enhancement"

---

## License

MIT License — free to use, modify, and distribute.
