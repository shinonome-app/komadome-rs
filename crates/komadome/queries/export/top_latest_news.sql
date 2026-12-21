-- 最新のお知らせ (公開日が $1 = 基準日 以前のもの)。
SELECT id, title, published_on AS "published_on?"
FROM news_entries
WHERE published_on <= $1
ORDER BY published_on DESC
LIMIT 1
