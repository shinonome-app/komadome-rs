-- $1 年の、公開済みのお知らせ (公開日が $2 = 基準日 以前のもの)。
-- 並びは、現行サイトと同じ: 公開日の新しい順。同じ公開日のものは id の大きい順 (あとから書いたものが先。
-- 旧システムの「order by opendate desc, id desc」)。
SELECT id, title, body, published_on, flag
FROM news_entries
WHERE extract(year FROM published_on)::int = $1 AND published_on <= $2
ORDER BY published_on DESC, id DESC
