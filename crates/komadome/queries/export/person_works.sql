-- 作家ページに載せる作品。公開済みか、作業中かを、$3 で選ぶ。
--
-- $1: 人物 ID の配列。
-- $2: 基準日。公開済み = work_status_id が 1 で、公開日がこの日以前。
--     作業中 = 作業中のステータス (3〜15。12 は入力取り消し)、または公開日がこの日より後の公開済み。
-- $3: true なら公開済みの作品、false なら作業中の作品。
-- 並びは、現行サイトと同じ、読みの順: sortkey、作品名読み、副題読み (副題読みのないものが先)。最後は id で決める。
-- 文字列の並びは、DB のロケールによらず、文字コードの順 (COLLATE "C")。本番の DB は LOCALE 'C' で、現行サイトと
-- 合うことを確かめたのもこの順 (docs/sql.md)。
SELECT wp.person_id, w.id AS work_id, w.title, w.title_kana AS "title_kana?", w.subtitle AS "subtitle?",
       w.sortkey AS "sortkey?", w.subtitle_kana AS "subtitle_kana?",
       r.name AS "role_name?", wp.role_id,
       kt.name AS "kana_type_name?",
       (SELECT wp2.person_id FROM work_people wp2
        WHERE wp2.work_id = w.id AND wp2.role_id = 1
        ORDER BY wp2.person_id, wp2.id LIMIT 1) AS "card_person_id?"
FROM work_people wp
JOIN works w ON w.id = wp.work_id
LEFT JOIN roles r ON r.id = wp.role_id
LEFT JOIN kana_types kt ON kt.id = w.kana_type_id
WHERE wp.person_id = ANY($1)
  AND (($3::bool AND w.work_status_id = 1 AND w.started_on <= $2)
    OR (NOT $3::bool AND (w.work_status_id IN (3,4,5,6,7,8,9,10,11,12,13,14,15)
                          OR (w.work_status_id = 1 AND w.started_on > $2))))
ORDER BY wp.person_id, w.sortkey COLLATE "C", w.title_kana COLLATE "C", w.subtitle_kana COLLATE "C" NULLS FIRST, w.id
