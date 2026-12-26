-- 指定年に公開された作品の、最新の公開日 (なければ NULL)。
-- $1: 基準日。公開済み = work_status_id が 1 で、公開日がこの日以前。$2: 年。
SELECT MAX(w.started_on) AS "started_on?"
FROM works w
WHERE w.work_status_id = 1 AND w.started_on <= $1
  AND w.started_on IS NOT NULL
  AND extract(year FROM w.started_on)::int = $2
