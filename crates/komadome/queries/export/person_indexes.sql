-- 公開中の作家リストの、かな列ごとの人物と、公開済みの作品数。
--
-- $1: sortkey に当てる式。$3 が true なら LIKE の式 (「か%」)、false なら !~ の正規表現 (かな以外 = "zz" 列)。
-- $2: 基準日。公開済み = work_status_id が 1 で、公開日がこの日以前。
-- $3: 上のとおり。sortkey が NULL の人物は、どちらでも対象外。
-- 並びは、現行サイトと同じ、読みの順: sortkey、姓読み、sortkey2、名読み、姓、名。最後は id で決める。
-- 件数は、現行サイトと同じく、人物と作品の組 (work_people の行) を数える: 著者と翻訳者を兼ねる作品は 2 件。
-- base_person_*: 別名の人物の基本人物 (base_people)。一覧で「(→基本人物)」と出す。人物 0 (著者なし) は載せない。
SELECT p.id AS "id!",
       CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "name!",
       CONCAT(COALESCE(p.last_name_kana, ''), ' ', COALESCE(p.first_name_kana, '')) AS "name_kana!",
       COUNT(CASE
           WHEN w.work_status_id = 1 AND w.started_on <= $2
           THEN 1
       END) AS "work_count!",
       COALESCE((SELECT array_agg(bp.original_person_id ORDER BY bp.original_person_id)
                 FROM base_people bp WHERE bp.person_id = p.id), '{}') AS "base_person_ids!",
       COALESCE((SELECT array_agg(CONCAT(COALESCE(op.last_name, ''), ' ', COALESCE(op.first_name, '')) ORDER BY bp.original_person_id)
                 FROM base_people bp JOIN people op ON op.id = bp.original_person_id
                 WHERE bp.person_id = p.id), '{}') AS "base_person_names!",
       p.copyright_flag
FROM people p
LEFT JOIN work_people wp ON wp.person_id = p.id
LEFT JOIN works w ON w.id = wp.work_id
WHERE CASE WHEN $3::bool THEN p.sortkey LIKE $1 ELSE p.sortkey !~ $1 END
  AND p.id <> 0
GROUP BY p.id, p.last_name, p.first_name, p.last_name_kana,
         p.first_name_kana, p.copyright_flag, p.sortkey, p.sortkey2
ORDER BY p.sortkey, p.last_name_kana, p.sortkey2, p.first_name_kana, p.last_name, p.first_name, p.id
