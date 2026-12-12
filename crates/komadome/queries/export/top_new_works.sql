-- トップページの新着作品 (指定の公開日に公開された作品)。
-- $1: 公開日。
SELECT id, title, subtitle AS "subtitle?", started_on AS "started_on?"
FROM works
WHERE work_status_id = 1
  AND started_on = $1
ORDER BY id ASC
