//! Parser for synctex files
//!
//! Synctex file format documentation:
//! https://github.com/jlaurens/synctex/blob/main/synctex_parser.h

use anyhow::{Context, Result};
use flate2::read::GzDecoder;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use super::{RecordKind, SynctexDb, SynctexRecord};

/// Parse a synctex file (handles both .synctex and .synctex.gz)
pub fn parse_synctex_file(path: &Path) -> Result<SynctexDb> {
    let file = File::open(path)
        .with_context(|| format!("Failed to open synctex file: {}", path.display()))?;

    // Check if it's gzipped
    let is_gzipped = path.extension().map(|e| e == "gz").unwrap_or(false);

    let reader: Box<dyn BufRead> = if is_gzipped {
        Box::new(BufReader::new(GzDecoder::new(file)))
    } else {
        Box::new(BufReader::new(file))
    };

    parse_synctex_content(reader)
}

/// Parse synctex content from a reader
fn parse_synctex_content(reader: impl BufRead) -> Result<SynctexDb> {
    let mut db = SynctexDb::default();
    let mut current_page = 0;
    let mut in_content = false;

    for line_result in reader.lines() {
        let line = line_result.context("Failed to read synctex line")?;
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        // Parse preamble
        if !in_content {
            if line.starts_with("SyncTeX Version:") {
                db.version = parse_value_after_colon(line)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(1);
            } else if line.starts_with("Input:") {
                // Format: Input:<tag>:<path>
                if let Some(rest) = line.strip_prefix("Input:") {
                    if let Some((tag_str, path_str)) = rest.split_once(':') {
                        if let Ok(tag) = tag_str.parse::<u32>() {
                            db.files.insert(tag, PathBuf::from(path_str));
                            if db.main_file.as_os_str().is_empty() {
                                db.main_file = PathBuf::from(path_str);
                            }
                        }
                    }
                }
            } else if line.starts_with("Magnification:") {
                db.magnification = parse_value_after_colon(line)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(1000.0);
            } else if line.starts_with("X Offset:") {
                db.x_offset = parse_value_after_colon(line)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0.0);
            } else if line.starts_with("Y Offset:") {
                db.y_offset = parse_value_after_colon(line)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0.0);
            } else if line == "Content:" {
                in_content = true;
            }
            continue;
        }

        // Parse content section
        let first_char = line.chars().next();

        match first_char {
            Some('{') => {
                // Start of page: {<page>
                if let Ok(page) = line[1..].parse::<usize>() {
                    current_page = page;
                }
            }
            Some('}') => {
                // End of page
            }
            Some('[') | Some('(') => {
                // Start of vbox '[' or hbox '('
                // Format: [<file>,<line>,<column>:<x>,<y>,<width>,<height>,<depth>
                //     or  (<file>,<line>,<column>:<x>,<y>,<width>,<height>,<depth>
                let kind = if first_char == Some('[') {
                    RecordKind::Vbox
                } else {
                    RecordKind::Hbox
                };
                if let Some(record) = parse_box_record(&line[1..], kind, current_page) {
                    db.records.push(record);
                }
            }
            Some(']') | Some(')') => {
                // End of vbox or hbox
            }
            Some('h') => {
                // Horizontal box reference: h<file>,<line>,<column>:<x>,<y>,<width>,<height>,<depth>
                if let Some(record) = parse_box_record(&line[1..], RecordKind::Hbox, current_page) {
                    db.records.push(record);
                }
            }
            Some('v') => {
                // Vertical box reference
                if let Some(record) = parse_box_record(&line[1..], RecordKind::Vbox, current_page) {
                    db.records.push(record);
                }
            }
            Some('k') => {
                // Kern: k<file>,<line>,<column>:<x>,<y>,<width>
                if let Some(record) = parse_kern_record(&line[1..], current_page) {
                    db.records.push(record);
                }
            }
            Some('g') => {
                // Glue: g<file>,<line>,<column>:<x>,<y>
                if let Some(record) =
                    parse_simple_record(&line[1..], RecordKind::Glue, current_page)
                {
                    db.records.push(record);
                }
            }
            Some('$') => {
                // Math: $<file>,<line>,<column>:<x>,<y>
                if let Some(record) =
                    parse_simple_record(&line[1..], RecordKind::Math, current_page)
                {
                    db.records.push(record);
                }
            }
            Some('x') => {
                // Current position: x<file>,<line>,<column>:<x>,<y>
                if let Some(record) =
                    parse_simple_record(&line[1..], RecordKind::Current, current_page)
                {
                    db.records.push(record);
                }
            }
            _ => {
                // Unknown record type, skip
            }
        }
    }

    // Apply default magnification if not set
    if db.magnification == 0.0 {
        db.magnification = 1000.0;
    }

    Ok(db)
}

/// Parse value after a colon in header lines
fn parse_value_after_colon(line: &str) -> Option<&str> {
    line.split_once(':').map(|(_, v)| v.trim())
}

/// Parse a box record (hbox or vbox)
/// Format: <file>,<line>,<column>:<x>,<y>,<width>,<height>,<depth>
fn parse_box_record(s: &str, kind: RecordKind, page: usize) -> Option<SynctexRecord> {
    let (loc_part, dims_part) = s.split_once(':')?;
    let loc_parts: Vec<&str> = loc_part.split(',').collect();
    let dims_parts: Vec<&str> = dims_part.split(',').collect();

    if loc_parts.len() < 2 || dims_parts.len() < 5 {
        return None;
    }

    Some(SynctexRecord {
        kind,
        file_tag: loc_parts[0].parse().ok()?,
        line: loc_parts[1].parse().ok()?,
        column: loc_parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0),
        page,
        x: dims_parts[0].parse().ok()?,
        y: dims_parts[1].parse().ok()?,
        width: dims_parts[2].parse().ok()?,
        height: dims_parts[3].parse().ok()?,
        depth: dims_parts[4].parse().ok()?,
    })
}

/// Parse a kern record
/// Format: <file>,<line>,<column>:<x>,<y>,<width>
fn parse_kern_record(s: &str, page: usize) -> Option<SynctexRecord> {
    let (loc_part, dims_part) = s.split_once(':')?;
    let loc_parts: Vec<&str> = loc_part.split(',').collect();
    let dims_parts: Vec<&str> = dims_part.split(',').collect();

    if loc_parts.len() < 2 || dims_parts.len() < 3 {
        return None;
    }

    Some(SynctexRecord {
        kind: RecordKind::Kern,
        file_tag: loc_parts[0].parse().ok()?,
        line: loc_parts[1].parse().ok()?,
        column: loc_parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0),
        page,
        x: dims_parts[0].parse().ok()?,
        y: dims_parts[1].parse().ok()?,
        width: dims_parts[2].parse().ok()?,
        height: 0.0,
        depth: 0.0,
    })
}

/// Parse a simple position record (glue, math, current)
/// Format: <file>,<line>,<column>:<x>,<y>
fn parse_simple_record(s: &str, kind: RecordKind, page: usize) -> Option<SynctexRecord> {
    let (loc_part, dims_part) = s.split_once(':')?;
    let loc_parts: Vec<&str> = loc_part.split(',').collect();
    let dims_parts: Vec<&str> = dims_part.split(',').collect();

    if loc_parts.len() < 2 || dims_parts.len() < 2 {
        return None;
    }

    Some(SynctexRecord {
        kind,
        file_tag: loc_parts[0].parse().ok()?,
        line: loc_parts[1].parse().ok()?,
        column: loc_parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(0),
        page,
        x: dims_parts[0].parse().ok()?,
        y: dims_parts[1].parse().ok()?,
        width: 0.0,
        height: 0.0,
        depth: 0.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_parse_box_record() {
        let record = parse_box_record("1,42,5:72000,720000,100000,12000,2000", RecordKind::Hbox, 1);
        assert!(record.is_some());
        let record = record.unwrap();
        assert_eq!(record.file_tag, 1);
        assert_eq!(record.line, 42);
        assert_eq!(record.column, 5);
        assert_eq!(record.page, 1);
        assert!((record.x - 72000.0).abs() < 0.001);
    }

    #[test]
    fn test_parse_simple_synctex() {
        let content = r#"SyncTeX Version:1
Input:1:main.tex
Magnification:1000
X Offset:0
Y Offset:0
Content:
{1
(1,1,0:72000,720000,100000,12000,2000
)
}
"#;
        let reader = BufReader::new(Cursor::new(content));
        let db = parse_synctex_content(reader).unwrap();

        assert_eq!(db.version, 1);
        assert_eq!(db.files.get(&1), Some(&PathBuf::from("main.tex")));
        assert!(!db.records.is_empty());
        assert_eq!(db.records[0].page, 1);
    }

    #[test]
    fn test_forward_sync() {
        let content = r#"SyncTeX Version:1
Input:1:main.tex
Magnification:1000
X Offset:0
Y Offset:0
Content:
{1
h1,10,0:72000,700000,100000,12000,2000
h1,20,0:72000,650000,100000,12000,2000
}
"#;
        let reader = BufReader::new(Cursor::new(content));
        let db = parse_synctex_content(reader).unwrap();

        let results = db.forward_sync("main.tex", 10);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].page, 1);
    }

    #[test]
    fn test_backward_sync() {
        let content = r#"SyncTeX Version:1
Input:1:main.tex
Magnification:1000
X Offset:0
Y Offset:0
Content:
{1
h1,10,0:72000,700000,100000,12000,2000
h1,20,0:72000,650000,100000,12000,2000
}
"#;
        let reader = BufReader::new(Cursor::new(content));
        let db = parse_synctex_content(reader).unwrap();

        let result = db.backward_sync(1, 72.0, 700.0);
        assert!(result.is_some());
        let loc = result.unwrap();
        assert_eq!(loc.line, 10);
    }
}
