-- 最新のお知らせ (公開日のあるもの)。
SELECT id, title, published_on AS "published_on?"
FROM news_entries
WHERE published_on IS NOT NULL
ORDER BY published_on DESC
LIMIT 1
