use std::collections::HashMap;
use std::hash::Hash;

/// かなのページ (か、き、…) か「その他」のページ ("zz") に載せる sortkey を選ぶ、正規表現と向き。
/// `(pattern, matches)`: `matches` が true なら `pattern` に一致するもの、false なら一致しないもの。
/// 規則は現行サイトのもの (`generator::kana`): 濁音、半濁音、カタカナで始まる読みは清音のひらがなのページに、
/// 先頭のかぎ括弧は読み飛ばす。`kana` が None なら「その他」。
pub fn sortkey_filter(kana: Option<&str>) -> (String, bool) {
    use crate::generator::kana::{ANY_KANA_PATTERN, sortkey_pattern};
    match kana.and_then(sortkey_pattern) {
        Some(pattern) => (pattern, true),
        None => (ANY_KANA_PATTERN.to_string(), false),
    }
}

/// Group a slice of items by a key extracted by the given function
pub fn group_by<T, K, F>(items: &[T], key_fn: F) -> HashMap<K, Vec<&T>>
where
    K: Eq + Hash,
    F: Fn(&T) -> K,
{
    let mut map: HashMap<K, Vec<&T>> = HashMap::new();
    for item in items {
        map.entry(key_fn(item)).or_default().push(item);
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_group_by_empty() {
        let items: Vec<(i32, &str)> = vec![];
        let result = group_by(&items, |item| item.0);
        assert!(result.is_empty());
    }

    #[test]
    fn test_group_by_single_element() {
        let items = vec![(1, "a")];
        let result = group_by(&items, |item| item.0);
        assert_eq!(result.len(), 1);
        assert_eq!(result[&1].len(), 1);
        assert_eq!(result[&1][0].1, "a");
    }

    #[test]
    fn test_group_by_same_key() {
        let items = vec![(1, "a"), (1, "b"), (1, "c")];
        let result = group_by(&items, |item| item.0);
        assert_eq!(result.len(), 1);
        assert_eq!(result[&1].len(), 3);
    }

    #[test]
    fn test_group_by_mixed_keys() {
        let items = vec![(1, "a"), (2, "b"), (1, "c"), (3, "d"), (2, "e")];
        let result = group_by(&items, |item| item.0);
        assert_eq!(result.len(), 3);
        assert_eq!(result[&1].len(), 2);
        assert_eq!(result[&2].len(), 2);
        assert_eq!(result[&3].len(), 1);
    }
    /// 「公開済み」「作業中」の規則は、各 `queries/**/*.sql` に直接書かれている。
    /// 規則 (公開済み = work_status_id 1 で公開日が基準日以前、作業中 = ステータス 3〜15、
    /// または公開日が基準日より後の 1) を変えるときに、書き換え漏れが残らないよう、
    /// `work_status_id` を使う述語が、決まった形のどれかであることを確かめる。
    ///
    /// 形は、作品の表の別名 `w` を含めて決める。別名なしの `work_status_id = 1` も、
    /// この検査で失敗する (別名のない述語は、以前はこの検査から漏れていた)。
    #[test]
    fn queries_state_the_publication_rule_in_one_of_the_known_forms() {
        const FORMS: [&str; 4] = [
            "w.work_status_id = 1 AND w.started_on <= $",
            "w.work_status_id IN (3,4,5,6,7,8,9,10,11,12,13,14,15)",
            "w.work_status_id = 1 AND w.started_on > $",
            // 公開日を 1 日に決めて取る (top_new_works.sql)。
            "w.work_status_id = 1 AND w.started_on = $",
        ];
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("queries");
        let mut seen = 0;
        let mut stack = vec![dir];
        while let Some(path) = stack.pop() {
            for entry in std::fs::read_dir(&path).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let sql = std::fs::read_to_string(&path).unwrap();
                let code: String = sql
                    .lines()
                    .filter(|line| !line.trim_start().starts_with("--"))
                    .collect::<Vec<_>>()
                    .join(" ");
                let code = code.split_whitespace().collect::<Vec<_>>().join(" ");
                for (i, _) in code.match_indices("work_status_id") {
                    // 述語は、別名から始まる。
                    let start = if code[..i].ends_with("w.") { i - 2 } else { i };
                    // `ON ws.id = w.work_status_id` は結合の条件で、規則ではない。
                    if code[..start].trim_end().ends_with('=') {
                        continue;
                    }
                    let predicate = &code[start..];
                    assert!(
                        FORMS.iter().any(|form| predicate.starts_with(form)),
                        "{}: unexpected work_status_id predicate: {}",
                        path.display(),
                        predicate.chars().take(70).collect::<String>()
                    );
                    seen += 1;
                }
            }
        }
        assert!(
            seen > 0,
            "no work_status_id predicate found; is the queries/ path right?"
        );
    }
}
