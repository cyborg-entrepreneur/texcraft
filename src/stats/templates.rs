//! Template implementations for statistical tables

#![allow(dead_code)]

use super::AnalysisType;
use crate::journals::Journal;
use std::collections::HashMap;

/// Values to fill into a template
#[derive(Debug, Clone, Default)]
pub struct TemplateValues {
    /// Key-value pairs for simple substitution
    pub values: HashMap<String, String>,
    /// Rows of data (for tables with multiple rows)
    pub rows: Vec<HashMap<String, String>>,
    /// Optional title/caption
    pub title: Option<String>,
    /// Optional notes
    pub notes: Option<String>,
}

impl TemplateValues {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: &str, value: impl Into<String>) -> &mut Self {
        self.values.insert(key.to_string(), value.into());
        self
    }

    pub fn add_row(&mut self, row: HashMap<String, String>) -> &mut Self {
        self.rows.push(row);
        self
    }

    pub fn with_title(&mut self, title: impl Into<String>) -> &mut Self {
        self.title = Some(title.into());
        self
    }

    pub fn with_notes(&mut self, notes: impl Into<String>) -> &mut Self {
        self.notes = Some(notes.into());
        self
    }
}

/// Get a template for the given analysis type
pub fn get_template(analysis: AnalysisType, journal: Option<Journal>) -> String {
    let decimal_places = journal
        .map(|j| {
            crate::journals::JournalStyle::for_journal(j)
                .table_style
                .decimal_places
        })
        .unwrap_or(2);

    match analysis {
        // Basic
        AnalysisType::Descriptive => descriptive_template(decimal_places),
        AnalysisType::Correlation => correlation_template(decimal_places),
        AnalysisType::TTest => ttest_template(decimal_places),
        AnalysisType::Anova => anova_template(decimal_places),
        AnalysisType::Reliability => reliability_template(decimal_places),
        AnalysisType::ChiSquare => chisquare_template(decimal_places),
        // Regression
        AnalysisType::Regression => regression_template(decimal_places),
        AnalysisType::RegressionMulti => regression_multi_template(decimal_places),
        AnalysisType::Logistic => logistic_template(decimal_places),
        AnalysisType::OrderedLogit => ordered_logit_template(decimal_places),
        AnalysisType::Multinomial => multinomial_template(decimal_places),
        AnalysisType::Poisson => poisson_template(decimal_places),
        AnalysisType::NegativeBinomial => negbin_template(decimal_places),
        AnalysisType::ZeroInflated => zero_inflated_template(decimal_places),
        AnalysisType::Tobit => tobit_template(decimal_places),
        AnalysisType::FractionalLogit => fractional_logit_template(decimal_places),
        AnalysisType::QuantileRegression => quantile_regression_template(decimal_places),
        // Panel
        AnalysisType::FixedEffects => fixed_effects_template(decimal_places),
        AnalysisType::RandomEffects => random_effects_template(decimal_places),
        AnalysisType::HausmanTest => hausman_template(decimal_places),
        AnalysisType::DynamicGmm => gmm_template(decimal_places),
        AnalysisType::DiffInDiff => did_template(decimal_places),
        AnalysisType::Gee => gee_template(decimal_places),
        // Causal
        AnalysisType::InstrumentalVariables => iv_template(decimal_places),
        AnalysisType::HeckmanSelection => heckman_template(decimal_places),
        AnalysisType::PropensityScore => psm_template(decimal_places),
        AnalysisType::RegressionDiscontinuity => rdd_template(decimal_places),
        AnalysisType::TreatmentEffects => treatment_effects_template(decimal_places),
        // Survival
        AnalysisType::CoxHazard => cox_template(decimal_places),
        AnalysisType::KaplanMeier => kaplan_meier_template(decimal_places),
        AnalysisType::ParametricSurvival => parametric_survival_template(decimal_places),
        AnalysisType::CompetingRisks => competing_risks_template(decimal_places),
        AnalysisType::DiscreteHazard => discrete_hazard_template(decimal_places),
        // Multilevel/SEM
        AnalysisType::Multilevel => multilevel_template(decimal_places),
        AnalysisType::Cfa => cfa_template(decimal_places),
        AnalysisType::Sem => sem_template(decimal_places),
        AnalysisType::Mediation => mediation_template(decimal_places),
        AnalysisType::Moderation => moderation_template(decimal_places),
        AnalysisType::LatentClass => latent_class_template(decimal_places),
        // Meta
        AnalysisType::MetaAnalysis => meta_analysis_template(decimal_places),
        AnalysisType::RobustnessChecks => robustness_template(decimal_places),
        AnalysisType::ModelComparison => model_comparison_template(decimal_places),
    }
}

/// Fill a template with actual values
pub fn fill_template(
    analysis: AnalysisType,
    journal: Option<Journal>,
    values: &TemplateValues,
) -> String {
    let mut template = get_template(analysis, journal);

    // Replace title if provided
    if let Some(ref title) = values.title {
        template = template.replace("{{TITLE}}", title);
    }

    // Replace notes if provided
    if let Some(ref notes) = values.notes {
        template = template.replace("{{NOTES}}", notes);
    }

    // Replace simple key-value pairs
    for (key, value) in &values.values {
        let placeholder = format!("{{{{{}}}}}", key);
        template = template.replace(&placeholder, value);
    }

    template
}

fn descriptive_template(dp: u8) -> String {
    format!(
        r#"% Descriptive Statistics Table
% Required packages: booktabs, threeparttable

\begin{{table}}[htbp]
\centering
\begin{{threeparttable}}
\caption{{{{TITLE}}}}
\label{{tab:descriptive}}
\begin{{tabular}}{{@{{}}lrrrrr@{{}}}}
\toprule
Variable & $N$ & Mean & SD & Min & Max \\
\midrule
% === EDIT YOUR DATA BELOW ===
Variable 1       & 250 & 3.45 & 1.{dp:0>2} & 1.00 & 7.00 \\
Variable 2       & 250 & 4.12 & 0.98 & 1.00 & 7.00 \\
Variable 3       & 248 & 3.89 & 1.15 & 1.00 & 7.00 \\
% === ADD MORE ROWS AS NEEDED ===
\bottomrule
\end{{tabular}}
\begin{{tablenotes}}[flushleft]
\small
\item \textit{{Note.}} {{NOTES}}
\end{{tablenotes}}
\end{{threeparttable}}
\end{{table}}"#,
        dp = dp
    )
}

fn correlation_template(dp: u8) -> String {
    format!(
        r#"% Correlation Matrix
% Required packages: booktabs, threeparttable

\begin{{table}}[htbp]
\centering
\begin{{threeparttable}}
\caption{{{{TITLE}}}}
\label{{tab:correlations}}
\begin{{tabular}}{{@{{}}lcccccc@{{}}}}
\toprule
Variable & 1 & 2 & 3 & 4 & 5 & 6 \\
\midrule
% === EDIT YOUR DATA BELOW ===
1. Variable One   & --     &        &        &        &        &      \\
2. Variable Two   & .32*** & --     &        &        &        &      \\
3. Variable Three & .18**  & .45*** & --     &        &        &      \\
4. Variable Four  & .09    & .23*** & .56*** & --     &        &      \\
5. Variable Five  & .41*** & .12*   & .34*** & .28*** & --     &      \\
6. Variable Six   & .22*** & .38*** & .19**  & .44*** & .31*** & --   \\
\midrule
Mean              & 3.45   & 4.12   & 3.89   & 4.56   & 3.78   & 4.01 \\
SD                & 1.{dp:0>2}   & 0.98   & 1.15   & 1.03   & 0.89   & 1.12 \\
\bottomrule
\end{{tabular}}
\begin{{tablenotes}}[flushleft]
\small
\item \textit{{Note.}} $N$ = 250. {{NOTES}}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{{tablenotes}}
\end{{threeparttable}}
\end{{table}}"#,
        dp = dp
    )
}

fn ttest_template(_dp: u8) -> String {
    r#"% T-Test Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:ttest}
\begin{tabular}{@{}lcccccccc@{}}
\toprule
 & \multicolumn{2}{c}{Group 1} & \multicolumn{2}{c}{Group 2} & & & & \\
\cmidrule(lr){2-3} \cmidrule(lr){4-5}
Variable & $M$ & $SD$ & $M$ & $SD$ & $t$ & $df$ & $p$ & $d$ \\
\midrule
% === EDIT YOUR DATA BELOW ===
Outcome 1 & 4.25 & 1.12 & 3.67 & 1.08 & 3.45 & 198 & .001 & 0.52 \\
Outcome 2 & 3.89 & 0.98 & 3.92 & 1.01 & -0.21 & 198 & .834 & 0.03 \\
Outcome 3 & 5.12 & 1.34 & 4.45 & 1.28 & 3.56 & 198 & <.001 & 0.51 \\
% === ADD MORE ROWS AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Group 1 $n$ = 100; Group 2 $n$ = 100. $d$ = Cohen's $d$ effect size. {NOTES}
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

fn anova_template(_dp: u8) -> String {
    r#"% ANOVA Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:anova}
\begin{tabular}{@{}lrrrrrl@{}}
\toprule
Source & $SS$ & $df$ & $MS$ & $F$ & $p$ & $\eta^2$ \\
\midrule
% === EDIT YOUR DATA BELOW ===
Between groups   & 234.56 & 2   & 117.28 & 12.45 & <.001 & .09 \\
\quad Group A vs B & 156.23 & 1 & 156.23 & 16.59 & <.001 & .06 \\
\quad Group A vs C & 78.33  & 1 & 78.33  & 8.31  & .004  & .03 \\
Within groups    & 2345.67 & 249 & 9.42  &       &       &     \\
Total            & 2580.23 & 251 &        &       &       &     \\
% === MODIFY AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 252. $\eta^2$ = eta-squared effect size. {NOTES}
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

fn regression_template(_dp: u8) -> String {
    r#"% Regression Results (Single Model)
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:regression}
\begin{tabular}{@{}lcccc@{}}
\toprule
Variable & $B$ & $SE$ & $\beta$ & $p$ \\
\midrule
% === EDIT YOUR DATA BELOW ===
(Intercept)          & 2.35  & 0.41 &        & <.001 \\
\addlinespace
\textit{Control variables} \\
\quad Control 1      & 0.08  & 0.05 & .07    & .112  \\
\quad Control 2      & 0.12  & 0.05 & .11*   & .018  \\
\addlinespace
\textit{Predictor variables} \\
\quad Predictor 1    & 0.45  & 0.07 & .31*** & <.001 \\
\quad Predictor 2    & 0.23  & 0.08 & .15**  & .004  \\
\quad Predictor 3    & -0.12 & 0.06 & -.09   & .052  \\
\midrule
$R^2$                & \multicolumn{4}{c}{.38} \\
Adjusted $R^2$       & \multicolumn{4}{c}{.36} \\
$F$                  & \multicolumn{4}{c}{24.56***} \\
% === MODIFY AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 250. $B$ = unstandardized coefficient; $\beta$ = standardized coefficient. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn regression_multi_template(_dp: u8) -> String {
    r#"% Regression Results (Multiple Models)
% Required packages: booktabs, threeparttable, siunitx

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:regression-multi}
\begin{tabular}{@{}lcccc@{}}
\toprule
 & Model 1 & Model 2 & Model 3 & Model 4 \\
Variable & $\beta$ & $\beta$ & $\beta$ & $\beta$ \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textit{Control variables} \\
\quad Control 1           & .08       & .07       & .06       & .05       \\
                          & (.05)     & (.05)     & (.05)     & (.05)     \\
\quad Control 2           & .12*      & .11*      & .10       & .09       \\
                          & (.05)     & (.05)     & (.05)     & (.05)     \\
\addlinespace
\textit{Main effects} \\
\quad Independent var (IV) &          & .28***    & .25***    & .24***    \\
                          &           & (.06)     & (.06)     & (.06)     \\
\quad Moderator (M)       &           &           & .15*      & .14*      \\
                          &           &           & (.06)     & (.06)     \\
\addlinespace
\textit{Interaction} \\
\quad IV $\times$ M       &           &           &           & .18**     \\
                          &           &           &           & (.06)     \\
\midrule
$R^2$                     & .02       & .10       & .12       & .15       \\
$\Delta R^2$              &           & .08***    & .02*      & .03**     \\
$F$                       & 2.45      & 9.12***   & 8.45***   & 8.78***   \\
% === MODIFY AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 250. Standardized coefficients with standard errors in parentheses. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn logistic_template(_dp: u8) -> String {
    r#"% Logistic Regression Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:logistic}
\begin{tabular}{@{}lcccccc@{}}
\toprule
Variable & $B$ & $SE$ & Wald & $p$ & OR & 95\% CI \\
\midrule
% === EDIT YOUR DATA BELOW ===
(Intercept)       & -2.34 & 0.56 & 17.45 & <.001 & 0.10 & [0.03, 0.29] \\
\addlinespace
\textit{Control variables} \\
\quad Age         & 0.03  & 0.01 & 5.67  & .017  & 1.03 & [1.01, 1.05] \\
\quad Gender (F)  & 0.45  & 0.23 & 3.83  & .050  & 1.57 & [1.00, 2.46] \\
\addlinespace
\textit{Predictor variables} \\
\quad Predictor 1 & 0.78  & 0.18 & 18.78 & <.001 & 2.18 & [1.53, 3.11] \\
\quad Predictor 2 & 0.34  & 0.15 & 5.14  & .023  & 1.40 & [1.05, 1.88] \\
\midrule
\multicolumn{7}{l}{Model fit} \\
\quad $\chi^2$ (df = 5)     & \multicolumn{6}{c}{45.67***} \\
\quad Nagelkerke $R^2$      & \multicolumn{6}{c}{.23} \\
\quad Classification accuracy & \multicolumn{6}{c}{78.4\%} \\
% === MODIFY AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 250. OR = odds ratio; CI = confidence interval. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

fn multilevel_template(_dp: u8) -> String {
    r#"% Multilevel/HLM Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:mlm}
\begin{tabular}{@{}lccc@{}}
\toprule
 & Model 1 & Model 2 & Model 3 \\
 & (Null) & (Level 1) & (Full) \\
\midrule
% === FIXED EFFECTS ===
\textit{Fixed effects} \\
\quad Intercept ($\gamma_{00}$)     & 3.45*** & 3.42*** & 3.38*** \\
                                     & (0.12)  & (0.11)  & (0.10)  \\
\addlinespace
\textit{Level 1 predictors} \\
\quad L1 Predictor ($\gamma_{10}$)  &         & 0.34*** & 0.32*** \\
                                     &         & (0.06)  & (0.06)  \\
\addlinespace
\textit{Level 2 predictors} \\
\quad L2 Predictor ($\gamma_{01}$)  &         &         & 0.28**  \\
                                     &         &         & (0.09)  \\
\addlinespace
\textit{Cross-level interaction} \\
\quad L1 $\times$ L2 ($\gamma_{11}$) &        &         & 0.15*   \\
                                     &         &         & (0.07)  \\
\midrule
% === RANDOM EFFECTS ===
\textit{Random effects} \\
\quad Level 2 variance ($\tau_{00}$) & 0.45   & 0.38    & 0.31    \\
\quad Level 1 variance ($\sigma^2$)  & 1.23   & 1.05    & 1.02    \\
\quad ICC                            & .27    & .27     & .23     \\
\midrule
$-2$ Log-likelihood & 1245.6 & 1198.4 & 1178.2 \\
AIC                 & 1251.6 & 1208.4 & 1194.2 \\
$\Delta \chi^2$     &        & 47.2*** & 20.2*** \\
% === MODIFY AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Level 1 $N$ = 1,250; Level 2 $N$ = 50 groups. Standard errors in parentheses. ICC = intraclass correlation. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn cfa_template(_dp: u8) -> String {
    r#"% Confirmatory Factor Analysis Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:cfa}
\begin{tabular}{@{}llccc@{}}
\toprule
Factor & Item & $\lambda$ & $SE$ & $R^2$ \\
\midrule
% === EDIT YOUR DATA BELOW ===
Factor 1 & Item 1 & .78*** & .04 & .61 \\
         & Item 2 & .82*** & .04 & .67 \\
         & Item 3 & .75*** & .05 & .56 \\
         & Item 4 & .69*** & .05 & .48 \\
\addlinespace
Factor 2 & Item 5 & .84*** & .04 & .71 \\
         & Item 6 & .79*** & .04 & .62 \\
         & Item 7 & .71*** & .05 & .50 \\
\addlinespace
Factor 3 & Item 8 & .77*** & .04 & .59 \\
         & Item 9 & .81*** & .04 & .66 \\
         & Item 10 & .73*** & .05 & .53 \\
\midrule
\multicolumn{5}{l}{\textit{Factor correlations}} \\
\quad F1--F2 & & .45*** & .06 & \\
\quad F1--F3 & & .38*** & .07 & \\
\quad F2--F3 & & .52*** & .05 & \\
\midrule
\multicolumn{5}{l}{\textit{Model fit}} \\
\quad $\chi^2$ (df = 32) & \multicolumn{4}{c}{45.67, $p$ = .054} \\
\quad CFI / TLI          & \multicolumn{4}{c}{.98 / .97} \\
\quad RMSEA [90\% CI]    & \multicolumn{4}{c}{.04 [.00, .06]} \\
\quad SRMR               & \multicolumn{4}{c}{.03} \\
% === MODIFY AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 350. $\lambda$ = standardized factor loading. {NOTES}
\item *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

fn sem_template(_dp: u8) -> String {
    r#"% Structural Equation Model Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:sem}
\begin{tabular}{@{}lcccc@{}}
\toprule
Path & $B$ & $SE$ & $\beta$ & $p$ \\
\midrule
% === STRUCTURAL PATHS ===
\textit{Direct effects} \\
\quad IV $\rightarrow$ Mediator    & 0.45 & 0.08 & .38*** & <.001 \\
\quad Mediator $\rightarrow$ DV    & 0.52 & 0.07 & .42*** & <.001 \\
\quad IV $\rightarrow$ DV          & 0.23 & 0.09 & .18**  & .010  \\
\addlinespace
\textit{Control variables} \\
\quad Control 1 $\rightarrow$ DV   & 0.12 & 0.06 & .11*   & .045  \\
\quad Control 2 $\rightarrow$ DV   & 0.08 & 0.05 & .09    & .112  \\
\midrule
\textit{Indirect effect} \\
\quad IV $\rightarrow$ Med $\rightarrow$ DV & 0.23 & 0.05 & .16*** & <.001 \\
\quad 95\% Bootstrap CI & \multicolumn{4}{c}{[0.14, 0.34]} \\
\addlinespace
\textit{Total effect} \\
\quad IV $\rightarrow$ DV (total)  & 0.46 & 0.08 & .34*** & <.001 \\
\midrule
\multicolumn{5}{l}{\textit{Model fit}} \\
\quad $\chi^2$ (df = 48) & \multicolumn{4}{c}{62.34, $p$ = .078} \\
\quad CFI / TLI          & \multicolumn{4}{c}{.97 / .96} \\
\quad RMSEA [90\% CI]    & \multicolumn{4}{c}{.04 [.00, .06]} \\
\quad SRMR               & \multicolumn{4}{c}{.04} \\
% === MODIFY AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 300. $B$ = unstandardized; $\beta$ = standardized. Bootstrap CI based on 5,000 samples. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn mediation_template(_dp: u8) -> String {
    r#"% Mediation Analysis Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:mediation}
\begin{tabular}{@{}lcccc@{}}
\toprule
Path & $B$ & $SE$ & 95\% CI & $p$ \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textit{Total effect} \\
\quad $c$: X $\rightarrow$ Y           & 0.45 & 0.09 & [0.28, 0.62] & <.001 \\
\addlinespace
\textit{Direct effect} \\
\quad $c'$: X $\rightarrow$ Y          & 0.21 & 0.08 & [0.05, 0.37] & .010 \\
\addlinespace
\textit{Indirect effect (via M)} \\
\quad $a$: X $\rightarrow$ M           & 0.52 & 0.07 & [0.38, 0.66] & <.001 \\
\quad $b$: M $\rightarrow$ Y           & 0.46 & 0.06 & [0.34, 0.58] & <.001 \\
\quad $a \times b$                     & 0.24 & 0.05 & [0.15, 0.34] & <.001 \\
\midrule
\textit{Effect ratios} \\
\quad Indirect/Total ($a \times b / c$) & \multicolumn{4}{c}{53.3\%} \\
\quad Indirect/Direct ($a \times b / c'$) & \multicolumn{4}{c}{114.3\%} \\
% === MODIFY AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 250. Confidence intervals based on 10,000 bootstrap samples. X = independent variable; M = mediator; Y = dependent variable. {NOTES}
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn moderation_template(_dp: u8) -> String {
    r#"% Moderation/Interaction Analysis Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:moderation}
\begin{tabular}{@{}lccc@{}}
\toprule
 & Model 1 & Model 2 & Model 3 \\
Variable & $\beta$ & $\beta$ & $\beta$ \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textit{Main effects} \\
\quad X (IV)           & .35*** & .34*** & .32*** \\
                       & (.06)  & (.06)  & (.06)  \\
\quad W (Moderator)    &        & .22*** & .21*** \\
                       &        & (.06)  & (.06)  \\
\addlinespace
\textit{Interaction} \\
\quad X $\times$ W     &        &        & .18**  \\
                       &        &        & (.05)  \\
\midrule
$R^2$                  & .12    & .17    & .20    \\
$\Delta R^2$           &        & .05*** & .03**  \\
\midrule
\multicolumn{4}{l}{\textit{Simple slopes analysis}} \\
\quad W at $-$1 SD     & \multicolumn{3}{c}{$\beta$ = .14, $p$ = .045} \\
\quad W at Mean        & \multicolumn{3}{c}{$\beta$ = .32, $p$ < .001} \\
\quad W at $+$1 SD     & \multicolumn{3}{c}{$\beta$ = .50, $p$ < .001} \\
% === MODIFY AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 250. Standardized coefficients with standard errors in parentheses. Variables mean-centered before computing interaction. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn chisquare_template(_dp: u8) -> String {
    r#"% Chi-Square Test Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:chisquare}
\begin{tabular}{@{}lcccc@{}}
\toprule
 & \multicolumn{3}{c}{Category B} & \\
\cmidrule(lr){2-4}
Category A & Level 1 & Level 2 & Level 3 & Total \\
\midrule
% === EDIT YOUR DATA BELOW ===
Level 1 & 45 (38.2) & 32 (35.8) & 23 (26.0) & 100 \\
Level 2 & 28 (34.4) & 38 (32.2) & 24 (23.4) & 90 \\
Level 3 & 35 (35.4) & 30 (33.1) & 27 (24.1) & 92 \\
\midrule
Total & 108 & 100 & 74 & 282 \\
\midrule
\multicolumn{5}{l}{\textit{Test statistics}} \\
\quad $\chi^2$ (df = 4) & \multicolumn{4}{c}{5.67, $p$ = .225} \\
\quad Cramér's $V$       & \multicolumn{4}{c}{.10} \\
% === MODIFY AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 282. Expected frequencies in parentheses. {NOTES}
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

fn reliability_template(_dp: u8) -> String {
    r#"% Reliability Analysis (Cronbach's Alpha)
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:reliability}
\begin{tabular}{@{}lccccc@{}}
\toprule
Scale / Item & Items & $M$ & $SD$ & $\alpha$ & $\alpha$ if deleted \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textbf{Scale 1} & 5 & 4.12 & 0.89 & .87 & \\
\quad Item 1     &   & 4.23 & 1.12 &     & .85 \\
\quad Item 2     &   & 4.01 & 1.08 &     & .84 \\
\quad Item 3     &   & 4.15 & 0.98 &     & .85 \\
\quad Item 4     &   & 4.08 & 1.15 &     & .86 \\
\quad Item 5     &   & 4.12 & 1.05 &     & .84 \\
\addlinespace
\textbf{Scale 2} & 4 & 3.89 & 0.92 & .82 & \\
\quad Item 6     &   & 3.95 & 1.08 &     & .78 \\
\quad Item 7     &   & 3.78 & 1.12 &     & .79 \\
\quad Item 8     &   & 3.92 & 1.01 &     & .80 \\
\quad Item 9     &   & 3.91 & 1.06 &     & .77 \\
\addlinespace
\textbf{Scale 3} & 3 & 4.45 & 0.78 & .79 & \\
\quad Item 10    &   & 4.52 & 0.95 &     & .72 \\
\quad Item 11    &   & 4.38 & 0.89 &     & .74 \\
\quad Item 12    &   & 4.45 & 0.92 &     & .71 \\
% === MODIFY AS NEEDED ===
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 250. $\alpha$ = Cronbach's alpha. {NOTES}
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

// ============================================================================
// REGRESSION MODELS - Advanced
// ============================================================================

fn ordered_logit_template(_dp: u8) -> String {
    r#"% Ordered Logistic/Probit Regression Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:ordered}
\begin{tabular}{@{}lcccc@{}}
\toprule
Variable & Coef. & $SE$ & OR & 95\% CI \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textit{Predictors} \\
\quad Predictor 1    & 0.45*** & 0.12 & 1.57 & [1.24, 1.98] \\
\quad Predictor 2    & 0.23*   & 0.09 & 1.26 & [1.05, 1.50] \\
\quad Predictor 3    & -0.18   & 0.11 & 0.84 & [0.67, 1.04] \\
\addlinespace
\textit{Cut points} \\
\quad $\kappa_1$     & -1.23   & 0.34 & & \\
\quad $\kappa_2$     & 0.45    & 0.32 & & \\
\quad $\kappa_3$     & 1.89    & 0.35 & & \\
\midrule
Log-likelihood      & \multicolumn{4}{c}{-456.78} \\
$\chi^2$ (df = 3)   & \multicolumn{4}{c}{45.67***} \\
Pseudo $R^2$        & \multicolumn{4}{c}{.08} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 500. OR = odds ratio. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

fn multinomial_template(_dp: u8) -> String {
    r#"% Multinomial Logistic Regression Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:multinomial}
\begin{tabular}{@{}lcccccc@{}}
\toprule
 & \multicolumn{3}{c}{Category 2 vs. 1 (ref)} & \multicolumn{3}{c}{Category 3 vs. 1 (ref)} \\
\cmidrule(lr){2-4} \cmidrule(lr){5-7}
Variable & Coef. & $SE$ & RRR & Coef. & $SE$ & RRR \\
\midrule
% === EDIT YOUR DATA BELOW ===
Predictor 1 & 0.56** & 0.18 & 1.75 & 0.89*** & 0.21 & 2.44 \\
Predictor 2 & 0.23   & 0.15 & 1.26 & 0.45*   & 0.17 & 1.57 \\
Predictor 3 & -0.34* & 0.14 & 0.71 & -0.12   & 0.16 & 0.89 \\
Constant    & -1.23* & 0.45 &      & -2.01*** & 0.52 & \\
\midrule
Log-likelihood & \multicolumn{6}{c}{-523.45} \\
$\chi^2$ (df = 6) & \multicolumn{6}{c}{67.89***} \\
Pseudo $R^2$ & \multicolumn{6}{c}{.11} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 450. RRR = relative risk ratio. Category 1 is reference. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

fn poisson_template(_dp: u8) -> String {
    r#"% Poisson Regression Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:poisson}
\begin{tabular}{@{}lcccc@{}}
\toprule
Variable & Coef. & $SE$ & IRR & 95\% CI \\
\midrule
% === EDIT YOUR DATA BELOW ===
Predictor 1    & 0.34*** & 0.08 & 1.40 & [1.20, 1.64] \\
Predictor 2    & 0.12*   & 0.05 & 1.13 & [1.02, 1.25] \\
Predictor 3    & -0.08   & 0.06 & 0.92 & [0.82, 1.04] \\
Constant       & 1.23*** & 0.23 & 3.42 & \\
\midrule
Log-likelihood & \multicolumn{4}{c}{-678.90} \\
$\chi^2$ (df = 3) & \multicolumn{4}{c}{89.12***} \\
Pseudo $R^2$   & \multicolumn{4}{c}{.12} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 400. IRR = incidence rate ratio. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

fn negbin_template(_dp: u8) -> String {
    r#"% Negative Binomial Regression Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:negbin}
\begin{tabular}{@{}lcccc@{}}
\toprule
Variable & Coef. & $SE$ & IRR & 95\% CI \\
\midrule
% === EDIT YOUR DATA BELOW ===
Predictor 1    & 0.38*** & 0.09 & 1.46 & [1.23, 1.74] \\
Predictor 2    & 0.15**  & 0.05 & 1.16 & [1.05, 1.29] \\
Predictor 3    & -0.11   & 0.07 & 0.90 & [0.78, 1.03] \\
Constant       & 1.45*** & 0.28 & 4.26 & \\
\midrule
$\alpha$ (dispersion) & \multicolumn{4}{c}{0.45 (0.08)} \\
Log-likelihood & \multicolumn{4}{c}{-612.34} \\
$\chi^2$ (df = 3) & \multicolumn{4}{c}{78.56***} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 400. IRR = incidence rate ratio. $\alpha$ significantly different from 0 indicates overdispersion. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn zero_inflated_template(_dp: u8) -> String {
    r#"% Zero-Inflated Model Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:zeroinflated}
\begin{tabular}{@{}lcccc@{}}
\toprule
 & \multicolumn{2}{c}{Count Model} & \multicolumn{2}{c}{Inflate Model (Zero)} \\
\cmidrule(lr){2-3} \cmidrule(lr){4-5}
Variable & Coef. & IRR & Coef. & OR \\
\midrule
% === EDIT YOUR DATA BELOW ===
Predictor 1    & 0.32*** & 1.38 & -0.45** & 0.64 \\
               & (0.07)  &      & (0.15)  & \\
Predictor 2    & 0.18**  & 1.20 & -0.23   & 0.79 \\
               & (0.06)  &      & (0.12)  & \\
Predictor 3    & -0.09   & 0.91 & 0.34*   & 1.40 \\
               & (0.05)  &      & (0.14)  & \\
Constant       & 1.12*** &      & -1.56** & \\
               & (0.21)  &      & (0.45)  & \\
\midrule
Log-likelihood & \multicolumn{4}{c}{-534.67} \\
Vuong test     & \multicolumn{4}{c}{$z$ = 3.45, $p$ < .001} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 500. Standard errors in parentheses. IRR = incidence rate ratio; OR = odds ratio. Vuong test favors zero-inflated over standard model. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn tobit_template(_dp: u8) -> String {
    r#"% Tobit Regression Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:tobit}
\begin{tabular}{@{}lccc@{}}
\toprule
Variable & Coef. & $SE$ & Marginal Effect \\
\midrule
% === EDIT YOUR DATA BELOW ===
Predictor 1    & 0.56*** & 0.12 & 0.42*** \\
Predictor 2    & 0.23**  & 0.08 & 0.17** \\
Predictor 3    & -0.15   & 0.09 & -0.11 \\
Constant       & -1.23** & 0.45 & \\
\midrule
$\sigma$       & \multicolumn{3}{c}{1.45 (0.08)} \\
Log-likelihood & \multicolumn{3}{c}{-456.78} \\
$\chi^2$ (df = 3) & \multicolumn{3}{c}{45.67***} \\
Left-censored  & \multicolumn{3}{c}{125 obs at 0} \\
Uncensored     & \multicolumn{3}{c}{375 obs} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 500. Marginal effects computed at means. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

fn fractional_logit_template(_dp: u8) -> String {
    r#"% Fractional Logit Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:fractional}
\begin{tabular}{@{}lccc@{}}
\toprule
Variable & Coef. & $SE$ & Marginal Effect \\
\midrule
% === EDIT YOUR DATA BELOW ===
Predictor 1    & 0.78*** & 0.18 & 0.12*** \\
Predictor 2    & 0.34**  & 0.12 & 0.05** \\
Predictor 3    & -0.21   & 0.14 & -0.03 \\
Constant       & -0.89** & 0.32 & \\
\midrule
Log-pseudolikelihood & \multicolumn{3}{c}{-234.56} \\
$\chi^2$ (df = 3) & \multicolumn{3}{c}{34.89***} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 300. Robust standard errors. Marginal effects at means. DV bounded [0,1]. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn quantile_regression_template(_dp: u8) -> String {
    r#"% Quantile Regression Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:quantile}
\begin{tabular}{@{}lccccc@{}}
\toprule
 & \multicolumn{5}{c}{Quantile} \\
\cmidrule(lr){2-6}
Variable & Q10 & Q25 & Q50 & Q75 & Q90 \\
\midrule
% === EDIT YOUR DATA BELOW ===
Predictor 1 & 0.23*  & 0.34** & 0.45*** & 0.52*** & 0.61*** \\
            & (0.11) & (0.10) & (0.09)  & (0.11)  & (0.14)  \\
Predictor 2 & 0.12   & 0.15*  & 0.18**  & 0.21**  & 0.19*   \\
            & (0.08) & (0.07) & (0.06)  & (0.07)  & (0.09)  \\
Predictor 3 & -0.08  & -0.11  & -0.15*  & -0.19** & -0.25** \\
            & (0.07) & (0.06) & (0.06)  & (0.07)  & (0.09)  \\
Constant    & 1.23** & 2.45*** & 3.67*** & 4.89*** & 5.78*** \\
            & (0.34) & (0.28) & (0.25)  & (0.31)  & (0.42)  \\
\midrule
Pseudo $R^2$ & .04   & .06    & .08     & .07     & .05     \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 500. Bootstrap standard errors (500 replications) in parentheses. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

// ============================================================================
// PANEL DATA / LONGITUDINAL
// ============================================================================

fn fixed_effects_template(_dp: u8) -> String {
    r#"% Fixed Effects Panel Regression Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:fe}
\begin{tabular}{@{}lccc@{}}
\toprule
 & Model 1 & Model 2 & Model 3 \\
Variable & FE & FE & FE \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textit{Time-varying predictors} \\
\quad Predictor 1 ($X_{it}$)   & 0.34*** & 0.32*** & 0.31*** \\
                                & (0.08)  & (0.08)  & (0.07)  \\
\quad Predictor 2 ($X_{it}$)   &         & 0.18**  & 0.17** \\
                                &         & (0.06)  & (0.06)  \\
\quad Lagged DV ($Y_{it-1}$)   &         &         & 0.12* \\
                                &         &         & (0.05)  \\
\midrule
Firm fixed effects              & Yes     & Yes     & Yes \\
Year fixed effects              & No      & Yes     & Yes \\
\midrule
$R^2$ (within)                  & .12     & .15     & .17 \\
$R^2$ (between)                 & .08     & .09     & .10 \\
$R^2$ (overall)                 & .10     & .12     & .14 \\
$F$-statistic                   & 23.45*** & 18.67*** & 15.89*** \\
Firms                           & 150     & 150     & 150 \\
Observations                    & 750     & 750     & 600 \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Robust standard errors clustered by firm in parentheses. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

fn random_effects_template(_dp: u8) -> String {
    r#"% Random Effects Panel Regression Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:re}
\begin{tabular}{@{}lccc@{}}
\toprule
 & Model 1 & Model 2 & Model 3 \\
Variable & RE & RE & RE \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textit{Time-invariant predictors} \\
\quad Firm size                 & 0.23*** & 0.21*** & 0.20*** \\
                                & (0.05)  & (0.05)  & (0.05)  \\
\quad Industry (dummy)          & 0.45**  & 0.42**  & 0.40** \\
                                & (0.15)  & (0.14)  & (0.14)  \\
\addlinespace
\textit{Time-varying predictors} \\
\quad Predictor 1               & 0.34*** & 0.32*** & 0.31*** \\
                                & (0.07)  & (0.07)  & (0.07)  \\
\quad Predictor 2               &         & 0.18**  & 0.17** \\
                                &         & (0.06)  & (0.06)  \\
Constant                        & 1.23*** & 1.15*** & 1.12*** \\
                                & (0.28)  & (0.27)  & (0.26)  \\
\midrule
$\sigma_u$ (between)            & 0.78    & 0.72    & 0.70 \\
$\sigma_e$ (within)             & 0.45    & 0.43    & 0.42 \\
$\rho$ (ICC)                    & .75     & .74     & .74 \\
Wald $\chi^2$                   & 89.12*** & 95.67*** & 98.34*** \\
Firms                           & 150     & 150     & 150 \\
Observations                    & 750     & 750     & 750 \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Standard errors in parentheses. $\rho$ = proportion of variance due to $u_i$. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn hausman_template(_dp: u8) -> String {
    r#"% Hausman Test: Fixed vs. Random Effects
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:hausman}
\begin{tabular}{@{}lccc@{}}
\toprule
Variable & FE ($b$) & RE ($B$) & Difference ($b-B$) \\
\midrule
% === EDIT YOUR DATA BELOW ===
Predictor 1 & 0.342 & 0.356 & -0.014 \\
Predictor 2 & 0.178 & 0.195 & -0.017 \\
Predictor 3 & -0.089 & -0.102 & 0.013 \\
Predictor 4 & 0.234 & 0.248 & -0.014 \\
\midrule
\multicolumn{4}{l}{\textit{Hausman test}} \\
\quad $\chi^2$ (df = 4) & \multicolumn{3}{c}{12.45} \\
\quad $p$-value & \multicolumn{3}{c}{.014} \\
\midrule
\multicolumn{4}{l}{\textit{Conclusion}} \\
\multicolumn{4}{l}{Reject $H_0$: Use \textbf{fixed effects} model} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $H_0$: Difference in coefficients is not systematic (RE consistent). Significant test suggests correlation between $u_i$ and regressors; FE preferred. {NOTES}
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn gmm_template(_dp: u8) -> String {
    r#"% Dynamic Panel GMM (Arellano-Bond/Blundell-Bond) Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:gmm}
\begin{tabular}{@{}lcc@{}}
\toprule
 & Difference GMM & System GMM \\
Variable & (Arellano-Bond) & (Blundell-Bond) \\
\midrule
% === EDIT YOUR DATA BELOW ===
$Y_{t-1}$ (lagged DV)   & 0.45*** & 0.52*** \\
                         & (0.08)  & (0.06)  \\
Predictor 1              & 0.28**  & 0.32*** \\
                         & (0.09)  & (0.07)  \\
Predictor 2              & 0.15*   & 0.18** \\
                         & (0.07)  & (0.06)  \\
Constant                 &         & 0.89** \\
                         &         & (0.32)  \\
\midrule
\multicolumn{3}{l}{\textit{Specification tests}} \\
\quad AR(1) $z$-stat     & -2.89** & -3.12*** \\
\quad AR(2) $z$-stat     & 0.45    & 0.52 \\
\quad Hansen $J$ ($p$)   & 45.67 (.234) & 52.34 (.189) \\
\quad Instruments        & 42      & 56 \\
\midrule
Firms                    & 150     & 150 \\
Observations             & 450     & 600 \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Two-step estimates with Windmeijer-corrected standard errors. AR(1) expected negative; AR(2) should be insignificant. Hansen $J$ tests overidentifying restrictions. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn did_template(_dp: u8) -> String {
    r#"% Difference-in-Differences Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:did}
\begin{tabular}{@{}lccc@{}}
\toprule
 & (1) & (2) & (3) \\
Variable & Basic DiD & With Controls & With FE \\
\midrule
% === EDIT YOUR DATA BELOW ===
Treat $\times$ Post (DiD)  & 0.45*** & 0.42*** & 0.38*** \\
                            & (0.12)  & (0.11)  & (0.10)  \\
Treat                       & 0.23*   & 0.21*   & \\
                            & (0.09)  & (0.09)  & \\
Post                        & 0.18**  & 0.15*   & \\
                            & (0.07)  & (0.07)  & \\
\addlinespace
\textit{Controls} \\
\quad Control 1             &         & 0.12*   & 0.11* \\
                            &         & (0.05)  & (0.05)  \\
\quad Control 2             &         & 0.08    & 0.07 \\
                            &         & (0.06)  & (0.05)  \\
Constant                    & 3.45*** & 3.12*** & \\
                            & (0.15)  & (0.23)  & \\
\midrule
Unit FE                     & No      & No      & Yes \\
Time FE                     & No      & No      & Yes \\
$R^2$                       & .08     & .12     & .45 \\
Observations                & 1,000   & 1,000   & 1,000 \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Standard errors clustered by unit in parentheses. DiD coefficient represents average treatment effect on treated (ATT). {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn gee_template(_dp: u8) -> String {
    r#"% Generalized Estimating Equations (GEE) Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:gee}
\begin{tabular}{@{}lccc@{}}
\toprule
 & Exchangeable & AR(1) & Unstructured \\
Variable & Correlation & Correlation & Correlation \\
\midrule
% === EDIT YOUR DATA BELOW ===
Predictor 1    & 0.34*** & 0.32*** & 0.35*** \\
               & (0.08)  & (0.07)  & (0.08)  \\
Predictor 2    & 0.18**  & 0.17**  & 0.19** \\
               & (0.06)  & (0.06)  & (0.06)  \\
Predictor 3    & -0.12   & -0.11   & -0.13 \\
               & (0.07)  & (0.07)  & (0.07)  \\
Constant       & 2.34*** & 2.28*** & 2.36*** \\
               & (0.25)  & (0.24)  & (0.26)  \\
\midrule
$\rho$ (correlation) & .45    & .52     & -- \\
QIC                  & 1234.5 & 1228.3  & 1245.6 \\
Clusters             & 100    & 100     & 100 \\
Observations         & 500    & 500     & 500 \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Robust (sandwich) standard errors in parentheses. QIC = quasi-likelihood under independence criterion (lower is better). {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

// ============================================================================
// CAUSAL INFERENCE / ENDOGENEITY
// ============================================================================

fn iv_template(_dp: u8) -> String {
    r#"% Instrumental Variables (2SLS) Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:iv}
\begin{tabular}{@{}lccc@{}}
\toprule
 & OLS & First Stage & 2SLS \\
Variable & & (Endog. Var) & (IV) \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textit{Endogenous variable} \\
\quad $\hat{X}$ (instrumented) & 0.45*** &           & 0.62*** \\
                                & (0.08)  &           & (0.15)  \\
\addlinespace
\textit{Instruments} \\
\quad Instrument 1              &         & 0.34***   & \\
                                &         & (0.06)    & \\
\quad Instrument 2              &         & 0.28***   & \\
                                &         & (0.07)    & \\
\addlinespace
\textit{Controls} \\
\quad Control 1                 & 0.12*   & 0.08      & 0.11* \\
                                & (0.05)  & (0.06)    & (0.05)  \\
\quad Control 2                 & 0.18**  & 0.15*     & 0.17** \\
                                & (0.06)  & (0.07)    & (0.06)  \\
\midrule
\multicolumn{4}{l}{\textit{Diagnostic tests}} \\
\quad First-stage $F$          &         & 45.67     & \\
\quad Cragg-Donald Wald $F$    &         &           & 42.34 \\
\quad Stock-Yogo critical (10\%) &       &           & 19.93 \\
\quad Sargan-Hansen $J$ ($p$)  &         &           & 1.23 (.267) \\
\quad Wu-Hausman $F$ ($p$)     &         &           & 8.45 (.004) \\
\midrule
$R^2$                           & .23     & .18       & .21 \\
Observations                    & 500     & 500       & 500 \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Robust standard errors in parentheses. First-stage $F > 10$ indicates strong instruments. Wu-Hausman test significant suggests endogeneity present. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn heckman_template(_dp: u8) -> String {
    r#"% Heckman Selection Model Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:heckman}
\begin{tabular}{@{}lcc@{}}
\toprule
 & Selection Equation & Outcome Equation \\
Variable & (Probit) & (OLS) \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textit{Selection equation} \\
\quad Exclusion restriction 1   & 0.45***  & \\
                                 & (0.12)   & \\
\quad Exclusion restriction 2   & 0.28**   & \\
                                 & (0.09)   & \\
\quad Control 1                  & 0.23**   & \\
                                 & (0.08)   & \\
\addlinespace
\textit{Outcome equation} \\
\quad Predictor 1                &          & 0.56*** \\
                                 &          & (0.12)  \\
\quad Predictor 2                &          & 0.34** \\
                                 &          & (0.11)  \\
\quad Control 1                  &          & 0.18* \\
                                 &          & (0.08)  \\
\addlinespace
Constant                         & -1.23*** & 2.45*** \\
                                 & (0.34)   & (0.28)  \\
\midrule
$\lambda$ (Mills ratio)          & \multicolumn{2}{c}{0.45** (0.15)} \\
$\rho$                           & \multicolumn{2}{c}{.52} \\
$\sigma$                         & \multicolumn{2}{c}{0.87} \\
\midrule
Wald $\chi^2$ (indep. eq.)       & \multicolumn{2}{c}{8.92**} \\
Selected observations            & \multicolumn{2}{c}{350} \\
Total observations               & \multicolumn{2}{c}{500} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Two-step Heckman estimates. $\lambda$ significant indicates selection bias present. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn psm_template(_dp: u8) -> String {
    r#"% Propensity Score Matching Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:psm}

\textit{Panel A: Balance diagnostics (post-matching)} \\[0.5em]
\begin{tabular}{@{}lcccccc@{}}
\toprule
 & \multicolumn{2}{c}{Mean} & & \multicolumn{2}{c}{Standardized} & \\
\cmidrule(lr){2-3} \cmidrule(lr){5-6}
Variable & Treated & Control & $t$ & Before & After & Reduction \\
\midrule
% === EDIT BALANCE DATA ===
Covariate 1 & 4.23 & 4.18 & 0.45 & 0.34 & 0.04 & 88\% \\
Covariate 2 & 0.52 & 0.49 & 0.89 & 0.28 & 0.06 & 79\% \\
Covariate 3 & 3.89 & 3.92 & -0.34 & 0.21 & 0.03 & 86\% \\
\bottomrule
\end{tabular}

\vspace{1em}
\textit{Panel B: Treatment effects} \\[0.5em]
\begin{tabular}{@{}lccc@{}}
\toprule
Estimator & ATT & $SE$ & 95\% CI \\
\midrule
% === EDIT TREATMENT EFFECTS ===
Nearest neighbor (1:1)    & 0.45*** & 0.12 & [0.22, 0.68] \\
Nearest neighbor (1:4)    & 0.42*** & 0.10 & [0.22, 0.62] \\
Radius matching ($r$=0.05)& 0.48*** & 0.11 & [0.27, 0.69] \\
Kernel matching           & 0.44*** & 0.09 & [0.26, 0.62] \\
\midrule
Treated observations      & \multicolumn{3}{c}{150} \\
Control observations      & \multicolumn{3}{c}{350} \\
Common support            & \multicolumn{3}{c}{[0.12, 0.89]} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} ATT = average treatment effect on treated. Standard errors bootstrapped (500 replications). Standardized differences $<$0.10 indicate good balance. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn rdd_template(_dp: u8) -> String {
    r#"% Regression Discontinuity Design Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:rdd}
\begin{tabular}{@{}lccc@{}}
\toprule
 & (1) & (2) & (3) \\
 & Linear & Quadratic & Local Linear \\
\midrule
% === EDIT YOUR DATA BELOW ===
Treatment effect at cutoff & 0.45*** & 0.48*** & 0.52*** \\
                           & (0.12)  & (0.13)  & (0.15)  \\
Running variable           & 0.23*** & 0.18**  & 0.21** \\
                           & (0.05)  & (0.06)  & (0.07)  \\
Running var. squared       &         & 0.08*   & \\
                           &         & (0.03)  & \\
Treatment $\times$ Running & 0.12    & 0.15    & 0.18 \\
                           & (0.08)  & (0.09)  & (0.11)  \\
\midrule
Polynomial order           & 1       & 2       & 1 \\
Bandwidth                  & Full    & Full    & 0.25 \\
Kernel                     & --      & --      & Triangular \\
Observations               & 500     & 500     & 234 \\
\midrule
\multicolumn{4}{l}{\textit{Robustness}} \\
\quad Bandwidth $\times 0.5$ &        &         & 0.49*** (0.18) \\
\quad Bandwidth $\times 1.5$ &        &         & 0.51*** (0.13) \\
\quad Placebo cutoff ($c-0.5$) &     &         & 0.08 (0.14) \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Sharp RDD estimates. Robust standard errors in parentheses. Local linear uses Imbens-Kalyanaraman optimal bandwidth. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn treatment_effects_template(_dp: u8) -> String {
    r#"% Treatment Effects Summary
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:treatment}
\begin{tabular}{@{}lcccc@{}}
\toprule
Estimator & ATE & ATT & $SE$ & 95\% CI \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textit{Selection on observables} \\
\quad OLS                      & 0.38*** &         & 0.08 & [0.22, 0.54] \\
\quad Propensity score matching &        & 0.45*** & 0.10 & [0.26, 0.64] \\
\quad Inverse probability weighting & 0.42*** &   & 0.09 & [0.24, 0.60] \\
\quad Doubly robust            & 0.44*** &         & 0.08 & [0.28, 0.60] \\
\addlinespace
\textit{Selection on unobservables} \\
\quad Instrumental variables   & 0.52*** &         & 0.15 & [0.23, 0.81] \\
\quad Difference-in-differences &       & 0.48*** & 0.12 & [0.25, 0.71] \\
\quad Regression discontinuity &        & 0.51*** & 0.14 & [0.24, 0.78] \\
\midrule
\multicolumn{5}{l}{\textit{Sensitivity analysis (Rosenbaum bounds)}} \\
\quad $\Gamma = 1.0$           & \multicolumn{4}{c}{$p < .001$} \\
\quad $\Gamma = 1.5$           & \multicolumn{4}{c}{$p = .023$} \\
\quad $\Gamma = 2.0$           & \multicolumn{4}{c}{$p = .156$} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} ATE = average treatment effect; ATT = average treatment effect on treated. $\Gamma$ = odds of differential assignment to treatment due to unobserved confounder. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

// ============================================================================
// SURVIVAL ANALYSIS
// ============================================================================

fn cox_template(_dp: u8) -> String {
    r#"% Cox Proportional Hazards Model Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:cox}
\begin{tabular}{@{}lcccc@{}}
\toprule
Variable & Coef. & $SE$ & HR & 95\% CI \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textit{Predictors} \\
\quad Predictor 1    & 0.45*** & 0.12 & 1.57 & [1.24, 1.98] \\
\quad Predictor 2    & 0.23**  & 0.08 & 1.26 & [1.07, 1.48] \\
\quad Predictor 3    & -0.34** & 0.11 & 0.71 & [0.57, 0.89] \\
\addlinespace
\textit{Controls} \\
\quad Age            & 0.02*** & 0.01 & 1.02 & [1.01, 1.04] \\
\quad Gender (female)& -0.18   & 0.15 & 0.84 & [0.62, 1.13] \\
\midrule
\multicolumn{5}{l}{\textit{Model fit}} \\
\quad Log-likelihood           & \multicolumn{4}{c}{-456.78} \\
\quad Wald $\chi^2$ (df = 5)   & \multicolumn{4}{c}{67.89***} \\
\quad Concordance (Harrell's C) & \multicolumn{4}{c}{0.72} \\
\midrule
\multicolumn{5}{l}{\textit{Proportional hazards test}} \\
\quad Global test $\chi^2$ ($p$) & \multicolumn{4}{c}{8.45 (.134)} \\
\midrule
Events / Subjects              & \multicolumn{4}{c}{145 / 500} \\
Time at risk                   & \multicolumn{4}{c}{2,450 firm-years} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} HR = hazard ratio. Robust standard errors. PH test insignificant supports proportional hazards assumption. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn kaplan_meier_template(_dp: u8) -> String {
    r#"% Kaplan-Meier Survival Estimates
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:km}
\begin{tabular}{@{}lcccccc@{}}
\toprule
 & & \multicolumn{4}{c}{Survival Probability} & \\
\cmidrule(lr){3-6}
Group & $n$ (events) & Year 1 & Year 2 & Year 3 & Year 5 & Median \\
\midrule
% === EDIT YOUR DATA BELOW ===
Overall        & 500 (145) & .89 & .78 & .68 & .52 & 4.2 \\
               &           & (.02) & (.02) & (.03) & (.03) & \\
\addlinespace
\textit{By treatment} \\
\quad Control  & 250 (95)  & .85 & .72 & .60 & .42 & 3.5 \\
               &           & (.03) & (.03) & (.04) & (.04) & \\
\quad Treatment& 250 (50)  & .93 & .84 & .76 & .62 & 5.8 \\
               &           & (.02) & (.03) & (.03) & (.04) & \\
\midrule
\multicolumn{7}{l}{\textit{Log-rank test}} \\
\multicolumn{7}{l}{\quad $\chi^2$ (df = 1) = 12.45, $p$ < .001} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Standard errors in parentheses. Median = median survival time in years. {NOTES}
\end{tablenotes}
\end{threeparttable}
\end{table}"#
        .to_string()
}

fn parametric_survival_template(_dp: u8) -> String {
    r#"% Parametric Survival Model Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:survival}
\begin{tabular}{@{}lccc@{}}
\toprule
 & Exponential & Weibull & Log-normal \\
Variable & TR & TR & TR \\
\midrule
% === EDIT YOUR DATA BELOW ===
Predictor 1    & 1.45*** & 1.52*** & 1.48*** \\
               & (0.12)  & (0.14)  & (0.13)  \\
Predictor 2    & 1.23**  & 1.28**  & 1.25** \\
               & (0.08)  & (0.09)  & (0.09)  \\
Predictor 3    & 0.78**  & 0.75**  & 0.77** \\
               & (0.07)  & (0.08)  & (0.07)  \\
Constant       & 2.34*** & 2.45*** & 2.40*** \\
               & (0.28)  & (0.31)  & (0.29)  \\
\midrule
$p$ (shape)    & 1.00    & 1.23    & -- \\
$\sigma$       & --      & --      & 0.89 \\
\midrule
Log-likelihood & -345.67 & -342.12 & -340.89 \\
AIC            & 701.34  & 696.24  & 693.78 \\
BIC            & 718.56  & 717.68  & 715.22 \\
\midrule
Events         & \multicolumn{3}{c}{145} \\
Subjects       & \multicolumn{3}{c}{500} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} TR = time ratio (accelerated failure time metric). TR $>$ 1 indicates longer survival. Weibull $p > 1$ indicates increasing hazard. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn competing_risks_template(_dp: u8) -> String {
    r#"% Competing Risks Model Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:competing}
\begin{tabular}{@{}lcccc@{}}
\toprule
 & \multicolumn{2}{c}{Event Type 1} & \multicolumn{2}{c}{Event Type 2} \\
\cmidrule(lr){2-3} \cmidrule(lr){4-5}
Variable & SHR & 95\% CI & SHR & 95\% CI \\
\midrule
% === EDIT YOUR DATA BELOW ===
Predictor 1    & 1.45*** & [1.18, 1.78] & 0.89    & [0.72, 1.10] \\
               & (0.12)  &              & (0.09)  & \\
Predictor 2    & 1.28**  & [1.08, 1.52] & 1.34**  & [1.12, 1.60] \\
               & (0.09)  &              & (0.11)  & \\
Predictor 3    & 0.78*   & [0.62, 0.98] & 1.12    & [0.91, 1.38] \\
               & (0.08)  &              & (0.10)  & \\
\midrule
Events         & \multicolumn{2}{c}{95} & \multicolumn{2}{c}{50} \\
Censored       & \multicolumn{4}{c}{355} \\
Subjects       & \multicolumn{4}{c}{500} \\
\midrule
\multicolumn{5}{l}{\textit{Gray's test for equality}} \\
\multicolumn{5}{l}{\quad $\chi^2$ (df = 1) = 8.45, $p$ = .004} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Fine-Gray subdistribution hazard ratios (SHR). Standard errors in parentheses. SHR $>$ 1 indicates higher cumulative incidence. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn discrete_hazard_template(_dp: u8) -> String {
    r#"% Discrete-Time Hazard Model Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:discrete}
\begin{tabular}{@{}lccc@{}}
\toprule
 & Model 1 & Model 2 & Model 3 \\
Variable & (Logit) & (Cloglog) & (Probit) \\
\midrule
% === EDIT YOUR DATA BELOW ===
\textit{Duration dependence} \\
\quad Period 1 (ref)        & --      & --      & -- \\
\quad Period 2              & 0.45**  & 0.42**  & 0.28** \\
                            & (0.15)  & (0.14)  & (0.09)  \\
\quad Period 3              & 0.78*** & 0.72*** & 0.48*** \\
                            & (0.18)  & (0.17)  & (0.11)  \\
\quad Period 4+             & 0.34    & 0.31    & 0.21 \\
                            & (0.21)  & (0.20)  & (0.13)  \\
\addlinespace
\textit{Predictors} \\
\quad Time-varying covariate & 0.56*** & 0.52*** & 0.35*** \\
                            & (0.12)  & (0.11)  & (0.07)  \\
\quad Time-constant covariate & 0.34** & 0.31**  & 0.21** \\
                            & (0.11)  & (0.10)  & (0.07)  \\
\midrule
Log-likelihood              & -234.56 & -232.89 & -233.45 \\
AIC                         & 485.12  & 481.78  & 482.90 \\
Person-periods              & \multicolumn{3}{c}{1,250} \\
Subjects                    & \multicolumn{3}{c}{500} \\
Events                      & \multicolumn{3}{c}{145} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} Coefficients shown (not odds ratios). Cloglog link approximates continuous-time proportional hazards. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

// ============================================================================
// ADDITIONAL ADVANCED MODELS
// ============================================================================

fn latent_class_template(_dp: u8) -> String {
    r#"% Latent Class Analysis Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:lca}

\textit{Panel A: Model comparison} \\[0.5em]
\begin{tabular}{@{}lcccccc@{}}
\toprule
Classes & LL & AIC & BIC & Entropy & LMR-LRT & BLRT \\
\midrule
% === EDIT MODEL FIT ===
2 & -1234.5 & 2501.0 & 2545.6 & .82 & -- & -- \\
3 & -1189.2 & 2420.4 & 2489.3 & .85 & 89.2*** & 90.6*** \\
4 & -1167.8 & 2387.6 & 2480.8 & .83 & 41.2* & 42.8** \\
5 & -1158.4 & 2378.8 & 2496.3 & .79 & 18.2 & 18.8 \\
\bottomrule
\end{tabular}

\vspace{1em}
\textit{Panel B: Class characteristics (3-class solution)} \\[0.5em]
\begin{tabular}{@{}lcccc@{}}
\toprule
 & Class 1 & Class 2 & Class 3 & \\
Indicator & (45\%) & (35\%) & (20\%) & Overall \\
\midrule
% === EDIT CLASS PROFILES ===
Indicator 1 (mean) & 4.56 & 2.34 & 3.45 & 3.67 \\
Indicator 2 (mean) & 3.89 & 4.12 & 2.78 & 3.72 \\
Indicator 3 (\%) & 78\% & 23\% & 45\% & 52\% \\
Indicator 4 (\%) & 12\% & 67\% & 34\% & 35\% \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $N$ = 500. LL = log-likelihood. LMR-LRT = Lo-Mendell-Rubin likelihood ratio test. BLRT = bootstrap LRT. Entropy closer to 1 indicates clearer class separation. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn meta_analysis_template(_dp: u8) -> String {
    r#"% Meta-Analysis Results
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:meta}
\begin{tabular}{@{}lccccc@{}}
\toprule
Study & $N$ & $r$ / $d$ & $SE$ & Weight & 95\% CI \\
\midrule
% === EDIT STUDY DATA ===
Smith et al. (2018)    & 250 & .34 & .06 & 12.3\% & [.22, .46] \\
Jones et al. (2019)    & 180 & .28 & .07 & 10.8\% & [.14, .42] \\
Brown et al. (2020)    & 320 & .41 & .05 & 14.2\% & [.31, .51] \\
Davis et al. (2020)    & 145 & .25 & .08 & 8.9\%  & [.09, .41] \\
Wilson et al. (2021)   & 280 & .38 & .06 & 13.1\% & [.26, .50] \\
Taylor et al. (2021)   & 195 & .31 & .07 & 11.2\% & [.17, .45] \\
\midrule
\textit{Random effects} & 1,370 & .34 & .03 & -- & [.28, .40] \\
\midrule
\multicolumn{6}{l}{\textit{Heterogeneity statistics}} \\
\quad $Q$ (df = 5)     & \multicolumn{5}{c}{12.45, $p$ = .029} \\
\quad $I^2$            & \multicolumn{5}{c}{59.8\%} \\
\quad $\tau^2$         & \multicolumn{5}{c}{0.012} \\
\midrule
\multicolumn{6}{l}{\textit{Publication bias}} \\
\quad Egger's test ($p$) & \multicolumn{5}{c}{1.23 (.234)} \\
\quad Fail-safe $N$    & \multicolumn{5}{c}{145} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} $r$ = correlation coefficient (or $d$ = standardized mean difference). Weights from random-effects model. $I^2 > 50\%$ indicates substantial heterogeneity. {NOTES}
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn robustness_template(_dp: u8) -> String {
    r#"% Robustness Checks Summary
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:robustness}
\begin{tabular}{@{}llcc@{}}
\toprule
Check & Specification & Key Variable & $p$ \\
\midrule
% === EDIT YOUR ROBUSTNESS CHECKS ===
\textit{Main result (baseline)} \\
\quad Model 1          & OLS                    & 0.45*** & <.001 \\
\addlinespace
\textit{Alternative specifications} \\
\quad Alternative DV   & Logged DV              & 0.42*** & <.001 \\
\quad Alternative DV   & Binary DV (logit)      & 0.89*** & <.001 \\
\quad Alternative IV   & Alternative measure    & 0.48*** & <.001 \\
\addlinespace
\textit{Sample restrictions} \\
\quad Excluding outliers & Winsorized 1\%       & 0.43*** & <.001 \\
\quad Large firms only & $>$500 employees       & 0.51*** & <.001 \\
\quad Post-2010 only   & Years 2010--2020       & 0.47*** & <.001 \\
\addlinespace
\textit{Additional controls} \\
\quad Industry $\times$ Year FE & Two-way FE   & 0.38*** & <.001 \\
\quad CEO characteristics & Age, tenure, edu.   & 0.41*** & <.001 \\
\addlinespace
\textit{Endogeneity} \\
\quad Instrumental variables & 2SLS            & 0.52**  & .008 \\
\quad Lagged IV        & $X_{t-1}$              & 0.44*** & <.001 \\
\quad Propensity score & PSM-weighted           & 0.46*** & <.001 \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} All models include baseline controls. Key variable coefficient shown. Full results available upon request. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

fn model_comparison_template(_dp: u8) -> String {
    r#"% Model Comparison Statistics
% Required packages: booktabs, threeparttable

\begin{table}[htbp]
\centering
\begin{threeparttable}
\caption{{TITLE}}
\label{tab:comparison}
\begin{tabular}{@{}lcccccc@{}}
\toprule
Model & LL & $k$ & AIC & BIC & $\Delta$AIC & LR $\chi^2$ \\
\midrule
% === EDIT YOUR MODELS ===
M1: Null                & -567.89 & 2  & 1139.78 & 1147.34 & 45.67 & -- \\
M2: Controls only       & -545.23 & 5  & 1100.46 & 1119.80 & 6.35  & 45.32*** \\
M3: Main effects        & -534.12 & 8  & 1084.24 & 1115.36 & 0.00  & 22.22*** \\
M4: With interactions   & -532.45 & 10 & 1084.90 & 1123.58 & 0.66  & 3.34 \\
M5: Full (quadratic)    & -530.89 & 12 & 1085.78 & 1132.02 & 1.54  & 3.12 \\
\midrule
\multicolumn{7}{l}{\textit{Preferred model: M3 (Main effects)}} \\
\multicolumn{7}{l}{\quad Lowest AIC; additional complexity not justified} \\
\midrule
\multicolumn{7}{l}{\textit{Vuong test: M3 vs. M4}} \\
\multicolumn{7}{l}{\quad $z$ = 0.89, $p$ = .374 (models not significantly different)} \\
\bottomrule
\end{tabular}
\begin{tablenotes}[flushleft]
\small
\item \textit{Note.} LL = log-likelihood; $k$ = number of parameters. $\Delta$AIC relative to best model (lower is better). LR $\chi^2$ tests improvement over previous nested model. {NOTES}
\item * $p$ < .05. ** $p$ < .01. *** $p$ < .001.
\end{tablenotes}
\end{threeparttable}
\end{table}"#.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_templates_generate() {
        for analysis in AnalysisType::all() {
            let template = get_template(analysis, None);
            assert!(
                !template.is_empty(),
                "Template for {:?} should not be empty",
                analysis
            );
            assert!(
                template.contains("\\begin{table}"),
                "Template should contain table environment"
            );
            assert!(
                template.contains("\\end{table}"),
                "Template should be complete"
            );
        }
    }

    #[test]
    fn test_template_with_journal() {
        let template = get_template(AnalysisType::Descriptive, Some(Journal::AMJ));
        assert!(template.contains("\\begin{table}"));
    }
}
