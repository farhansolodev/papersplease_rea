//! The game's tab-indented text files (`data.TabParser`, `data.Node`,
//! `app.StringUtil.splitQuoted`; docs/tab-tree-format.md), as
//! scripts/reference/tabtree.py reads them. Since milestone 4e, for
//! `News.txt`.
//! The templates of `Errors.txt` since milestone 5a1.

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

/// A template's lines with `$1`, `$2`, ... replaced; a word with `*name` or
/// `*name:variant` in it becomes `name`.
fn filled(template: &Node, arguments: &[String]) -> Node {
    let word = |w: &String| {
        let mut w = w.clone();
        for (i, a) in arguments.iter().enumerate() {
            w = w.replace(&format!("${}", i + 1), a);
        }
        match w.split_once('*') {
            Some((_, name)) => name.split(':').next().unwrap_or("").to_string(),
            None => w,
        }
    };
    Node { params: template.params.iter().map(word).collect(), nodes: template.nodes.iter().map(|n| filled(n, arguments)).collect() }
}

/// `expandParams`: a line's first `$Name` (with what follows it) is replaced
/// by the top-level template `*Name`, whose lines go before the line's own.
pub fn expand_templates(root: &mut Node) -> Result<(), String> {
    fn expand(node: &mut Node, root: &Node) -> Result<(), String> {
        if let Some(at) = node.params.iter().position(|p| p.starts_with('$') && p.chars().count() >= 3) {
            let name = format!("*{}", &node.params[at][1..]);
            let template = root.find(&name).ok_or_else(|| format!("template not found: {name}"))?;
            let mut new = filled(template, &node.params[at + 1..]);
            node.params.truncate(at);
            node.params.append(&mut new.params);
            new.nodes.append(&mut node.nodes);
            node.nodes = new.nodes;
        }
        node.nodes.iter_mut().try_for_each(|n| expand(n, root))
    }
    let templates = root.clone();
    expand(root, &templates)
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

    #[test]
    fn a_template_fills_a_line() {
        let mut t = parse("*Pair\n\t! A/$1\n\t! B/$1\nErr $Pair Doc\n\t! Own\n").unwrap();
        expand_templates(&mut t).unwrap();
        let e = t.find("Err").unwrap();
        assert_eq!(e.params, ["Err", "Pair"]);
        assert_eq!(e.nodes.iter().map(|n| n.params[1].as_str()).collect::<Vec<_>>(), ["A/Doc", "B/Doc", "Own"]);
    }
}
