-- 公開済みの作品の数。
-- $1: 基準日。公開済み = work_status_id が 1 で、公開日がこの日以前。
SELECT COUNT(*) AS "count!"
FROM works w
WHERE w.work_status_id = 1 AND w.started_on <= $1
