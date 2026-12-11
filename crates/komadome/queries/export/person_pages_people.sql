SELECT id, last_name, first_name AS "first_name?", last_name_kana, first_name_kana AS "first_name_kana?",
       -- Ruby Person#name_en は last_en/first_en どちらかが non-null なら
       -- "{last_en}, {first_en}" を返す (片方 null は空文字列扱いで comma+space を残す)。
       CASE WHEN last_name_en IS NOT NULL OR first_name_en IS NOT NULL
            THEN CONCAT(COALESCE(last_name_en, ''), ', ', COALESCE(first_name_en, ''))
            ELSE NULL END AS "name_en?",
       born_on AS "born_on?", died_on AS "died_on?", copyright_flag AS "copyright_flag!", description AS "description?", sortkey AS "sortkey?"
FROM people
ORDER BY id
