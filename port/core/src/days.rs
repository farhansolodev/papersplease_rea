//! The table of days (`Days.csv`, docs/days-csv-format.md): each row a
//! property, each column a day. Since milestone 4e, for the bulletin; the
//! rest of a day's settings come with milestone 5.

pub struct DaysTable {
    rows: Vec<Vec<String>>,
}

/// Comma-separated rows; a "quoted" cell may hold commas, line breaks and
/// doubled quotes.
fn csv(text: &str) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut cell) = (Vec::new(), Vec::new(), String::new());
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut cell)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            c => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

impl DaysTable {
    pub fn parse(text: &str) -> DaysTable {
        let rows = csv(text).into_iter().map(|r| r.into_iter().map(|c| c.trim().to_string()).collect()).collect();
        DaysTable { rows }
    }

    /// The cell of a day (its column's name) and a property; empty when
    /// there is none.
    pub fn cell(&self, day: &str, property: &str) -> &str {
        let column = self.rows.first().and_then(|r| r.iter().position(|c| c == day));
        let row = self.rows.iter().find(|r| r[0] == property);
        match (column, row) {
            (Some(c), Some(r)) => r.get(c).map_or("", String::as_str),
            _ => "",
        }
    }

    /// `getAccumulatedRow`: the names in force on a day. `+Name` stays from
    /// its day on, `-Name` ends it, a plain name counts on its day only.
    pub fn accumulated(&self, day: &str, property: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for column in self.rows.first().map_or(&[][..], |r| &r[1.min(r.len())..]) {
            for item in crate::script::split_and_trim(self.cell(column, property), '\n') {
                if let Some(name) = item.strip_prefix('+') {
                    out.push(name.to_string());
                } else if let Some(name) = item.strip_prefix('-') {
                    if let Some(at) = out.iter().position(|n| n == name) {
                        out.remove(at);
                    }
                } else if column == day {
                    out.push(item);
                }
            }
            if column == day {
                break;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_carry_over_until_they_are_taken_back() {
        let t = DaysTable::parse("DAY,1,2,3\nR,\"+A\nB\",+C,\"-A\nD\"\n");
        assert_eq!(t.accumulated("1", "R"), ["A", "B"]);
        assert_eq!(t.accumulated("2", "R"), ["A", "C"]);
        assert_eq!(t.accumulated("3", "R"), ["C", "D"]);
    }

    #[test]
    fn cells_may_hold_commas_quotes_and_line_breaks() {
        let t = DaysTable::parse("DAY,1,2\r\n\"TEXT\n\",\"a, \"\"b\"\"\nc \",d\r\nLAST,,x");
        assert_eq!(t.cell("1", "TEXT"), "a, \"b\"\nc");
        assert_eq!(t.cell("2", "TEXT"), "d");
        assert_eq!((t.cell("1", "LAST"), t.cell("2", "LAST")), ("", "x"));
        assert_eq!((t.cell("3", "LAST"), t.cell("1", "NONE")), ("", ""));
    }
}
