use std::collections::HashMap;
use std::hash::Hash;

/// kana 文字すべてにマッチする正規表現パターン (Ruby の KANA_PATTERN と同一)。
/// sortkey が kana で始まるか (= 五十音のどの列に属するか) の判定に使う。
pub const KANA_PATTERN: &str =
    "^[あいうえおか-もやゆよら-ろわをんアイウエオカ-モヤユヨラ-ロワヲンヴ]";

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
    /// 規則 (公開済み = work_status_id 1 で公開日が基準日以前、作業中 = ステータス 3〜11、
    /// または公開日が基準日より後の 1) を変えるときに、書き換え漏れが残らないよう、
    /// `work_status_id` を使う述語が、この 3 つの形のどれかであることを確かめる。
    #[test]
    fn queries_state_the_publication_rule_in_one_of_three_forms() {
        const FORMS: [&str; 3] = [
            "= 1 AND w.started_on <= $",
            "IN (3,4,5,6,7,8,9,10,11)",
            "= 1 AND w.started_on > $",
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
                for (i, _) in code.match_indices("w.work_status_id ") {
                    // `ON ws.id = w.work_status_id` は結合の条件で、規則ではない。
                    if code[..i].trim_end().ends_with('=') {
                        continue;
                    }
                    let rest = &code[i + "w.work_status_id ".len()..];
                    assert!(
                        FORMS.iter().any(|form| rest.starts_with(form)),
                        "{}: unexpected work_status_id predicate: {}",
                        path.display(),
                        &rest[..rest.len().min(60)]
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
