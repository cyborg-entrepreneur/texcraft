//! Statistical table templates for common analyses
//!
//! This module provides pre-built, journal-compliant templates for common
//! statistical outputs. No AI required - just fill in your values.

#![allow(dead_code)]

pub mod templates;

use crate::journals::Journal;

/// Types of statistical analyses we support
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnalysisType {
    // === BASIC ANALYSES ===
    /// Descriptive statistics (mean, SD, min, max, N)
    Descriptive,
    /// Correlation matrix
    Correlation,
    /// Independent samples t-test
    TTest,
    /// One-way or factorial ANOVA
    Anova,
    /// Reliability analysis (Cronbach's alpha)
    Reliability,
    /// Chi-square test
    ChiSquare,

    // === REGRESSION MODELS ===
    /// OLS regression (single model)
    Regression,
    /// OLS regression (multiple models side-by-side)
    RegressionMulti,
    /// Logistic regression
    Logistic,
    /// Ordered logistic/probit regression
    OrderedLogit,
    /// Multinomial logistic regression
    Multinomial,
    /// Poisson regression
    Poisson,
    /// Negative binomial regression
    NegativeBinomial,
    /// Zero-inflated models (ZIP/ZINB)
    ZeroInflated,
    /// Tobit regression (censored)
    Tobit,
    /// Fractional logit/probit
    FractionalLogit,
    /// Quantile regression
    QuantileRegression,

    // === PANEL DATA / LONGITUDINAL ===
    /// Fixed effects panel regression
    FixedEffects,
    /// Random effects panel regression
    RandomEffects,
    /// Hausman test (FE vs RE)
    HausmanTest,
    /// Dynamic panel GMM (Arellano-Bond)
    DynamicGmm,
    /// Difference-in-differences
    DiffInDiff,
    /// Generalized estimating equations (GEE)
    Gee,

    // === CAUSAL INFERENCE / ENDOGENEITY ===
    /// Instrumental variables (2SLS)
    InstrumentalVariables,
    /// Heckman selection model
    HeckmanSelection,
    /// Propensity score matching
    PropensityScore,
    /// Regression discontinuity design
    RegressionDiscontinuity,
    /// Treatment effects
    TreatmentEffects,

    // === SURVIVAL / EVENT HISTORY ===
    /// Cox proportional hazards
    CoxHazard,
    /// Kaplan-Meier survival
    KaplanMeier,
    /// Parametric survival (Weibull, etc.)
    ParametricSurvival,
    /// Competing risks model
    CompetingRisks,
    /// Discrete-time hazard model
    DiscreteHazard,

    // === MULTILEVEL / SEM ===
    /// Multilevel/hierarchical linear model
    Multilevel,
    /// Confirmatory factor analysis
    Cfa,
    /// Structural equation model
    Sem,
    /// Mediation analysis
    Mediation,
    /// Moderation/interaction analysis
    Moderation,
    /// Latent class analysis
    LatentClass,

    // === META-ANALYSIS ===
    /// Meta-analysis results
    MetaAnalysis,

    // === ROBUSTNESS / DIAGNOSTICS ===
    /// Robustness checks summary
    RobustnessChecks,
    /// Model comparison (AIC, BIC, etc.)
    ModelComparison,
}

impl AnalysisType {
    /// Get all available analysis types grouped by category
    pub fn all() -> Vec<Self> {
        vec![
            // Basic
            Self::Descriptive,
            Self::Correlation,
            Self::TTest,
            Self::Anova,
            Self::Reliability,
            Self::ChiSquare,
            // Regression
            Self::Regression,
            Self::RegressionMulti,
            Self::Logistic,
            Self::OrderedLogit,
            Self::Multinomial,
            Self::Poisson,
            Self::NegativeBinomial,
            Self::ZeroInflated,
            Self::Tobit,
            Self::FractionalLogit,
            Self::QuantileRegression,
            // Panel Data
            Self::FixedEffects,
            Self::RandomEffects,
            Self::HausmanTest,
            Self::DynamicGmm,
            Self::DiffInDiff,
            Self::Gee,
            // Causal Inference
            Self::InstrumentalVariables,
            Self::HeckmanSelection,
            Self::PropensityScore,
            Self::RegressionDiscontinuity,
            Self::TreatmentEffects,
            // Survival
            Self::CoxHazard,
            Self::KaplanMeier,
            Self::ParametricSurvival,
            Self::CompetingRisks,
            Self::DiscreteHazard,
            // Multilevel/SEM
            Self::Multilevel,
            Self::Cfa,
            Self::Sem,
            Self::Mediation,
            Self::Moderation,
            Self::LatentClass,
            // Meta & Robustness
            Self::MetaAnalysis,
            Self::RobustnessChecks,
            Self::ModelComparison,
        ]
    }

    /// Get category for grouping in display
    pub fn category(&self) -> &'static str {
        match self {
            Self::Descriptive
            | Self::Correlation
            | Self::TTest
            | Self::Anova
            | Self::Reliability
            | Self::ChiSquare => "Basic Analyses",

            Self::Regression
            | Self::RegressionMulti
            | Self::Logistic
            | Self::OrderedLogit
            | Self::Multinomial
            | Self::Poisson
            | Self::NegativeBinomial
            | Self::ZeroInflated
            | Self::Tobit
            | Self::FractionalLogit
            | Self::QuantileRegression => "Regression Models",

            Self::FixedEffects
            | Self::RandomEffects
            | Self::HausmanTest
            | Self::DynamicGmm
            | Self::DiffInDiff
            | Self::Gee => "Panel Data / Longitudinal",

            Self::InstrumentalVariables
            | Self::HeckmanSelection
            | Self::PropensityScore
            | Self::RegressionDiscontinuity
            | Self::TreatmentEffects => "Causal Inference / Endogeneity",

            Self::CoxHazard
            | Self::KaplanMeier
            | Self::ParametricSurvival
            | Self::CompetingRisks
            | Self::DiscreteHazard => "Survival Analysis",

            Self::Multilevel
            | Self::Cfa
            | Self::Sem
            | Self::Mediation
            | Self::Moderation
            | Self::LatentClass => "Multilevel / SEM",

            Self::MetaAnalysis | Self::RobustnessChecks | Self::ModelComparison => {
                "Meta-Analysis & Robustness"
            }
        }
    }

    /// Get the display name
    pub fn name(&self) -> &'static str {
        match self {
            // Basic
            Self::Descriptive => "Descriptive Statistics",
            Self::Correlation => "Correlation Matrix",
            Self::TTest => "T-Test",
            Self::Anova => "ANOVA",
            Self::Reliability => "Reliability (Cronbach's α)",
            Self::ChiSquare => "Chi-Square Test",
            // Regression
            Self::Regression => "OLS Regression",
            Self::RegressionMulti => "OLS Regression (Multiple Models)",
            Self::Logistic => "Logistic Regression",
            Self::OrderedLogit => "Ordered Logit/Probit",
            Self::Multinomial => "Multinomial Logistic",
            Self::Poisson => "Poisson Regression",
            Self::NegativeBinomial => "Negative Binomial",
            Self::ZeroInflated => "Zero-Inflated Model",
            Self::Tobit => "Tobit Regression",
            Self::FractionalLogit => "Fractional Logit",
            Self::QuantileRegression => "Quantile Regression",
            // Panel
            Self::FixedEffects => "Fixed Effects",
            Self::RandomEffects => "Random Effects",
            Self::HausmanTest => "Hausman Test",
            Self::DynamicGmm => "Dynamic Panel GMM",
            Self::DiffInDiff => "Difference-in-Differences",
            Self::Gee => "GEE",
            // Causal
            Self::InstrumentalVariables => "Instrumental Variables (2SLS)",
            Self::HeckmanSelection => "Heckman Selection",
            Self::PropensityScore => "Propensity Score Matching",
            Self::RegressionDiscontinuity => "Regression Discontinuity",
            Self::TreatmentEffects => "Treatment Effects",
            // Survival
            Self::CoxHazard => "Cox Proportional Hazards",
            Self::KaplanMeier => "Kaplan-Meier",
            Self::ParametricSurvival => "Parametric Survival",
            Self::CompetingRisks => "Competing Risks",
            Self::DiscreteHazard => "Discrete-Time Hazard",
            // Multilevel/SEM
            Self::Multilevel => "Multilevel/HLM",
            Self::Cfa => "Confirmatory Factor Analysis",
            Self::Sem => "Structural Equation Model",
            Self::Mediation => "Mediation Analysis",
            Self::Moderation => "Moderation Analysis",
            Self::LatentClass => "Latent Class Analysis",
            // Meta
            Self::MetaAnalysis => "Meta-Analysis",
            Self::RobustnessChecks => "Robustness Checks",
            Self::ModelComparison => "Model Comparison",
        }
    }

    /// Get the CLI argument name
    pub fn code(&self) -> &'static str {
        match self {
            // Basic
            Self::Descriptive => "descriptive",
            Self::Correlation => "correlation",
            Self::TTest => "ttest",
            Self::Anova => "anova",
            Self::Reliability => "reliability",
            Self::ChiSquare => "chi-square",
            // Regression
            Self::Regression => "regression",
            Self::RegressionMulti => "regression-multi",
            Self::Logistic => "logistic",
            Self::OrderedLogit => "ordered-logit",
            Self::Multinomial => "multinomial",
            Self::Poisson => "poisson",
            Self::NegativeBinomial => "negbin",
            Self::ZeroInflated => "zero-inflated",
            Self::Tobit => "tobit",
            Self::FractionalLogit => "fractional",
            Self::QuantileRegression => "quantile",
            // Panel
            Self::FixedEffects => "fixed-effects",
            Self::RandomEffects => "random-effects",
            Self::HausmanTest => "hausman",
            Self::DynamicGmm => "gmm",
            Self::DiffInDiff => "did",
            Self::Gee => "gee",
            // Causal
            Self::InstrumentalVariables => "iv",
            Self::HeckmanSelection => "heckman",
            Self::PropensityScore => "psm",
            Self::RegressionDiscontinuity => "rdd",
            Self::TreatmentEffects => "treatment",
            // Survival
            Self::CoxHazard => "cox",
            Self::KaplanMeier => "kaplan-meier",
            Self::ParametricSurvival => "survival",
            Self::CompetingRisks => "competing-risks",
            Self::DiscreteHazard => "discrete-hazard",
            // Multilevel/SEM
            Self::Multilevel => "multilevel",
            Self::Cfa => "cfa",
            Self::Sem => "sem",
            Self::Mediation => "mediation",
            Self::Moderation => "moderation",
            Self::LatentClass => "latent-class",
            // Meta
            Self::MetaAnalysis => "meta",
            Self::RobustnessChecks => "robustness",
            Self::ModelComparison => "model-comparison",
        }
    }

    /// Parse from string
    pub fn from_code(s: &str) -> Option<Self> {
        match s.to_lowercase().replace('_', "-").as_str() {
            // Basic
            "descriptive" | "desc" => Some(Self::Descriptive),
            "correlation" | "corr" => Some(Self::Correlation),
            "ttest" | "t-test" => Some(Self::TTest),
            "anova" => Some(Self::Anova),
            "reliability" | "alpha" | "cronbach" => Some(Self::Reliability),
            "chi-square" | "chisq" | "chi2" => Some(Self::ChiSquare),
            // Regression
            "regression" | "reg" | "ols" => Some(Self::Regression),
            "regression-multi" | "reg-multi" => Some(Self::RegressionMulti),
            "logistic" | "logit" => Some(Self::Logistic),
            "ordered-logit" | "ologit" | "ordered" | "ordinal" => Some(Self::OrderedLogit),
            "multinomial" | "mlogit" | "mlogistic" => Some(Self::Multinomial),
            "poisson" => Some(Self::Poisson),
            "negbin" | "negative-binomial" | "nbreg" => Some(Self::NegativeBinomial),
            "zero-inflated" | "zip" | "zinb" => Some(Self::ZeroInflated),
            "tobit" | "censored" => Some(Self::Tobit),
            "fractional" | "fractional-logit" | "flogit" => Some(Self::FractionalLogit),
            "quantile" | "qreg" | "quantile-regression" => Some(Self::QuantileRegression),
            // Panel
            "fixed-effects" | "fe" | "xtreg-fe" => Some(Self::FixedEffects),
            "random-effects" | "re" | "xtreg-re" => Some(Self::RandomEffects),
            "hausman" | "hausman-test" => Some(Self::HausmanTest),
            "gmm" | "dynamic-gmm" | "arellano-bond" | "xtabond" => Some(Self::DynamicGmm),
            "did" | "diff-in-diff" | "difference-in-differences" => Some(Self::DiffInDiff),
            "gee" | "xtgee" => Some(Self::Gee),
            // Causal
            "iv" | "2sls" | "instrumental" | "instrumental-variables" | "ivreg" => {
                Some(Self::InstrumentalVariables)
            }
            "heckman" | "heckman-selection" | "selection" | "heckit" => {
                Some(Self::HeckmanSelection)
            }
            "psm" | "propensity" | "propensity-score" | "matching" => Some(Self::PropensityScore),
            "rdd" | "regression-discontinuity" | "rd" => Some(Self::RegressionDiscontinuity),
            "treatment" | "treatment-effects" | "ate" | "att" => Some(Self::TreatmentEffects),
            // Survival
            "cox" | "cox-hazard" | "proportional-hazards" | "stcox" => Some(Self::CoxHazard),
            "kaplan-meier" | "km" | "sts" => Some(Self::KaplanMeier),
            "survival" | "parametric-survival" | "streg" | "weibull" => {
                Some(Self::ParametricSurvival)
            }
            "competing-risks" | "competing" | "stcrreg" => Some(Self::CompetingRisks),
            "discrete-hazard" | "discrete-time" | "event-history" => Some(Self::DiscreteHazard),
            // Multilevel/SEM
            "multilevel" | "hlm" | "mlm" | "mixed" => Some(Self::Multilevel),
            "cfa" | "factor-analysis" => Some(Self::Cfa),
            "sem" | "structural" => Some(Self::Sem),
            "mediation" | "med" | "indirect" => Some(Self::Mediation),
            "moderation" | "mod" | "interaction" => Some(Self::Moderation),
            "latent-class" | "lca" | "mixture" => Some(Self::LatentClass),
            // Meta
            "meta" | "meta-analysis" => Some(Self::MetaAnalysis),
            "robustness" | "robustness-checks" => Some(Self::RobustnessChecks),
            "model-comparison" | "comparison" | "aic" | "bic" => Some(Self::ModelComparison),
            _ => None,
        }
    }
}

/// Generate a template for the given analysis type and journal
pub fn generate_template(analysis: AnalysisType, journal: Option<Journal>) -> String {
    templates::get_template(analysis, journal)
}

/// Generate a filled template with actual values
pub fn generate_filled_template(
    analysis: AnalysisType,
    journal: Option<Journal>,
    values: &templates::TemplateValues,
) -> String {
    templates::fill_template(analysis, journal, values)
}
