-- 作業中の作品を持つ人物 (どの役割でも) と、その作品数。
-- $1: 基準日。
SELECT p.id AS "id!",
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "name!",
       COUNT(DISTINCT w.id) AS "work_count!"
FROM people p
JOIN work_people wp ON wp.person_id = p.id
JOIN works w ON w.id = wp.work_id
WHERE (w.work_status_id IN (3,4,5,6,7,8,9,10,11,12,13,14,15) OR (w.work_status_id = 1 AND w.started_on > $1))
GROUP BY p.id, p.last_name, p.first_name
HAVING COUNT(DISTINCT w.id) > 0
ORDER BY p.id
