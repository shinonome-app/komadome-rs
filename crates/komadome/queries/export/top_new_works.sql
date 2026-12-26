-- トップページの新着作品 (指定の公開日に公開された作品)。
-- $1: 公開日。top_latest_date.sql が返した日 (基準日以前) を渡すので、ここでは基準日と比べない。
SELECT w.id, w.title, w.subtitle AS "subtitle?", w.started_on AS "started_on?"
FROM works w
WHERE w.work_status_id = 1 AND w.started_on = $1
ORDER BY w.id ASC
