-- 新着作品の著者 (role 1)。登録順 (名前をつなぐ順)。図書カードの URL に使う「最初の著者」は、
-- このうち人物 ID が最小の人物で、export/top.rs が選ぶ (docs/sql.md)。
-- $1: 作品 ID の配列。
SELECT wp.work_id, wp.person_id,
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "person_name!"
FROM work_people wp
JOIN people p ON p.id = wp.person_id
WHERE wp.work_id = ANY($1) AND wp.role_id = 1
ORDER BY wp.work_id, wp.id
