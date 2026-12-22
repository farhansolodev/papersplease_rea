//! The game's tab-indented text files (`data.TabParser`, `data.Node`,
//! `app.StringUtil.splitQuoted`; docs/tab-tree-format.md), as
//! scripts/reference/tabtree.py reads them. Since milestone 4e, for
//! `News.txt`.
//!
//! Not here yet: the templates of `Errors.txt`.

/// One line and the lines indented under it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Node {
    pub params: Vec<String>,
    pub nodes: Vec<Node>,
}

impl Node {
    /// The first child whose first word is `word`.
    pub fn find(&self, word: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.params.first().is_some_and(|p| p == word))
    }
}

/// Words: a "double quoted" run (a backslash keeps the next character from
/// ending it), or a run without spaces.
fn split_quoted(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        if let Some(inner) = rest.strip_prefix('"') {
            let mut escaped = false;
            let close = inner.char_indices().find(|&(_, c)| {
                let ends = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                ends
            });
            if let Some((end, _)) = close {
                out.push(inner[..end].to_string());
                rest = inner[end + 1..].trim_start();
                continue;
            }
        }
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        out.push(rest[..end].to_string());
        rest = rest[end..].trim_start();
    }
    out
}

/// A line's words. One that starts with a quote and a space is speech: its
/// first word is the quote itself.
fn words(line: &str) -> Vec<String> {
    let start = line.trim_start();
    if let Some(speech) = start.strip_prefix('"').filter(|s| s.starts_with(char::is_whitespace)) {
        let mut out = vec!["\"".to_string()];
        out.extend(split_quoted(speech));
        return out;
    }
    split_quoted(line)
}

fn without_block_comments(text: &str) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("#*") {
        out.push_str(&rest[..start]);
        let end = rest[start..].find("*#").ok_or("unclosed block comment")?;
        rest = &rest[start + end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

/// The children one tab deeper than `depth`, from line `at` on.
fn children(lines: &[(usize, &str)], at: &mut usize, depth: usize) -> Result<Vec<Node>, String> {
    let mut out = Vec::new();
    while let Some(&(number, line)) = lines.get(*at) {
        let indent = line.len() - line.trim_start_matches('\t').len();
        if indent < depth {
            break;
        }
        if indent > depth {
            return Err(format!("invalid indent on line {number} ({indent})"));
        }
        *at += 1;
        let params = words(line);
        out.push(Node { params, nodes: children(lines, at, depth + 1)? });
    }
    Ok(out)
}

/// The file as a tree: `#` starts a comment, `#*` to `*#` is one, blank
/// lines do not count.
pub fn parse(text: &str) -> Result<Node, String> {
    let text = without_block_comments(text)?;
    let lines: Vec<(usize, &str)> = text
        .split('\n')
        .enumerate()
        .map(|(i, l)| (i + 1, l.split('#').next().unwrap_or("")))
        .filter(|(_, l)| !l.trim().is_empty())
        .collect();
    let mut at = 0;
    Ok(Node { params: Vec::new(), nodes: children(&lines, &mut at, 0)? })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_words_comments_and_indents() {
        let t = parse("ONE two \"three four\" # gone\n\t* Title here\n\t\t- Sub\n#* a\n\tb *#\n\nTWO\n\t\" Hello \"there you\"\n").unwrap();
        assert_eq!(t.nodes.len(), 2);
        assert_eq!(t.nodes[0].params, ["ONE", "two", "three four"]);
        assert_eq!(t.nodes[0].nodes[0].params, ["*", "Title", "here"]);
        assert_eq!(t.nodes[0].nodes[0].nodes[0].params, ["-", "Sub"]);
        assert_eq!(t.find("TWO").unwrap().nodes[0].params, ["\"", "Hello", "there you"]);
        assert!(parse("A\n\t\tB\n").is_err());
        assert!(parse("#* open").is_err());
    }
}
