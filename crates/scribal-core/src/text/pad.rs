//! Table padding: `utils.reformat_table` and `utils.pad_tables_in_text`.

use crate::error::{Error, ErrorKind, Result};
use crate::text::chars::{py_len, rstrip, strip};

/// The marker the writer puts around each table when `pad_tables` is set.
pub const TABLE_MARKER_FOR_PAD: &str = "special_marker_for_table_padding";

fn is_separator(line: &str) -> bool {
    let s = strip(line);
    s.contains('-') && s.contains('|') && s.chars().all(|c| c == '-' || c == '|')
}

fn pad_to(out: &mut String, cell: &str, width: usize, filler: char) {
    out.push_str(cell);
    for _ in py_len(cell)..width {
        out.push(filler);
    }
}

/// `utils.reformat_table(lines, right_margin)`.
pub fn reformat_table(lines: &[&str], right_margin: usize) -> Result<Vec<String>> {
    if lines.is_empty() {
        return Err(Error::new(ErrorKind::Index, "list index out of range"));
    }
    let mut widths: Vec<usize> = Vec::new();
    for line in lines {
        for (i, cell) in line.split('|').enumerate() {
            let w = py_len(rstrip(cell)) + right_margin;
            match widths.get_mut(i) {
                Some(old) => *old = (*old).max(w),
                None => widths.push(w),
            }
        }
    }
    let mut out = Vec::with_capacity(lines.len());
    for line in lines {
        let sep = is_separator(line);
        let (mut text, filler) = if sep {
            (String::from("|-"), '-')
        } else {
            (String::from("| "), ' ')
        };
        for (i, cell) in line.split('|').enumerate() {
            if i > 0 {
                text.push('|');
            }
            pad_to(&mut text, rstrip(cell), widths[i], filler);
        }
        text.push('|');
        out.push(text);
    }
    Ok(out)
}

/// `utils.pad_tables_in_text(text, right_margin)`.
pub fn pad_tables_in_text(text: &str, right_margin: usize) -> Result<String> {
    if !text.contains(TABLE_MARKER_FOR_PAD) {
        return Ok(text.to_owned());
    }
    let mut out: Vec<String> = Vec::new();
    let mut table: Vec<&str> = Vec::new();
    let mut in_table = false;
    for line in text.split('\n') {
        if line.contains(TABLE_MARKER_FOR_PAD) {
            in_table = !in_table;
            if !in_table {
                out.extend(reformat_table(&table, right_margin)?);
                table.clear();
                out.push(String::new());
            }
            continue;
        }
        if in_table {
            table.push(line);
        } else {
            out.push(line.to_owned());
        }
    }
    Ok(out.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_like_the_spec() {
        let t = |l: &[&str], m| reformat_table(l, m).unwrap();
        assert_eq!(
            t(&["a| bb", "---|---", "ccc| d"], 1),
            ["| a   | bb |", "|-----|----|", "| ccc | d  |"]
        );
        assert_eq!(
            t(&["a| bb", "---|---", "ccc| d"], 0),
            ["| a  | bb|", "|----|---|", "| ccc| d |"]
        );
        assert_eq!(
            t(&["a", "---", "ccc"], 1),
            ["| a   |", "| --- |", "| ccc |"]
        );
        assert_eq!(t(&["|"], 1), ["|  | |"]);
        assert_eq!(
            t(&["a| b", ":---|---:"], 1),
            ["| a    | b   |", "| :--- |---: |"]
        );
        assert_eq!(
            t(&["a| b", "---|---", "c| d| e| f"], 1),
            ["| a   | b  |", "|-----|----|", "| c   | d  | e | f |"]
        );
        let m = TABLE_MARKER_FOR_PAD;
        let text = format!("before\n{m}\na| b\n---|---\nc| d\n{m}\nafter");
        assert_eq!(
            pad_tables_in_text(&text, 1).unwrap(),
            "before\n| a   | b  |\n|-----|----|\n| c   | d  |\n\nafter"
        );
        assert_eq!(pad_tables_in_text(&format!("{m}\na| b\n"), 1).unwrap(), "");
        assert!(reformat_table(&[], 1).is_err());
    }
}
