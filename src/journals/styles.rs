//! Journal-specific style configurations
//!
//! Based on official style guides from each journal's website.

use super::{FigureStyle, GeneralStyle, Journal, JournalStyle, TableStyle};

/// Get the style configuration for a specific journal
pub fn get_journal_style(journal: Journal) -> JournalStyle {
    match journal {
        Journal::AMR => amr_style(),
        Journal::AMJ => amj_style(),
        Journal::AMD => amd_style(),
        Journal::JOM => jom_style(),
        Journal::JMS => jms_style(),
        Journal::SMJ => smj_style(),
        Journal::SEJ => sej_style(),
        Journal::JBV => jbv_style(),
        Journal::ETP => etp_style(),
        Journal::SBE => sbe_style(),
        Journal::MS => ms_style(),
        Journal::OS => os_style(),
        Journal::ASQ => asq_style(),
        Journal::JIBS => jibs_style(),
    }
}

/// Academy of Management Review style
fn amr_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::AMR,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: false,
            preferred_format: "TIF/JPEG".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 0,
            number_style: "american".to_string(),
        },
    }
}

/// Academy of Management Journal style
fn amj_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::AMJ,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: false,
            preferred_format: "TIF/JPEG".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 0,
            number_style: "american".to_string(),
        },
    }
}

/// Academy of Management Discoveries style
fn amd_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::AMD,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: false,
            preferred_format: "TIF/JPEG".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 40,
            number_style: "american".to_string(),
        },
    }
}

/// Journal of Management style
fn jom_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::JOM,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: true,
            preferred_format: "EPS/PDF".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 50,
            number_style: "american".to_string(),
        },
    }
}

/// Journal of Management Studies style
fn jms_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::JMS,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "roman".to_string(), // JMS uses Roman numerals for tables
            notes_style: "superscript-letters".to_string(),
            significance_style: "inline".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: true,
            preferred_format: "EPS/PDF".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(), // Figures use Arabic numerals
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 13000, // Word count
            number_style: "american".to_string(),
        },
    }
}

/// Strategic Management Journal style
fn smj_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::SMJ,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: true, // Color online, B&W in print
            preferred_format: "EPS/PDF".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 40,
            number_style: "american".to_string(),
        },
    }
}

/// Strategic Entrepreneurship Journal style
fn sej_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::SEJ,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: true,
            preferred_format: "EPS/PDF".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 40,
            number_style: "american".to_string(),
        },
    }
}

/// Journal of Business Venturing style
fn jbv_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::JBV,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: true,
            preferred_format: "EPS/PDF/TIF".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 0,
            number_style: "american".to_string(),
        },
    }
}

/// Entrepreneurship Theory & Practice style
fn etp_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::ETP,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: true, // Color online free, print costs extra
            preferred_format: "EPS/PDF/TIF".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 40,
            number_style: "american".to_string(),
        },
    }
}

/// Small Business Economics style
fn sbe_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::SBE,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 3,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "asterisks".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: true,
            preferred_format: "EPS/TIF".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 0,
            number_style: "american".to_string(),
        },
    }
}

/// Management Science (INFORMS) style
fn ms_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::MS,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 3,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: true, // Color online, B&W in print unless paid
            preferred_format: "EPS/PDF".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 25, // 15-25 pages recommended
            number_style: "american".to_string(),
        },
    }
}

/// Organization Science style
fn os_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::OS,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: true, // Color online, B&W in print
            preferred_format: "EPS/PDF".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman/Garamond".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 50,
            number_style: "american".to_string(),
        },
    }
}

/// Administrative Science Quarterly style
fn asq_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::ASQ,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: true,
            preferred_format: "EPS/PDF".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 12,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 45, // 35-45 pages suggested
            number_style: "american".to_string(),
        },
    }
}

/// Journal of International Business Studies style
fn jibs_style() -> JournalStyle {
    JournalStyle {
        journal: Journal::JIBS,
        table_style: TableStyle {
            use_booktabs: true,
            decimal_places: 2,
            correlation_placement: "lower-left".to_string(),
            font_size: "10pt".to_string(),
            spacing: "single".to_string(),
            numbering: "arabic".to_string(),
            notes_style: "superscript-letters".to_string(),
            significance_style: "stacked".to_string(),
        },
        figure_style: FigureStyle {
            allow_color: false, // Tints not acceptable
            preferred_format: "EPS/PDF".to_string(),
            min_resolution: 300,
            caption_position: "below".to_string(),
            numbering: "arabic".to_string(),
            line_weight: "0.5-1pt".to_string(),
        },
        general_style: GeneralStyle {
            font: "Times New Roman".to_string(),
            font_size: 11,
            line_spacing: "double".to_string(),
            margins: "1in".to_string(),
            page_limit: 30, // ~10,000 words
            number_style: "american".to_string(),
        },
    }
}
