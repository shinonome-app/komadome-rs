-- 著作権存続中の人物が関わる、公開済みの作品の数。
-- $1: 基準日。
SELECT COUNT(DISTINCT w.id) AS "count!"
FROM works w
JOIN work_people wp ON wp.work_id = w.id
JOIN people p ON p.id = wp.person_id
WHERE w.work_status_id = 1 AND w.started_on <= $1
  AND p.copyright_flag = true
