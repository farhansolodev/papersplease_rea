//! The day's headlines (`data.NewsArticleLib`, `play.day.DayNews`;
//! docs/news-txt-format.md), as scripts/reference/news.py. Since milestone
//! 4e, for the bulletin's news page.

use std::cmp::Ordering;

use crate::rand::{make_shuffled, Rand};
use crate::tabtree::Node;

const FILLER_KINDS: [&str; 4] = ["WEATHER", "SPORTS", "POLITICS", "ENTERTAINMENT"];
const WANTED_NEWS_IDS: usize = 3;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Article {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub picture: Option<String>,
    pub stamp: Option<String>,
    /// The bulletin fact it is kept under.
    pub fact: Option<String>,
}

impl Article {
    fn read(node: &Node) -> Article {
        let mut a = Article::default();
        let rest = |n: &Node| Some(n.params[1..].join(" "));
        match node.params[0].as_str() {
            "*" => a.title = rest(node),
            "-" => a.subtitle = rest(node),
            _ => {}
        }
        for line in &node.nodes {
            let word = || line.params.get(1).cloned();
            match line.params[0].as_str() {
                "-" => a.subtitle = rest(line),
                "@" => a.picture = word(),
                "=" => a.fact = word(),
                "$" => a.stamp = word(),
                _ => {}
            }
        }
        a
    }

    fn score(&self) -> i32 {
        let has = |v: &Option<String>, n| if v.is_some() { n } else { 0 };
        has(&self.fact, 1000) + has(&self.title, 100) + has(&self.subtitle, 10) + has(&self.picture, 1)
    }

    /// What the bulletin prints: the title, or without one the subtitle.
    pub fn bulletin_text(&self) -> Option<&str> {
        self.title.as_deref().or(self.subtitle.as_deref())
    }
}

/// `NewsArticle.compare`: the higher score first; two named articles of the
/// same score by name.
fn compare(a: &Article, b: &Article) -> Ordering {
    match (a.score() == b.score(), &a.fact, &b.fact) {
        (true, Some(x), Some(y)) => x.cmp(y),
        _ => b.score().cmp(&a.score()),
    }
}

/// The game's `Array.sort`: a quicksort around the middle item. It does not
/// keep equal items in their order, which decides the order of some days'
/// headlines, so a library sort will not do.
pub fn haxe_sort<T: Clone>(items: &mut [T], compare: &dyn Fn(&T, &T) -> Ordering) {
    fn part<T: Clone>(items: &mut [T], mut lo: isize, hi: isize, compare: &dyn Fn(&T, &T) -> Ordering) {
        loop {
            let pivot = items[((lo + hi) >> 1) as usize].clone();
            let (mut i, mut j) = (lo, hi);
            while i <= j {
                while i < hi && compare(&items[i as usize], &pivot) == Ordering::Less {
                    i += 1;
                }
                while j > lo && compare(&items[j as usize], &pivot) == Ordering::Greater {
                    j -= 1;
                }
                if i > j {
                    break;
                }
                items.swap(i as usize, j as usize);
                i += 1;
                j -= 1;
            }
            if lo < j {
                part(items, lo, j, compare);
            }
            if i >= hi {
                return;
            }
            lo = i;
        }
    }
    if !items.is_empty() {
        part(items, 0, items.len() as isize - 1, compare);
    }
}

fn articles_of(news: &Node, id: &str) -> Vec<Article> {
    news.find(id).map(|n| n.nodes.iter().map(Article::read).collect()).unwrap_or_default()
}

/// `DayNews`: the articles of the day's `ids`, sorted, then fillers drawn
/// until there are three ids. Every article then has a fact name
/// (`NewsDefault0`, ... for those without one of their own).
pub fn day_news(news: &Node, ids: &[String], rand: &mut Rand) -> Result<Vec<Article>, String> {
    let mut articles: Vec<Article> = ids.iter().flat_map(|id| articles_of(news, id)).collect();
    haxe_sort(&mut articles, &compare);
    let missing = WANTED_NEWS_IDS.saturating_sub(ids.len());
    if missing > 0 {
        let order = make_shuffled(rand, FILLER_KINDS.len());
        let mut fillers = Vec::new();
        for &kind in &order[..missing] {
            let choices = articles_of(news, &format!("RANDOM_{}", FILLER_KINDS[kind]));
            // The draw is made even with one choice.
            let pick = (choices.len() as f64 * rand.next_float()) as usize;
            fillers.push(choices.get(pick).cloned().ok_or("a filler headline past the end of its list")?);
        }
        haxe_sort(&mut fillers, &compare);
        articles.extend(fillers);
    }
    let mut unnamed = 0;
    for a in articles.iter_mut().filter(|a| a.fact.is_none()) {
        a.fact = Some(format!("NewsDefault{unnamed}"));
        unnamed += 1;
    }
    Ok(articles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tabtree;

    const NEWS: &str = "RANDOM_WEATHER\n\t- W\nRANDOM_SPORTS\n\t- S\nRANDOM_POLITICS\n\t- P\nRANDOM_ENTERTAINMENT\n\t- E\n\
        DAY\n\t* First of two\n\t* Second of two\nNAMED\n\t- Small\n\t* Big\n\t\t- Under it\n\t\t= NewsX\n";

    #[test]
    fn equal_articles_change_places_and_named_ones_come_first() {
        let news = tabtree::parse(NEWS).unwrap();
        let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let two = day_news(&news, &ids(&["DAY"]), &mut Rand::new(1)).unwrap();
        assert_eq!(two.len(), 4, "two articles of one id and two fillers");
        assert_eq!(two[0].bulletin_text(), Some("Second of two"));
        assert_eq!(two[3].fact.as_deref(), Some("NewsDefault3"));
        let three = day_news(&news, &ids(&["NAMED", "DAY", "NONE"]), &mut Rand::new(1)).unwrap();
        assert_eq!(three.len(), 4, "three ids: no filler");
        assert_eq!((three[0].bulletin_text(), three[0].fact.as_deref()), (Some("Big"), Some("NewsX")));
        assert_eq!(three[3].bulletin_text(), Some("Small"));
    }
}
