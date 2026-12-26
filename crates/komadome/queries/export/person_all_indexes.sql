-- 登録全作家の かな列ごとの 作家リスト。
-- $1: sortkey に当てる式。$3 が true なら LIKE の式 (「か%」)、false なら !~ の正規表現 (かな以外 = "zz" 列)。
-- $2: 基準日。
-- $3: 上のとおり。sortkey が NULL の人物は、どちらでも対象外。
-- 並びは、公開中の作家リスト (person_indexes.sql) と同じ、読みの順。
-- (sortkey、姓読み、sortkey2、名読み、姓、名、id)
SELECT p.id AS "id!",
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "name!",
       (SELECT COUNT(DISTINCT w.id)
        FROM work_people wp
        JOIN works w ON w.id = wp.work_id
        WHERE wp.person_id = p.id
          AND w.work_status_id = 1 AND w.started_on <= $2
       ) AS "published_count!",
       (SELECT COUNT(DISTINCT w.id)
        FROM work_people wp
        JOIN works w ON w.id = wp.work_id
        WHERE wp.person_id = p.id
          AND (w.work_status_id IN (3,4,5,6,7,8,9,10,11,12,13,14,15) OR (w.work_status_id = 1 AND w.started_on > $2))
       ) AS "unpublished_count!",
       (SELECT COUNT(DISTINCT w.id)
        FROM work_people wp
        JOIN works w ON w.id = wp.work_id
        WHERE wp.person_id = p.id
       ) AS "total_count!",
       p.copyright_flag
FROM people p
WHERE CASE WHEN $3::bool THEN p.sortkey LIKE $1 ELSE p.sortkey !~ $1 END
ORDER BY p.sortkey, p.last_name_kana, p.sortkey2, p.first_name_kana, p.last_name, p.first_name, p.id
