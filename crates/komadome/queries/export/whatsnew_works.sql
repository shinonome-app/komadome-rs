-- $1 年に公開された、公開済みの作品 (新しい順)。
-- $1: 年。$2: 基準日。公開済み = work_status_id が 1 で、公開日がこの日以前。
SELECT w.id, w.title, w.subtitle AS "subtitle?", w.started_on AS "started_on?"
FROM works w
WHERE w.work_status_id = 1 AND w.started_on <= $2
  AND w.started_on IS NOT NULL
  AND extract(year FROM w.started_on)::int = $1
ORDER BY w.started_on DESC, w.id ASC
