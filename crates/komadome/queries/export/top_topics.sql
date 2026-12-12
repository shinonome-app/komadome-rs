-- トピック (flag の立ったお知らせの、新しい 10 件)。
SELECT id, title, published_on AS "published_on?"
FROM news_entries
WHERE flag = true AND published_on IS NOT NULL
ORDER BY published_on DESC
LIMIT 10
