-- 新規公開作品の一覧に載せる人物。人物 ID の順 (現行サイトと同じ)。著者 (role 1) は著者名の欄に、
-- それ以外の全員は翻訳者名等の欄につなぐ (export/whatsnew.rs)。
-- $1: 作品 ID の配列。
SELECT wp.work_id, wp.role_id,
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "person_name!"
FROM work_people wp
JOIN people p ON p.id = wp.person_id
WHERE wp.work_id = ANY($1)
ORDER BY wp.work_id, wp.person_id, wp.id
