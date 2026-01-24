//! Template management module

pub mod registry;

use anyhow::Result;
use std::path::Path;

/// Type alias for backwards compatibility
#[allow(dead_code)]
pub type Template = TemplateContent;

/// Template information
#[derive(Debug, Clone)]
pub struct TemplateInfo {
    pub name: String,
    pub description: String,
    #[allow(dead_code)]
    pub builtin: bool,
}

/// Template content
#[derive(Debug, Clone)]
pub struct TemplateContent {
    #[allow(dead_code)]
    pub name: String,
    pub description: String,
    pub main_tex: String,
    pub bibliography: Option<String>,
    #[allow(dead_code)]
    pub additional_files: Vec<(String, String)>,
}

/// List all available templates
pub fn list_templates() -> Vec<TemplateInfo> {
    let mut templates = vec![
        TemplateInfo {
            name: "article".to_string(),
            description: "Clean article template for general documents".to_string(),
            builtin: true,
        },
        TemplateInfo {
            name: "ieee".to_string(),
            description: "IEEE conference/journal format".to_string(),
            builtin: true,
        },
        TemplateInfo {
            name: "acm".to_string(),
            description: "ACM publication format".to_string(),
            builtin: true,
        },
        TemplateInfo {
            name: "thesis".to_string(),
            description: "Thesis/dissertation template".to_string(),
            builtin: true,
        },
        TemplateInfo {
            name: "book".to_string(),
            description: "Multi-chapter book template".to_string(),
            builtin: true,
        },
        TemplateInfo {
            name: "beamer".to_string(),
            description: "Presentation slides".to_string(),
            builtin: true,
        },
        TemplateInfo {
            name: "letter".to_string(),
            description: "Formal letter template".to_string(),
            builtin: true,
        },
        TemplateInfo {
            name: "report".to_string(),
            description: "Technical report template".to_string(),
            builtin: true,
        },
    ];

    // Add custom templates from registry
    if let Ok(custom) = registry::list_custom_templates() {
        templates.extend(custom.into_iter().map(|name| TemplateInfo {
            name: name.clone(),
            description: format!("Custom template: {}", name),
            builtin: false,
        }));
    }

    templates
}

/// Get a template by name
pub fn get_template(name: &str) -> Option<TemplateContent> {
    match name {
        "article" => Some(article_template()),
        "ieee" => Some(ieee_template()),
        "acm" => Some(acm_template()),
        "thesis" => Some(thesis_template()),
        "book" => Some(book_template()),
        "beamer" => Some(beamer_template()),
        "letter" => Some(letter_template()),
        "report" => Some(report_template()),
        _ => registry::get_custom_template(name).ok(),
    }
}

/// Add a custom template
pub fn add_template(path: &Path) -> Result<()> {
    registry::add_custom_template(path)
}

/// Remove a custom template
pub fn remove_template(name: &str) -> Result<()> {
    registry::remove_custom_template(name)
}

fn article_template() -> TemplateContent {
    TemplateContent {
        name: "article".to_string(),
        description: "Clean article template for general documents".to_string(),
        main_tex: r#"\documentclass[11pt, a4paper]{article}

% Packages
\usepackage[utf8]{inputenc}
\usepackage[T1]{fontenc}
\usepackage{lmodern}
\usepackage{microtype}
\usepackage{amsmath, amssymb, amsthm}
\usepackage{graphicx}
\usepackage{hyperref}
\usepackage{cleveref}

% Document info
\title{Your Title Here}
\author{Your Name}
\date{\today}

\begin{document}

\maketitle

\begin{abstract}
Your abstract goes here. This is a brief summary of your document.
\end{abstract}

\section{Introduction}
\label{sec:intro}

Start writing your document here.

\section{Methods}
\label{sec:methods}

Describe your methods.

\section{Results}
\label{sec:results}

Present your results.

\section{Conclusion}
\label{sec:conclusion}

Summarize your findings.

% Bibliography (uncomment if using)
% \bibliographystyle{plain}
% \bibliography{references}

\end{document}
"#
        .to_string(),
        bibliography: Some(sample_bib()),
        additional_files: vec![],
    }
}

fn ieee_template() -> TemplateContent {
    TemplateContent {
        name: "ieee".to_string(),
        description: "IEEE conference/journal format".to_string(),
        main_tex: r#"\documentclass[conference]{IEEEtran}

\usepackage[utf8]{inputenc}
\usepackage{amsmath, amssymb}
\usepackage{graphicx}
\usepackage{cite}
\usepackage{hyperref}

\begin{document}

\title{Your Paper Title}

\author{
    \IEEEauthorblockN{First Author}
    \IEEEauthorblockA{
        Department\\
        University\\
        City, Country\\
        email@example.com
    }
    \and
    \IEEEauthorblockN{Second Author}
    \IEEEauthorblockA{
        Department\\
        University\\
        City, Country\\
        email@example.com
    }
}

\maketitle

\begin{abstract}
This is the abstract of your paper. It should be a concise summary of your work, typically 150-200 words.
\end{abstract}

\begin{IEEEkeywords}
keyword1, keyword2, keyword3
\end{IEEEkeywords}

\section{Introduction}
\label{sec:introduction}

Your introduction goes here.

\section{Related Work}
\label{sec:related}

Discuss related work here.

\section{Methodology}
\label{sec:methodology}

Describe your methodology.

\section{Results}
\label{sec:results}

Present your results.

\section{Conclusion}
\label{sec:conclusion}

Summarize your findings.

\bibliographystyle{IEEEtran}
\bibliography{references}

\end{document}
"#
        .to_string(),
        bibliography: Some(sample_bib()),
        additional_files: vec![],
    }
}

fn acm_template() -> TemplateContent {
    TemplateContent {
        name: "acm".to_string(),
        description: "ACM publication format".to_string(),
        main_tex: r#"\documentclass[sigconf]{acmart}

\usepackage{graphicx}
\usepackage{booktabs}

% Copyright info (adjust as needed)
\setcopyright{acmcopyright}
\copyrightyear{2024}

\begin{document}

\title{Your Paper Title}

\author{First Author}
\email{first@example.com}
\affiliation{
    \institution{University Name}
    \city{City}
    \country{Country}
}

\author{Second Author}
\email{second@example.com}
\affiliation{
    \institution{University Name}
    \city{City}
    \country{Country}
}

\begin{abstract}
This is the abstract of your paper.
\end{abstract}

\keywords{keyword1, keyword2, keyword3}

\maketitle

\section{Introduction}
\label{sec:intro}

Your introduction goes here.

\section{Background}
\label{sec:background}

Background information.

\section{Approach}
\label{sec:approach}

Your approach.

\section{Evaluation}
\label{sec:evaluation}

Evaluation and results.

\section{Conclusion}
\label{sec:conclusion}

Conclusion.

\bibliographystyle{ACM-Reference-Format}
\bibliography{references}

\end{document}
"#
        .to_string(),
        bibliography: Some(sample_bib()),
        additional_files: vec![],
    }
}

fn thesis_template() -> TemplateContent {
    TemplateContent {
        name: "thesis".to_string(),
        description: "Thesis/dissertation template".to_string(),
        main_tex: r#"\documentclass[12pt, a4paper, twoside]{report}

% Packages
\usepackage[utf8]{inputenc}
\usepackage[T1]{fontenc}
\usepackage{lmodern}
\usepackage{microtype}
\usepackage{setspace}
\usepackage{amsmath, amssymb, amsthm}
\usepackage{graphicx}
\usepackage{hyperref}
\usepackage{cleveref}
\usepackage[toc,page]{appendix}

% Page layout
\usepackage[margin=1in]{geometry}
\onehalfspacing

% Theorem environments
\newtheorem{theorem}{Theorem}[chapter]
\newtheorem{lemma}[theorem]{Lemma}
\newtheorem{corollary}[theorem]{Corollary}
\newtheorem{definition}{Definition}[chapter]

% Document info
\title{Your Thesis Title}
\author{Your Name}
\date{\today}

\begin{document}

% Front matter
\frontmatter

\maketitle

\begin{abstract}
Your thesis abstract goes here. This should be a comprehensive summary of your research.
\end{abstract}

\tableofcontents
\listoffigures
\listoftables

% Main matter
\mainmatter

\chapter{Introduction}
\label{ch:introduction}

\section{Background}
\label{sec:background}

\section{Motivation}
\label{sec:motivation}

\section{Contributions}
\label{sec:contributions}

\section{Thesis Organization}
\label{sec:organization}

\chapter{Literature Review}
\label{ch:literature}

\chapter{Methodology}
\label{ch:methodology}

\chapter{Results}
\label{ch:results}

\chapter{Discussion}
\label{ch:discussion}

\chapter{Conclusion}
\label{ch:conclusion}

\section{Summary}
\label{sec:summary}

\section{Future Work}
\label{sec:future}

% Back matter
\backmatter

\bibliographystyle{plain}
\bibliography{references}

\begin{appendices}
\chapter{Additional Materials}
\label{app:additional}
\end{appendices}

\end{document}
"#
        .to_string(),
        bibliography: Some(sample_bib()),
        additional_files: vec![],
    }
}

fn book_template() -> TemplateContent {
    TemplateContent {
        name: "book".to_string(),
        description: "Multi-chapter book template".to_string(),
        main_tex: r#"\documentclass[11pt, a4paper, twoside, openright]{book}

% Packages
\usepackage[utf8]{inputenc}
\usepackage[T1]{fontenc}
\usepackage{lmodern}
\usepackage{microtype}
\usepackage{amsmath, amssymb}
\usepackage{graphicx}
\usepackage{hyperref}
\usepackage{fancyhdr}

% Page layout
\usepackage[margin=1in]{geometry}

% Headers and footers
\pagestyle{fancy}
\fancyhf{}
\fancyhead[LE,RO]{\thepage}
\fancyhead[RE]{\leftmark}
\fancyhead[LO]{\rightmark}

% Document info
\title{Your Book Title}
\author{Your Name}
\date{\today}

\begin{document}

% Front matter
\frontmatter
\maketitle

\tableofcontents

\chapter{Preface}
Your preface here.

% Main matter
\mainmatter

\part{First Part}

\chapter{Introduction}
\label{ch:introduction}

Your first chapter content.

\chapter{Second Chapter}
\label{ch:second}

Your second chapter content.

\part{Second Part}

\chapter{Third Chapter}
\label{ch:third}

Your third chapter content.

% Back matter
\backmatter

\chapter{Bibliography}
\bibliographystyle{plain}
\bibliography{references}

\chapter{Index}
% Add index entries with \index{} throughout the document

\end{document}
"#
        .to_string(),
        bibliography: Some(sample_bib()),
        additional_files: vec![],
    }
}

fn beamer_template() -> TemplateContent {
    TemplateContent {
        name: "beamer".to_string(),
        description: "Presentation slides".to_string(),
        main_tex: r#"\documentclass{beamer}

% Theme
\usetheme{Madrid}
\usecolortheme{default}

% Packages
\usepackage[utf8]{inputenc}
\usepackage{amsmath, amssymb}
\usepackage{graphicx}

% Presentation info
\title{Your Presentation Title}
\subtitle{Subtitle (optional)}
\author{Your Name}
\institute{Your Institution}
\date{\today}

\begin{document}

% Title slide
\begin{frame}
    \titlepage
\end{frame}

% Outline
\begin{frame}{Outline}
    \tableofcontents
\end{frame}

\section{Introduction}

\begin{frame}{Introduction}
    \begin{itemize}
        \item First point
        \item Second point
        \item Third point
    \end{itemize}
\end{frame}

\section{Main Content}

\begin{frame}{Main Content}
    \begin{block}{Block Title}
        Content in a block.
    \end{block}

    \begin{alertblock}{Alert}
        Important information.
    \end{alertblock}

    \begin{exampleblock}{Example}
        An example.
    \end{exampleblock}
\end{frame}

\begin{frame}{Columns}
    \begin{columns}
        \column{0.5\textwidth}
        Left column content.

        \column{0.5\textwidth}
        Right column content.
    \end{columns}
\end{frame}

\section{Conclusion}

\begin{frame}{Conclusion}
    \begin{enumerate}
        \item Summary point 1
        \item Summary point 2
        \item Summary point 3
    \end{enumerate}
\end{frame}

\begin{frame}{Questions?}
    \centering
    \Large Thank you for your attention!

    \vspace{1cm}

    \normalsize
    Contact: your.email@example.com
\end{frame}

\end{document}
"#
        .to_string(),
        bibliography: None,
        additional_files: vec![],
    }
}

fn letter_template() -> TemplateContent {
    TemplateContent {
        name: "letter".to_string(),
        description: "Formal letter template".to_string(),
        main_tex: r#"\documentclass[11pt, a4paper]{letter}

\usepackage[utf8]{inputenc}
\usepackage[T1]{fontenc}
\usepackage{lmodern}
\usepackage{geometry}

\geometry{margin=1in}

% Your information
\name{Your Name}
\address{Your Street Address\\City, State ZIP\\Country}
\signature{Your Name}

\begin{document}

\begin{letter}{Recipient Name\\Recipient Address\\City, State ZIP\\Country}

\opening{Dear Recipient,}

This is the body of your letter. Write your message here.

You can have multiple paragraphs. Each paragraph should be separated by a blank line.

The letter class automatically formats the letter with proper spacing and layout.

\closing{Sincerely,}

% Optional enclosures
% \encl{Enclosure 1\\Enclosure 2}

% Optional carbon copy
% \cc{Person 1\\Person 2}

\end{letter}

\end{document}
"#
        .to_string(),
        bibliography: None,
        additional_files: vec![],
    }
}

fn report_template() -> TemplateContent {
    TemplateContent {
        name: "report".to_string(),
        description: "Technical report template".to_string(),
        main_tex: r#"\documentclass[11pt, a4paper]{report}

% Packages
\usepackage[utf8]{inputenc}
\usepackage[T1]{fontenc}
\usepackage{lmodern}
\usepackage{microtype}
\usepackage{amsmath, amssymb}
\usepackage{graphicx}
\usepackage{booktabs}
\usepackage{hyperref}
\usepackage{cleveref}
\usepackage{listings}
\usepackage{xcolor}

% Code listing style
\lstset{
    basicstyle=\ttfamily\small,
    keywordstyle=\color{blue},
    commentstyle=\color{green!50!black},
    stringstyle=\color{red},
    numbers=left,
    numberstyle=\tiny,
    frame=single,
    breaklines=true
}

% Page layout
\usepackage[margin=1in]{geometry}

% Document info
\title{Technical Report Title}
\author{Your Name\\Your Organization}
\date{\today}

\begin{document}

\maketitle

\begin{abstract}
Executive summary of the report.
\end{abstract}

\tableofcontents

\chapter{Introduction}
\label{ch:intro}

Background and objectives.

\section{Scope}
\label{sec:scope}

\section{Objectives}
\label{sec:objectives}

\chapter{Technical Background}
\label{ch:background}

\chapter{Implementation}
\label{ch:implementation}

\section{System Architecture}
\label{sec:architecture}

\section{Code Examples}
\label{sec:code}

\begin{lstlisting}[language=Python, caption={Example code}]
def hello_world():
    print("Hello, World!")
\end{lstlisting}

\chapter{Results}
\label{ch:results}

\section{Performance Metrics}
\label{sec:metrics}

\begin{table}[htbp]
    \centering
    \caption{Performance comparison}
    \label{tab:performance}
    \begin{tabular}{lrr}
        \toprule
        Method & Time (ms) & Memory (MB) \\
        \midrule
        Method A & 100 & 50 \\
        Method B & 80 & 60 \\
        \bottomrule
    \end{tabular}
\end{table}

\chapter{Conclusion}
\label{ch:conclusion}

\section{Summary}
\label{sec:summary}

\section{Recommendations}
\label{sec:recommendations}

\appendix

\chapter{Additional Data}
\label{app:data}

\bibliographystyle{plain}
\bibliography{references}

\end{document}
"#
        .to_string(),
        bibliography: Some(sample_bib()),
        additional_files: vec![],
    }
}

fn sample_bib() -> String {
    r#"@article{example2024,
    author = {Author, First and Author, Second},
    title = {Example Article Title},
    journal = {Journal Name},
    year = {2024},
    volume = {1},
    number = {1},
    pages = {1--10},
}

@book{examplebook2024,
    author = {Writer, A.},
    title = {Example Book Title},
    publisher = {Publisher Name},
    year = {2024},
}

@inproceedings{exampleconf2024,
    author = {Presenter, A. and Coauthor, B.},
    title = {Example Conference Paper},
    booktitle = {Proceedings of the Conference},
    year = {2024},
    pages = {100--110},
}
"#
    .to_string()
}
