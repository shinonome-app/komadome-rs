-- 作品ごとの関係者 (著者、翻訳者、編者)。作家ページの work_people に使う。
-- $1: 作品 ID の配列。
-- 人物 ID の順 (現行サイトと同じ。役割では分けない)。
SELECT wp.work_id, wp.person_id,
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "name!",
       r.name AS "role_name?",
       wp.role_id
FROM work_people wp
JOIN people p ON p.id = wp.person_id
LEFT JOIN roles r ON r.id = wp.role_id
WHERE wp.work_id = ANY($1)
ORDER BY wp.work_id, wp.person_id, wp.id
