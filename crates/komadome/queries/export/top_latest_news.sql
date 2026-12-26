-- 最新のお知らせ (公開日が $1 = 基準日 以前のもの)。
-- 同じ公開日のものは、news.sql の並び (id の大きい順) で先に来るほうを取る。
SELECT id, title, published_on AS "published_on?"
FROM news_entries
WHERE published_on <= $1
ORDER BY published_on DESC, id DESC
LIMIT 1
