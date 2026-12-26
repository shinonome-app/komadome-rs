-- 図書カードに載せる人物。役割 (著者、翻訳者、...) ごとに、人物 ID の順。
-- 先頭の著者が、カードを置く「最初の著者」になる (docs/sql.md)。
-- $1: 作品 ID の配列。
SELECT wp.work_id, wp.person_id, wp.role_id,
       r.name AS "role_name!",
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "person_name!",
       CONCAT(COALESCE(p.last_name_kana, ''), ' ', COALESCE(p.first_name_kana, '')) AS "person_name_kana!",
       -- Ruby Person#name_en に合わせる ("{last_en}, {first_en}"、片方がなければ空文字列)。
       -- どちらもなければ (NULL でも空文字列でも) NULL: 図書カードは「ローマ字表記」の行を出さない。
       CASE WHEN COALESCE(p.last_name_en, '') <> '' OR COALESCE(p.first_name_en, '') <> ''
            THEN CONCAT(COALESCE(p.last_name_en, ''), ', ', COALESCE(p.first_name_en, ''))
            ELSE NULL END AS "person_name_en?",
       p.born_on, p.died_on,
       p.description AS person_description,
       p.copyright_flag AS "copyright_flag!"
FROM work_people wp
JOIN people p ON p.id = wp.person_id
JOIN roles r ON r.id = wp.role_id
WHERE wp.work_id = ANY($1)
ORDER BY wp.work_id, wp.role_id, wp.person_id, wp.id
