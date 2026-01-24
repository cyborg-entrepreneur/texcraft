//! LaTeX templates for journal-specific tables, figures, charts, and graphs

use super::{Journal, JournalStyle};

/// Template types available
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateType {
    /// Descriptive statistics table
    DescriptiveStats,
    /// Correlation matrix
    CorrelationMatrix,
    /// Regression results table
    RegressionTable,
    /// Hypothesis results summary
    HypothesisTable,
    /// Theoretical model figure
    TheoreticalModel,
    /// Empirical model figure
    EmpiricalModel,
    /// Bar chart
    BarChart,
    /// Line graph
    LineGraph,
    /// Scatter plot
    ScatterPlot,
    /// Mediation model
    MediationModel,
    /// Moderation plot
    ModerationPlot,
    /// Interaction plot
    InteractionPlot,
}

impl TemplateType {
    #[allow(dead_code)]
    pub fn name(&self) -> &'static str {
        match self {
            TemplateType::DescriptiveStats => "Descriptive Statistics Table",
            TemplateType::CorrelationMatrix => "Correlation Matrix",
            TemplateType::RegressionTable => "Regression Results Table",
            TemplateType::HypothesisTable => "Hypothesis Results Summary",
            TemplateType::TheoreticalModel => "Theoretical Model Figure",
            TemplateType::EmpiricalModel => "Empirical Model Figure",
            TemplateType::BarChart => "Bar Chart",
            TemplateType::LineGraph => "Line Graph",
            TemplateType::ScatterPlot => "Scatter Plot",
            TemplateType::MediationModel => "Mediation Model",
            TemplateType::ModerationPlot => "Moderation Plot",
            TemplateType::InteractionPlot => "Interaction Plot",
        }
    }

    #[allow(dead_code)]
    pub fn all() -> Vec<Self> {
        vec![
            TemplateType::DescriptiveStats,
            TemplateType::CorrelationMatrix,
            TemplateType::RegressionTable,
            TemplateType::HypothesisTable,
            TemplateType::TheoreticalModel,
            TemplateType::EmpiricalModel,
            TemplateType::BarChart,
            TemplateType::LineGraph,
            TemplateType::ScatterPlot,
            TemplateType::MediationModel,
            TemplateType::ModerationPlot,
            TemplateType::InteractionPlot,
        ]
    }
}

/// Get the LaTeX template for a specific journal and template type
pub fn get_template(journal: Journal, template_type: TemplateType) -> String {
    let style = JournalStyle::for_journal(journal);

    match template_type {
        TemplateType::DescriptiveStats => descriptive_stats_template(&style),
        TemplateType::CorrelationMatrix => correlation_matrix_template(&style),
        TemplateType::RegressionTable => regression_table_template(&style),
        TemplateType::HypothesisTable => hypothesis_table_template(&style),
        TemplateType::TheoreticalModel => theoretical_model_template(&style),
        TemplateType::EmpiricalModel => empirical_model_template(&style),
        TemplateType::BarChart => bar_chart_template(&style),
        TemplateType::LineGraph => line_graph_template(&style),
        TemplateType::ScatterPlot => scatter_plot_template(&style),
        TemplateType::MediationModel => mediation_model_template(&style),
        TemplateType::ModerationPlot => moderation_plot_template(&style),
        TemplateType::InteractionPlot => interaction_plot_template(&style),
    }
}

/// Get the preamble packages needed for journal templates
pub fn get_preamble(journal: Journal) -> String {
    let style = JournalStyle::for_journal(journal);
    let color_support = if style.figure_style.allow_color {
        "\\usepackage[dvipsnames]{xcolor}"
    } else {
        "\\usepackage[gray]{xcolor}"
    };

    format!(
        r#"% Packages for {} style tables and figures
\usepackage{{booktabs}}       % Professional table formatting
\usepackage{{array}}          % Extended table features
\usepackage{{multirow}}       % Multi-row cells in tables
\usepackage{{tabularx}}       % Auto-width columns
\usepackage{{longtable}}      % Multi-page tables
\usepackage{{threeparttable}} % Table notes
\usepackage{{siunitx}}        % Number formatting
{color_support}
\usepackage{{graphicx}}       % Graphics support
\usepackage{{tikz}}           % Drawing
\usepackage{{pgfplots}}       % Charts and plots
\pgfplotsset{{compat=1.18}}

% Number formatting for this journal
\sisetup{{
    round-mode = places,
    round-precision = {},
    group-separator = {{{}}},
    output-decimal-marker = {{.}},
}}

% Table note commands
\newcommand{{\tnote}}[1]{{\textsuperscript{{#1}}}}
\newcommand{{\tmark}}[1]{{\textsuperscript{{#1}}}}

% Significance markers
\newcommand{{\sig}}[1]{{\ensuremath{{^{{#1}}}}}}
\newcommand{{\sigp}}{{*}}        % p < .05
\newcommand{{\sigpp}}{{**}}      % p < .01
\newcommand{{\sigppp}}{{***}}    % p < .001
"#,
        journal.full_name(),
        style.table_style.decimal_places,
        if style.general_style.number_style == "american" {
            ","
        } else {
            "\\,"
        }
    )
}

fn descriptive_stats_template(style: &JournalStyle) -> String {
    let table_num = if style.table_style.numbering == "roman" {
        "I"
    } else {
        "1"
    };

    format!(
        r#"% Descriptive Statistics Table - {} Style
% Place at end of manuscript. Insert marker in text: "Insert Table {} about here"

\begin{{table}}[htbp]
\centering
\caption{{Descriptive Statistics}}
\label{{tab:descriptive}}
\begin{{threeparttable}}
\begin{{tabular}}{{@{{}}lSSSSS@{{}}}}
\toprule
Variable & {{Mean}} & {{SD}} & {{Min}} & {{Max}} & {{N}} \\
\midrule
Variable 1 & 3.45 & 1.23 & 1.00 & 7.00 & 250 \\
Variable 2 & 4.12 & 0.98 & 1.00 & 7.00 & 250 \\
Variable 3 & 2.89 & 1.45 & 1.00 & 7.00 & 248 \\
Variable 4 & 5.67 & 0.76 & 2.00 & 7.00 & 250 \\
Variable 5 & 3.21 & 1.12 & 1.00 & 6.00 & 249 \\
\bottomrule
\end{{tabular}}
\begin{{tablenotes}}[flushleft]
\small
\item \textit{{Note.}} SD = standard deviation. All variables measured on 7-point Likert scales unless otherwise noted.
\end{{tablenotes}}
\end{{threeparttable}}
\end{{table}}
"#,
        style.journal.full_name(),
        table_num
    )
}

fn correlation_matrix_template(style: &JournalStyle) -> String {
    format!(
        r#"% Correlation Matrix - {} Style
% Correlations in lower-left triangle per {} guidelines

\begin{{table}}[htbp]
\centering
\caption{{Means, Standard Deviations, and Correlations}}
\label{{tab:correlations}}
\begin{{threeparttable}}
\begin{{tabular}}{{@{{}}lSScccccc@{{}}}}
\toprule
Variable & {{Mean}} & {{SD}} & {{1}} & {{2}} & {{3}} & {{4}} & {{5}} & {{6}} \\
\midrule
1. Dependent variable    & 3.45 & 1.23 & —      &        &        &        &        &     \\
2. Independent variable  & 4.12 & 0.98 & .35*** & —      &        &        &        &     \\
3. Mediator              & 2.89 & 1.45 & .28**  & .42*** & —      &        &        &     \\
4. Moderator             & 5.67 & 0.76 & .12    & .18*   & .22**  & —      &        &     \\
5. Control 1             & 3.21 & 1.12 & .08    & .05    & .11    & .09    & —      &     \\
6. Control 2             & 4.56 & 0.89 & .15*   & .21**  & .19*   & .14*   & .32*** & —   \\
\bottomrule
\end{{tabular}}
\begin{{tablenotes}}[flushleft]
\small
\item \textit{{Note.}} $N$ = 250.
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{{tablenotes}}
\end{{threeparttable}}
\end{{table}}
"#,
        style.journal.full_name(),
        style.journal.code().to_uppercase()
    )
}

fn regression_table_template(style: &JournalStyle) -> String {
    format!(
        r#"% Regression Results Table - {} Style
% Report standardized coefficients with standard errors in parentheses

\begin{{table}}[htbp]
\centering
\caption{{Regression Results}}
\label{{tab:regression}}
\begin{{threeparttable}}
\begin{{tabular}}{{@{{}}lSSSS@{{}}}}
\toprule
 & \multicolumn{{4}}{{c}}{{Dependent Variable}} \\
\cmidrule(lr){{2-5}}
Variable & {{Model 1}} & {{Model 2}} & {{Model 3}} & {{Model 4}} \\
\midrule
\textit{{Control variables}} \\
\quad Control 1          & 0.08       & 0.07       & 0.06       & 0.05       \\
                         & (0.05)     & (0.05)     & (0.05)     & (0.05)     \\
\quad Control 2          & 0.12*      & 0.11*      & 0.10       & 0.09       \\
                         & (0.05)     & (0.05)     & (0.05)     & (0.05)     \\
\addlinespace
\textit{{Independent variables}} \\
\quad Independent var    &            & 0.28***    & 0.25***    & 0.24***    \\
                         &            & (0.06)     & (0.06)     & (0.06)     \\
\quad Moderator          &            &            & 0.15*      & 0.14*      \\
                         &            &            & (0.06)     & (0.06)     \\
\addlinespace
\textit{{Interaction}} \\
\quad IV $\times$ Mod    &            &            &            & 0.18**     \\
                         &            &            &            & (0.06)     \\
\addlinespace
$R^2$                    & 0.02       & 0.10       & 0.12       & 0.15       \\
$\Delta R^2$             &            & 0.08***    & 0.02*      & 0.03**     \\
$F$                      & 2.45       & 9.12***    & 8.45***    & 8.78***    \\
\bottomrule
\end{{tabular}}
\begin{{tablenotes}}[flushleft]
\small
\item \textit{{Note.}} $N$ = 250. Standardized coefficients reported with standard errors in parentheses.
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{{tablenotes}}
\end{{threeparttable}}
\end{{table}}
"#,
        style.journal.full_name()
    )
}

fn hypothesis_table_template(style: &JournalStyle) -> String {
    format!(
        r#"% Hypothesis Results Summary - {} Style

\begin{{table}}[htbp]
\centering
\caption{{Summary of Hypothesis Tests}}
\label{{tab:hypotheses}}
\begin{{threeparttable}}
\begin{{tabular}}{{@{{}}clcl@{{}}}}
\toprule
Hypothesis & Prediction & Result & Support \\
\midrule
H1  & IV $\rightarrow$ DV (+)           & $\beta$ = 0.28*** & Supported \\
H2  & Mediator mediates IV--DV          & Indirect = 0.12** & Supported \\
H3  & Moderator strengthens IV--DV (+)  & $\beta$ = 0.18**  & Supported \\
H4a & Control condition effect          & $\beta$ = 0.05    & Not supported \\
H4b & Treatment condition effect        & $\beta$ = 0.22**  & Supported \\
\bottomrule
\end{{tabular}}
\begin{{tablenotes}}[flushleft]
\small
\item \textit{{Note.}} IV = independent variable; DV = dependent variable.
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{{tablenotes}}
\end{{threeparttable}}
\end{{table}}
"#,
        style.journal.full_name()
    )
}

fn theoretical_model_template(style: &JournalStyle) -> String {
    let _ = style.figure_style.allow_color; // Reserved for future color support
    let color = "black";

    format!(
        r#"% Theoretical Model Figure - {} Style
% Place at end of manuscript after tables

\begin{{figure}}[htbp]
\centering
\begin{{tikzpicture}}[
    node distance=3cm,
    box/.style={{
        rectangle,
        draw={color},
        thick,
        minimum width=2.5cm,
        minimum height=1cm,
        align=center,
        font=\small
    }},
    arrow/.style={{
        ->,
        thick,
        >=stealth,
        draw={color}
    }}
]

% Nodes
\node[box] (iv) {{Independent\\Variable}};
\node[box, right of=iv] (med) {{Mediator}};
\node[box, right of=med] (dv) {{Dependent\\Variable}};
\node[box, below of=med, yshift=1cm] (mod) {{Moderator}};

% Arrows with hypothesis labels
\draw[arrow] (iv) -- node[above] {{H1 (+)}} (med);
\draw[arrow] (med) -- node[above] {{H2 (+)}} (dv);
\draw[arrow] (iv) to[bend left=30] node[above] {{H3 (+)}} (dv);
\draw[arrow] (mod) -- node[right] {{H4}} (med);

\end{{tikzpicture}}
\caption{{Theoretical Model}}
\label{{fig:theoretical-model}}
\begin{{minipage}}{{0.9\textwidth}}
\small
\textit{{Note.}} Hypothesized relationships shown with expected direction of effects in parentheses.
\end{{minipage}}
\end{{figure}}
"#,
        style.journal.full_name(),
        color = color
    )
}

fn empirical_model_template(style: &JournalStyle) -> String {
    let _ = style.figure_style.allow_color; // Reserved for future color support
    let color = "black";

    format!(
        r#"% Empirical Model Figure - {} Style
% Shows path coefficients from structural equation modeling

\begin{{figure}}[htbp]
\centering
\begin{{tikzpicture}}[
    node distance=3.5cm,
    box/.style={{
        rectangle,
        draw={color},
        thick,
        minimum width=2.5cm,
        minimum height=1cm,
        align=center,
        font=\small
    }},
    arrow/.style={{
        ->,
        thick,
        >=stealth,
        draw={color}
    }}
]

% Nodes
\node[box] (iv) {{Independent\\Variable}};
\node[box, right of=iv] (med) {{Mediator}};
\node[box, right of=med] (dv) {{Dependent\\Variable}};

% Arrows with path coefficients
\draw[arrow] (iv) -- node[above] {{.35***}} (med);
\draw[arrow] (med) -- node[above] {{.28**}} (dv);
\draw[arrow] (iv) to[bend left=25] node[above] {{.12}} (dv);

% Fit indices below
\node[below of=med, yshift=1.5cm, font=\small] {{
    $\chi^2$(df) = 125.4(50), CFI = .96, TLI = .95, RMSEA = .05, SRMR = .04
}};

\end{{tikzpicture}}
\caption{{Structural Equation Model Results}}
\label{{fig:sem-results}}
\begin{{minipage}}{{0.9\textwidth}}
\small
\textit{{Note.}} Standardized path coefficients shown. * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{{minipage}}
\end{{figure}}
"#,
        style.journal.full_name(),
        color = color
    )
}

fn bar_chart_template(style: &JournalStyle) -> String {
    let color_scheme = if style.figure_style.allow_color {
        "ybar, bar width=0.5cm, fill=blue!60"
    } else {
        "ybar, bar width=0.5cm, fill=black!40"
    };

    format!(
        r#"% Bar Chart - {} Style

\begin{{figure}}[htbp]
\centering
\begin{{tikzpicture}}
\begin{{axis}}[
    {color_scheme},
    width=10cm,
    height=7cm,
    xlabel={{Condition}},
    ylabel={{Dependent Variable}},
    symbolic x coords={{Control, Treatment 1, Treatment 2}},
    xtick=data,
    ymin=0,
    ymax=6,
    nodes near coords,
    nodes near coords align={{vertical}},
    every node near coord/.append style={{font=\small}},
    error bars/y dir=both,
    error bars/y explicit,
]
\addplot+ [
    error bars/.cd,
    y dir=both,
    y explicit
] coordinates {{
    (Control, 3.2) +- (0, 0.3)
    (Treatment 1, 4.1) +- (0, 0.35)
    (Treatment 2, 4.8) +- (0, 0.28)
}};
\end{{axis}}
\end{{tikzpicture}}
\caption{{Mean Scores by Condition}}
\label{{fig:bar-chart}}
\begin{{minipage}}{{0.9\textwidth}}
\small
\textit{{Note.}} Error bars represent standard errors. $N$ = 250.
\end{{minipage}}
\end{{figure}}
"#,
        style.journal.full_name(),
        color_scheme = color_scheme
    )
}

fn line_graph_template(style: &JournalStyle) -> String {
    let line_style = if style.figure_style.allow_color {
        "mark=*, blue, thick"
    } else {
        "mark=*, black, thick"
    };

    format!(
        r#"% Line Graph - {} Style

\begin{{figure}}[htbp]
\centering
\begin{{tikzpicture}}
\begin{{axis}}[
    width=10cm,
    height=7cm,
    xlabel={{Time Period}},
    ylabel={{Dependent Variable}},
    xmin=0, xmax=5,
    ymin=0, ymax=6,
    xtick={{1,2,3,4}},
    xticklabels={{T1, T2, T3, T4}},
    legend pos=north west,
    grid=major,
    grid style={{dashed, gray!30}},
]

\addplot[{line_style}] coordinates {{
    (1, 2.5)
    (2, 3.2)
    (3, 4.1)
    (4, 4.8)
}};
\addlegendentry{{Treatment}}

\addplot[mark=square*, black!60, thick, dashed] coordinates {{
    (1, 2.4)
    (2, 2.6)
    (3, 2.8)
    (4, 3.0)
}};
\addlegendentry{{Control}}

\end{{axis}}
\end{{tikzpicture}}
\caption{{Changes Over Time by Condition}}
\label{{fig:line-graph}}
\begin{{minipage}}{{0.9\textwidth}}
\small
\textit{{Note.}} T1--T4 represent measurement occasions at baseline and 3, 6, and 12 months post-intervention.
\end{{minipage}}
\end{{figure}}
"#,
        style.journal.full_name(),
        line_style = line_style
    )
}

fn scatter_plot_template(style: &JournalStyle) -> String {
    let point_style = if style.figure_style.allow_color {
        "only marks, mark=*, mark size=2pt, blue!70"
    } else {
        "only marks, mark=*, mark size=2pt, black!70"
    };

    format!(
        r#"% Scatter Plot - {} Style

\begin{{figure}}[htbp]
\centering
\begin{{tikzpicture}}
\begin{{axis}}[
    width=10cm,
    height=8cm,
    xlabel={{Independent Variable}},
    ylabel={{Dependent Variable}},
    xmin=1, xmax=7,
    ymin=1, ymax=7,
    grid=major,
    grid style={{dashed, gray!30}},
]

% Sample scatter points
\addplot[{point_style}] coordinates {{
    (1.5, 2.1) (2.0, 2.8) (2.3, 3.1) (2.8, 3.5) (3.0, 3.2)
    (3.2, 4.0) (3.5, 3.8) (3.8, 4.2) (4.0, 4.5) (4.2, 4.1)
    (4.5, 4.8) (4.8, 5.0) (5.0, 5.2) (5.2, 5.5) (5.5, 5.3)
    (5.8, 5.8) (6.0, 5.9) (6.2, 6.1) (6.5, 6.3)
}};

% Regression line
\addplot[black, thick, domain=1:7] {{0.8*x + 1.2}};

% R-squared annotation
\node at (axis cs:2,6) {{$r$ = .72***}};

\end{{axis}}
\end{{tikzpicture}}
\caption{{Relationship Between Independent and Dependent Variables}}
\label{{fig:scatter}}
\begin{{minipage}}{{0.9\textwidth}}
\small
\textit{{Note.}} $N$ = 250. Line represents best-fit linear regression. *** $p$ < .001.
\end{{minipage}}
\end{{figure}}
"#,
        style.journal.full_name(),
        point_style = point_style
    )
}

fn mediation_model_template(style: &JournalStyle) -> String {
    let _ = style.figure_style.allow_color; // Reserved for future color support
    let color = "black";

    format!(
        r#"% Mediation Model Figure - {} Style
% Shows direct and indirect effects

\begin{{figure}}[htbp]
\centering
\begin{{tikzpicture}}[
    node distance=4cm,
    box/.style={{
        rectangle,
        draw={color},
        thick,
        minimum width=2.8cm,
        minimum height=1.2cm,
        align=center,
        font=\small
    }},
    arrow/.style={{
        ->,
        thick,
        >=stealth,
        draw={color}
    }}
]

% Nodes
\node[box] (x) {{Independent\\Variable (X)}};
\node[box, above right of=x, xshift=1cm] (m) {{Mediator (M)}};
\node[box, below right of=m, xshift=1cm] (y) {{Dependent\\Variable (Y)}};

% Paths
\draw[arrow] (x) -- node[above, sloped] {{$a$ = .42***}} (m);
\draw[arrow] (m) -- node[above, sloped] {{$b$ = .35***}} (y);
\draw[arrow] (x) -- node[below] {{$c'$ = .12 (ns)}} (y);

% Effect summary
\node[below of=y, yshift=2cm, xshift=-2cm, align=left, font=\small] {{
    Direct effect ($c'$): .12 (ns)\\
    Indirect effect ($a \times b$): .15**\\
    Total effect ($c$): .27***\\
    Proportion mediated: 55\%
}};

\end{{tikzpicture}}
\caption{{Mediation Analysis Results}}
\label{{fig:mediation}}
\begin{{minipage}}{{0.9\textwidth}}
\small
\textit{{Note.}} Unstandardized coefficients shown. Indirect effect tested using bootstrapping (10,000 samples). 95\% CI [.08, .24]. ns = not significant. ** $p$ < .01. *** $p$ < .001.
\end{{minipage}}
\end{{figure}}
"#,
        style.journal.full_name(),
        color = color
    )
}

fn moderation_plot_template(style: &JournalStyle) -> String {
    let (high_style, low_style) = if style.figure_style.allow_color {
        ("mark=*, blue, thick", "mark=square*, red, thick, dashed")
    } else {
        (
            "mark=*, black, thick",
            "mark=square*, black!50, thick, dashed",
        )
    };

    format!(
        r#"% Moderation Plot - {} Style
% Simple slopes analysis visualization

\begin{{figure}}[htbp]
\centering
\begin{{tikzpicture}}
\begin{{axis}}[
    width=10cm,
    height=7cm,
    xlabel={{Independent Variable}},
    ylabel={{Dependent Variable}},
    xmin=1, xmax=7,
    ymin=1, ymax=7,
    xtick={{1,2,3,4,5,6,7}},
    xticklabels={{-3SD, -2SD, -1SD, Mean, +1SD, +2SD, +3SD}},
    legend pos=north west,
    legend style={{font=\small}},
]

% High moderator (+1 SD)
\addplot[{high_style}] coordinates {{
    (1, 2.0)
    (4, 4.0)
    (7, 6.0)
}};
\addlegendentry{{High Moderator (+1 SD)}}

% Low moderator (-1 SD)
\addplot[{low_style}] coordinates {{
    (1, 2.5)
    (4, 3.2)
    (7, 3.9)
}};
\addlegendentry{{Low Moderator (-1 SD)}}

\end{{axis}}
\end{{tikzpicture}}
\caption{{Interaction Effect of Independent Variable and Moderator on Dependent Variable}}
\label{{fig:moderation}}
\begin{{minipage}}{{0.9\textwidth}}
\small
\textit{{Note.}} Simple slopes: High moderator: $b$ = 0.50, $p$ < .001; Low moderator: $b$ = 0.18, $p$ = .12 (ns).
\end{{minipage}}
\end{{figure}}
"#,
        style.journal.full_name(),
        high_style = high_style,
        low_style = low_style
    )
}

fn interaction_plot_template(style: &JournalStyle) -> String {
    let color_scheme = if style.figure_style.allow_color {
        ("blue!70", "red!70")
    } else {
        ("black!70", "black!30")
    };

    format!(
        r#"% Interaction Plot - {} Style
% 2x2 factorial design visualization

\begin{{figure}}[htbp]
\centering
\begin{{tikzpicture}}
\begin{{axis}}[
    width=10cm,
    height=7cm,
    xlabel={{Factor A}},
    ylabel={{Dependent Variable}},
    xmin=-0.5, xmax=1.5,
    ymin=2, ymax=6,
    xtick={{0,1}},
    xticklabels={{Low, High}},
    legend pos=north west,
    legend style={{font=\small}},
    ybar=0pt,
    bar width=0.8cm,
    enlarge x limits=0.5,
]

% Factor B Low
\addplot[fill={color_0}, draw=black] coordinates {{
    (0, 3.2)
    (1, 3.8)
}};
\addlegendentry{{Factor B: Low}}

% Factor B High
\addplot[fill={color_1}, draw=black] coordinates {{
    (0, 3.5)
    (1, 5.2)
}};
\addlegendentry{{Factor B: High}}

\end{{axis}}
\end{{tikzpicture}}
\caption{{Interaction Between Factor A and Factor B}}
\label{{fig:interaction}}
\begin{{minipage}}{{0.9\textwidth}}
\small
\textit{{Note.}} Error bars omitted for clarity. Main effect of Factor A: $F$(1, 246) = 12.45, $p$ < .001. Main effect of Factor B: $F$(1, 246) = 8.32, $p$ < .01. Interaction: $F$(1, 246) = 15.67, $p$ < .001.
\end{{minipage}}
\end{{figure}}
"#,
        style.journal.full_name(),
        color_0 = color_scheme.0,
        color_1 = color_scheme.1
    )
}

/// Generate a complete example document with all templates for a journal
pub fn generate_example_document(journal: Journal) -> String {
    let preamble = get_preamble(journal);
    let style = JournalStyle::for_journal(journal);

    format!(
        r#"\documentclass[12pt]{{article}}

{preamble}

\title{{Example Tables and Figures for {journal_name}}}
\author{{Your Name}}
\date{{\today}}

\begin{{document}}

\maketitle

\section{{Introduction}}

This document provides example templates for tables and figures formatted according to the style guidelines of \textit{{{journal_name}}}.

\section{{Methods}}

% Insert Table 1 about here
% Insert Table 2 about here

\section{{Results}}

% Insert Table 3 about here
% Insert Figure 1 about here
% Insert Figure 2 about here

\section{{Discussion}}

% Insert Table 4 about here

%% ============================================
%% TABLES AND FIGURES (place at end of manuscript)
%% ============================================

\clearpage

{table1}

\clearpage

{table2}

\clearpage

{table3}

\clearpage

{table4}

\clearpage

{figure1}

\clearpage

{figure2}

\clearpage

{figure3}

\clearpage

{figure4}

\end{{document}}
"#,
        preamble = preamble,
        journal_name = journal.full_name(),
        table1 = descriptive_stats_template(&style),
        table2 = correlation_matrix_template(&style),
        table3 = regression_table_template(&style),
        table4 = hypothesis_table_template(&style),
        figure1 = theoretical_model_template(&style),
        figure2 = mediation_model_template(&style),
        figure3 = moderation_plot_template(&style),
        figure4 = bar_chart_template(&style),
    )
}
