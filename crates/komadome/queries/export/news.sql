-- $1 年の、公開済みのお知らせ (公開日が $2 = 基準日 以前のもの)。
SELECT id, title, body, published_on, flag
FROM news_entries
WHERE extract(year FROM published_on)::int = $1 AND published_on <= $2
ORDER BY published_on DESC, id ASC
