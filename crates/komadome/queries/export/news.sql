SELECT id, title, body, published_on, flag
FROM news_entries
WHERE extract(year FROM published_on)::int = $1
ORDER BY published_on DESC, id ASC
