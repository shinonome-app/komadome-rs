-- 公開中の作家リストの、かな列ごとの人物と、公開済みの作品数。
--
-- $1: sortkey に当てる式。$3 が true なら LIKE の式 (「か%」)、false なら !~ の正規表現 (かな以外 = "zz" 列)。
-- $2: 基準日。公開済み = work_status_id が 1 で、公開日がこの日以前。
-- $3: 上のとおり。sortkey が NULL の人物は、どちらでも対象外。
-- 並びは、現行サイトと同じ、読みの順: sortkey、姓読み、sortkey2、名読み、姓、名。最後は id で決める。
SELECT p.id AS "id!",
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "name!",
       CONCAT(COALESCE(p.last_name_kana, ''), ' ', COALESCE(p.first_name_kana, '')) AS "name_kana!",
       COUNT(DISTINCT CASE
           WHEN w.work_status_id = 1 AND w.started_on <= $2
           THEN w.id
       END) AS "work_count!",
       p.copyright_flag
FROM people p
LEFT JOIN work_people wp ON wp.person_id = p.id
LEFT JOIN works w ON w.id = wp.work_id
WHERE CASE WHEN $3::bool THEN p.sortkey LIKE $1 ELSE p.sortkey !~ $1 END
GROUP BY p.id, p.last_name, p.first_name, p.last_name_kana,
         p.first_name_kana, p.copyright_flag, p.sortkey, p.sortkey2
ORDER BY p.sortkey, p.last_name_kana, p.sortkey2, p.first_name_kana, p.last_name, p.first_name, p.id
