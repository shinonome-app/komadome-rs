-- トピック (flag の立った、公開日が $1 = 基準日 以前のお知らせの、新しい 10 件)。
-- 同じ公開日のものは、news.sql と同じく id の大きい順 (現行サイトと同じ)。
SELECT id, title, published_on AS "published_on?"
FROM news_entries
WHERE flag = true AND published_on <= $1
ORDER BY published_on DESC, id DESC
LIMIT 10
