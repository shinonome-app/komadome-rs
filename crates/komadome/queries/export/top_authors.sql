-- 新着作品の著者 (role 1)。
-- $1: 作品 ID の配列。
SELECT wp.work_id, wp.person_id,
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "person_name!"
FROM work_people wp
JOIN people p ON p.id = wp.person_id
WHERE wp.work_id = ANY($1) AND wp.role_id = 1
ORDER BY wp.work_id, wp.id
