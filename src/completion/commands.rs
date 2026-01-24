//! LaTeX command completions

use super::CompletionItem;
use crate::parser::analysis::DocumentInfo;

/// Get command completions
pub fn get_command_completions(partial: &str, info: &DocumentInfo) -> Vec<CompletionItem> {
    let mut completions = Vec::new();

    // Add common commands
    completions.extend(common_commands());

    // Add sectioning commands
    completions.extend(sectioning_commands());

    // Add text formatting commands
    completions.extend(formatting_commands());

    // Add math commands
    completions.extend(math_commands());

    // Add custom commands from document
    for cmd in &info.custom_commands {
        completions.push(CompletionItem::command(cmd, Some("Custom command")));
    }

    // Filter by partial
    if !partial.is_empty() {
        let partial_lower = partial.to_lowercase();
        completions.retain(|c| c.label.to_lowercase().starts_with(&partial_lower));
    }

    completions
}

/// Get environment completions with snippets
pub fn get_environment_completions(info: &DocumentInfo) -> Vec<CompletionItem> {
    let mut completions = vec![
        // Document environments
        CompletionItem::environment("document"),
        CompletionItem::environment("abstract"),
        // List environments with snippets
        CompletionItem::snippet(
            "itemize",
            "\\begin{itemize}\n\t\\item ${1:}\n\\end{itemize}",
            Some("Bullet list"),
        ),
        CompletionItem::snippet(
            "enumerate",
            "\\begin{enumerate}\n\t\\item ${1:}\n\\end{enumerate}",
            Some("Numbered list"),
        ),
        CompletionItem::snippet(
            "description",
            "\\begin{description}\n\t\\item[${1:term}] ${2:description}\n\\end{description}",
            Some("Description list"),
        ),
        // Math environments
        CompletionItem::snippet(
            "equation",
            "\\begin{equation}\n\t${1:}\n\t\\label{eq:${2:label}}\n\\end{equation}",
            Some("Numbered equation"),
        ),
        CompletionItem::environment("equation*"),
        CompletionItem::snippet(
            "align",
            "\\begin{align}\n\t${1:} &= ${2:} \\\\\\\\\n\t${3:} &= ${4:}\n\\end{align}",
            Some("Aligned equations"),
        ),
        CompletionItem::environment("align*"),
        CompletionItem::environment("gather"),
        CompletionItem::environment("gather*"),
        CompletionItem::environment("multline"),
        CompletionItem::environment("split"),
        CompletionItem::environment("cases"),
        CompletionItem::environment("matrix"),
        CompletionItem::environment("pmatrix"),
        CompletionItem::environment("bmatrix"),
        CompletionItem::environment("vmatrix"),
        // Figures and tables with snippets
        CompletionItem::snippet(
            "figure",
            "\\begin{figure}[${1:htbp}]\n\t\\centering\n\t\\includegraphics[width=${2:0.8}\\textwidth]{${3:image}}\n\t\\caption{${4:Caption}}\n\t\\label{fig:${5:label}}\n\\end{figure}",
            Some("Figure with caption"),
        ),
        CompletionItem::environment("figure*"),
        CompletionItem::snippet(
            "table",
            "\\begin{table}[${1:htbp}]\n\t\\centering\n\t\\caption{${2:Caption}}\n\t\\label{tab:${3:label}}\n\t\\begin{tabular}{${4:lcc}}\n\t\t\\toprule\n\t\t${5:Header 1} & ${6:Header 2} & ${7:Header 3} \\\\\\\\\n\t\t\\midrule\n\t\t${8:Data} & ${9:Data} & ${10:Data} \\\\\\\\\n\t\t\\bottomrule\n\t\\end{tabular}\n\\end{table}",
            Some("Table with caption"),
        ),
        CompletionItem::environment("table*"),
        CompletionItem::snippet(
            "tabular",
            "\\begin{tabular}{${1:lcc}}\n\t${2:}\n\\end{tabular}",
            Some("Tabular environment"),
        ),
        CompletionItem::environment("tabularx"),
        CompletionItem::environment("longtable"),
        // Floats
        CompletionItem::environment("center"),
        CompletionItem::environment("flushleft"),
        CompletionItem::environment("flushright"),
        // Verbatim
        CompletionItem::environment("verbatim"),
        CompletionItem::snippet(
            "lstlisting",
            "\\begin{lstlisting}[language=${1:Python}]\n${2:code}\n\\end{lstlisting}",
            Some("Code listing"),
        ),
        CompletionItem::snippet(
            "minted",
            "\\begin{minted}{${1:python}}\n${2:code}\n\\end{minted}",
            Some("Syntax-highlighted code"),
        ),
        // Theorems
        CompletionItem::environment("theorem"),
        CompletionItem::environment("lemma"),
        CompletionItem::environment("proof"),
        CompletionItem::environment("definition"),
        CompletionItem::environment("corollary"),
        CompletionItem::environment("example"),
        CompletionItem::environment("remark"),
        // Other
        CompletionItem::environment("quote"),
        CompletionItem::environment("quotation"),
        CompletionItem::environment("verse"),
        CompletionItem::snippet(
            "minipage",
            "\\begin{minipage}{${1:0.45}\\textwidth}\n\t${2:}\n\\end{minipage}",
            Some("Minipage"),
        ),
        CompletionItem::snippet(
            "frame",
            "\\begin{frame}{${1:Title}}\n\t${2:}\n\\end{frame}",
            Some("Beamer frame"),
        ),
    ];

    // Add custom environments
    for env in &info.custom_environments {
        completions.push(CompletionItem::environment(env));
    }

    completions
}

/// Get package completions
pub fn get_package_completions() -> Vec<CompletionItem> {
    vec![
        // Essential packages
        CompletionItem::package("amsmath", Some("AMS math extensions")),
        CompletionItem::package("amssymb", Some("AMS symbols")),
        CompletionItem::package("amsthm", Some("AMS theorem environments")),
        CompletionItem::package("graphicx", Some("Include graphics")),
        CompletionItem::package("hyperref", Some("Hyperlinks")),
        CompletionItem::package("xcolor", Some("Color support")),
        CompletionItem::package("geometry", Some("Page layout")),
        CompletionItem::package("fancyhdr", Some("Headers and footers")),
        // Text and fonts
        CompletionItem::package("fontenc", Some("Font encoding")),
        CompletionItem::package("inputenc", Some("Input encoding")),
        CompletionItem::package("babel", Some("Multilingual support")),
        CompletionItem::package("microtype", Some("Microtypography")),
        CompletionItem::package("fontspec", Some("Font selection (XeLaTeX/LuaLaTeX)")),
        // Tables
        CompletionItem::package("booktabs", Some("Professional tables")),
        CompletionItem::package("tabularx", Some("Auto-width columns")),
        CompletionItem::package("longtable", Some("Multi-page tables")),
        CompletionItem::package("multirow", Some("Multi-row cells")),
        // Figures
        CompletionItem::package("subcaption", Some("Subfigures")),
        CompletionItem::package("wrapfig", Some("Wrapped figures")),
        CompletionItem::package("float", Some("Float control")),
        // Code
        CompletionItem::package("listings", Some("Code listings")),
        CompletionItem::package("minted", Some("Syntax highlighting")),
        CompletionItem::package("algorithm2e", Some("Algorithms")),
        // Bibliography
        CompletionItem::package("biblatex", Some("Modern bibliography")),
        CompletionItem::package("natbib", Some("Natural citations")),
        // References
        CompletionItem::package("cleveref", Some("Smart references")),
        // Math
        CompletionItem::package("mathtools", Some("Math extensions")),
        CompletionItem::package("siunitx", Some("SI units")),
        CompletionItem::package("physics", Some("Physics notation")),
        // TikZ
        CompletionItem::package("tikz", Some("Drawing")),
        CompletionItem::package("pgfplots", Some("Plots")),
        // Misc
        CompletionItem::package("enumitem", Some("List customization")),
        CompletionItem::package("setspace", Some("Line spacing")),
        CompletionItem::package("url", Some("URL formatting")),
        CompletionItem::package("lipsum", Some("Lorem ipsum")),
    ]
}

fn common_commands() -> Vec<CompletionItem> {
    vec![
        // Document structure
        CompletionItem::snippet(
            "\\documentclass",
            "\\documentclass{${1:article}}",
            Some("Document class"),
        ),
        CompletionItem::snippet(
            "\\usepackage",
            "\\usepackage{${1:package}}",
            Some("Use package"),
        ),
        CompletionItem::snippet(
            "\\begin",
            "\\begin{${1:environment}}\n\t$0\n\\end{${1:environment}}",
            Some("Begin environment"),
        ),
        // References
        CompletionItem::snippet("\\label", "\\label{${1:label}}", Some("Label")),
        CompletionItem::snippet("\\ref", "\\ref{${1:label}}", Some("Reference")),
        CompletionItem::snippet("\\eqref", "\\eqref{${1:label}}", Some("Equation reference")),
        CompletionItem::snippet("\\cite", "\\cite{${1:key}}", Some("Citation")),
        // Graphics
        CompletionItem::snippet(
            "\\includegraphics",
            "\\includegraphics[width=${1:0.8}\\textwidth]{${2:image}}",
            Some("Include image"),
        ),
        // Misc
        CompletionItem::command("\\maketitle", Some("Make title")),
        CompletionItem::command("\\tableofcontents", Some("Table of contents")),
        CompletionItem::command("\\newpage", Some("New page")),
        CompletionItem::command("\\clearpage", Some("Clear page")),
        CompletionItem::snippet("\\footnote", "\\footnote{${1:text}}", Some("Footnote")),
    ]
}

fn sectioning_commands() -> Vec<CompletionItem> {
    vec![
        CompletionItem::snippet("\\part", "\\part{${1:title}}", Some("Part")),
        CompletionItem::snippet("\\chapter", "\\chapter{${1:title}}", Some("Chapter")),
        CompletionItem::snippet("\\section", "\\section{${1:title}}", Some("Section")),
        CompletionItem::snippet(
            "\\subsection",
            "\\subsection{${1:title}}",
            Some("Subsection"),
        ),
        CompletionItem::snippet(
            "\\subsubsection",
            "\\subsubsection{${1:title}}",
            Some("Subsubsection"),
        ),
        CompletionItem::snippet("\\paragraph", "\\paragraph{${1:title}}", Some("Paragraph")),
        CompletionItem::snippet(
            "\\subparagraph",
            "\\subparagraph{${1:title}}",
            Some("Subparagraph"),
        ),
    ]
}

fn formatting_commands() -> Vec<CompletionItem> {
    vec![
        CompletionItem::snippet("\\textbf", "\\textbf{${1:text}}", Some("Bold")),
        CompletionItem::snippet("\\textit", "\\textit{${1:text}}", Some("Italic")),
        CompletionItem::snippet("\\underline", "\\underline{${1:text}}", Some("Underline")),
        CompletionItem::snippet("\\emph", "\\emph{${1:text}}", Some("Emphasis")),
        CompletionItem::snippet("\\texttt", "\\texttt{${1:text}}", Some("Monospace")),
        CompletionItem::snippet("\\textsc", "\\textsc{${1:text}}", Some("Small caps")),
        CompletionItem::snippet("\\textsf", "\\textsf{${1:text}}", Some("Sans-serif")),
        CompletionItem::command("\\tiny", Some("Tiny size")),
        CompletionItem::command("\\small", Some("Small size")),
        CompletionItem::command("\\normalsize", Some("Normal size")),
        CompletionItem::command("\\large", Some("Large size")),
        CompletionItem::command("\\Large", Some("Larger size")),
        CompletionItem::command("\\LARGE", Some("Even larger")),
        CompletionItem::command("\\huge", Some("Huge size")),
        CompletionItem::command("\\Huge", Some("Hugest size")),
    ]
}

fn math_commands() -> Vec<CompletionItem> {
    vec![
        // Fractions and roots
        CompletionItem::snippet("\\frac", "\\frac{${1:num}}{${2:den}}", Some("Fraction")),
        CompletionItem::snippet("\\sqrt", "\\sqrt{${1:x}}", Some("Square root")),
        CompletionItem::snippet("\\sqrt[n]", "\\sqrt[${1:n}]{${2:x}}", Some("Nth root")),
        // Sums and integrals
        CompletionItem::snippet(
            "\\sum",
            "\\sum_{${1:i=1}}^{${2:n}} ${3:}",
            Some("Summation"),
        ),
        CompletionItem::snippet(
            "\\prod",
            "\\prod_{${1:i=1}}^{${2:n}} ${3:}",
            Some("Product"),
        ),
        CompletionItem::snippet(
            "\\int",
            "\\int_{${1:a}}^{${2:b}} ${3:} \\, d${4:x}",
            Some("Integral"),
        ),
        CompletionItem::snippet(
            "\\lim",
            "\\lim_{${1:x \\to \\infty}} ${2:}",
            Some("Limit"),
        ),
        // Greek letters
        CompletionItem::command("\\alpha", Some("α")),
        CompletionItem::command("\\beta", Some("β")),
        CompletionItem::command("\\gamma", Some("γ")),
        CompletionItem::command("\\delta", Some("δ")),
        CompletionItem::command("\\epsilon", Some("ε")),
        CompletionItem::command("\\lambda", Some("λ")),
        CompletionItem::command("\\mu", Some("μ")),
        CompletionItem::command("\\pi", Some("π")),
        CompletionItem::command("\\sigma", Some("σ")),
        CompletionItem::command("\\theta", Some("θ")),
        CompletionItem::command("\\omega", Some("ω")),
        // Operators
        CompletionItem::command("\\cdot", Some("·")),
        CompletionItem::command("\\times", Some("×")),
        CompletionItem::command("\\div", Some("÷")),
        CompletionItem::command("\\pm", Some("±")),
        CompletionItem::command("\\leq", Some("≤")),
        CompletionItem::command("\\geq", Some("≥")),
        CompletionItem::command("\\neq", Some("≠")),
        CompletionItem::command("\\approx", Some("≈")),
        CompletionItem::command("\\infty", Some("∞")),
        // Arrows
        CompletionItem::command("\\rightarrow", Some("→")),
        CompletionItem::command("\\leftarrow", Some("←")),
        CompletionItem::command("\\Rightarrow", Some("⇒")),
        CompletionItem::command("\\Leftarrow", Some("⇐")),
        CompletionItem::command("\\leftrightarrow", Some("↔")),
        // Delimiters
        CompletionItem::snippet("\\left(", "\\left( ${1:} \\right)", Some("Parentheses")),
        CompletionItem::snippet("\\left[", "\\left[ ${1:} \\right]", Some("Brackets")),
        CompletionItem::snippet("\\left\\{", "\\left\\{ ${1:} \\right\\}", Some("Braces")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_completions() {
        let info = DocumentInfo::default();
        let completions = get_command_completions("\\sec", &info);
        assert!(completions.iter().any(|c| c.label == "\\section"));
    }

    #[test]
    fn test_environment_completions() {
        let info = DocumentInfo::default();
        let completions = get_environment_completions(&info);
        assert!(completions.iter().any(|c| c.label == "equation"));
        assert!(completions.iter().any(|c| c.label == "itemize"));
    }

    #[test]
    fn test_package_completions() {
        let completions = get_package_completions();
        assert!(completions.iter().any(|c| c.label == "amsmath"));
        assert!(completions.iter().any(|c| c.label == "graphicx"));
    }
}
