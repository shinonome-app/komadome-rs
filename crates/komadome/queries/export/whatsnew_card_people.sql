-- 作品ごとの、最初の著者 (role 1 のうち、人物 ID が最小) の人物 ID。図書カードのパスに使う。
-- $1: 作品 ID の配列。
SELECT DISTINCT ON (wp.work_id) wp.work_id AS "work_id!", wp.person_id AS "person_id!"
FROM work_people wp
WHERE wp.work_id = ANY($1) AND wp.role_id = 1
ORDER BY wp.work_id, wp.person_id, wp.id
