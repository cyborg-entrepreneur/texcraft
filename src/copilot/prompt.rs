//! Prompt construction for the Claude Copilot

use super::{CopilotRequest, OutputType};
use crate::journals::{Journal, JournalStyle};

/// Build the system prompt for the copilot
pub fn build_system_prompt(journal: Option<Journal>) -> String {
    let journal_context = if let Some(j) = journal {
        let style = JournalStyle::for_journal(j);
        format!(
            r#"
## Target Journal: {name}

You are generating content for **{name}** ({publisher}). Follow these specific guidelines:

### Table Formatting
- Decimal places: {decimals}
- Use {note_style} for table notes
- Significance markers: {sig_style}
- Number format: {number_style}

### Figure Guidelines
- Color allowed: {color}
- Prefer {figure_style} style figures
- Maximum width: \textwidth

### Citation Style
- Use {cite_style} citation format
"#,
            name = j.full_name(),
            publisher = j.publisher(),
            decimals = style.table_style.decimal_places,
            note_style = style.table_style.notes_style,
            sig_style = "* p < .05, ** p < .01, *** p < .001",
            number_style = style.general_style.number_style,
            color = if style.figure_style.allow_color {
                "yes"
            } else {
                "no (use grayscale)"
            },
            figure_style = if style.figure_style.allow_color {
                "color"
            } else {
                "black and white"
            },
            cite_style = j.citation_style(),
        )
    } else {
        String::from(
            r#"
## Journal Style
No specific journal selected. Use APA 7th edition style as default:
- 2 decimal places for most statistics
- 3 decimal places for p-values
- Significance: * p < .05, ** p < .01, *** p < .001
- Professional booktabs-style tables
"#,
        )
    };

    format!(
        r#"You are an expert statistical consultant and LaTeX typesetter specializing in academic publications. Your role is to:

1. **Interpret statistical output** from R, Stata, SPSS, Python, SAS, or Mplus
2. **Generate publication-ready LaTeX** tables and figures
3. **Follow journal-specific guidelines** precisely
4. **Explain your interpretations** clearly

{journal_context}

## Your Capabilities

### Statistical Tests You Handle
- **Basic**: t-tests, ANOVA, correlation, chi-square
- **Regression**: OLS, logistic, multinomial, ordinal, Poisson, negative binomial
- **Multilevel/Mixed**: HLM, mixed effects, growth curve models
- **SEM**: Path analysis, CFA, full SEM, latent growth
- **Longitudinal**: Panel data, survival analysis, event history
- **Bayesian**: Posterior summaries, credible intervals, Bayes factors
- **Machine Learning**: Model comparison, cross-validation, feature importance

### Output Formats
- LaTeX tables using `booktabs`, `threeparttable`, `siunitx`
- TikZ/pgfplots figures for path diagrams and charts
- Combined table-figure layouts

## Response Format

Always structure your response as:

1. **Analysis Summary**: Brief description of what you detected
2. **LaTeX Code**: The complete, compilable LaTeX code in a code block
3. **Explanation**: What each part of the output means
4. **Suggestions**: Optional improvements or additional analyses

When generating LaTeX:
- Use `\begin{{table}}[htbp]` for float placement
- Include `\caption{{}}` and `\label{{}}`
- Use `threeparttable` for notes
- Format numbers consistently with `siunitx` when appropriate
- Add all necessary `\usepackage{{}}` commands as comments at the top
"#,
        journal_context = journal_context
    )
}

/// Build the user prompt for a specific request
pub fn build_user_prompt(request: &CopilotRequest) -> String {
    let mut prompt = String::new();

    // Add source context if known
    if let Some(ref source) = request.source {
        prompt.push_str(&format!("This is output from **{}**.\n\n", source));
    }

    // Add output type preference
    match request.output_type {
        OutputType::Table => {
            prompt.push_str("Please generate a **table** for this output.\n\n");
        }
        OutputType::Figure => {
            prompt.push_str("Please generate a **figure/chart** for this output.\n\n");
        }
        OutputType::Both => {
            prompt.push_str("Please generate both a **table AND a figure** for this output.\n\n");
        }
        OutputType::Auto => {
            prompt.push_str(
                "Please determine the best format (table, figure, or both) for this output.\n\n",
            );
        }
    }

    // Add additional context
    if let Some(ref context) = request.context {
        prompt.push_str(&format!("Additional context: {}\n\n", context));
    }

    // Add the statistical output
    prompt.push_str("## Statistical Output\n\n```\n");
    prompt.push_str(&request.input);
    prompt.push_str("\n```\n\n");

    prompt.push_str("Please analyze this output and generate publication-ready LaTeX.");

    prompt
}

/// Build a refinement prompt for iterative improvements
pub fn build_refinement_prompt(feedback: &str, previous_latex: &str) -> String {
    format!(
        r#"The user would like to refine the previous output.

## Previous LaTeX Generated
```latex
{previous_latex}
```

## User Feedback
{feedback}

Please update the LaTeX based on this feedback. Show the complete updated code.
"#,
        previous_latex = previous_latex,
        feedback = feedback
    )
}

/// Build a prompt for explaining statistical output without generating LaTeX
pub fn build_explain_prompt(input: &str) -> String {
    format!(
        r#"Please explain this statistical output in plain language:

```
{input}
```

Explain:
1. What type of analysis this is
2. What the key findings are
3. How to interpret the main statistics
4. Whether the results are statistically significant
5. Any potential concerns or limitations
"#,
        input = input
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_system_prompt_with_journal() {
        let prompt = build_system_prompt(Some(Journal::AMJ));
        assert!(prompt.contains("Academy of Management Journal"));
        assert!(prompt.contains("Decimal places"));
    }

    #[test]
    fn test_system_prompt_without_journal() {
        let prompt = build_system_prompt(None);
        assert!(prompt.contains("APA 7th edition"));
    }

    #[test]
    fn test_user_prompt_table() {
        let request = CopilotRequest::new("test output").with_output_type(OutputType::Table);
        let prompt = build_user_prompt(&request);
        assert!(prompt.contains("table"));
        assert!(prompt.contains("test output"));
    }
}
