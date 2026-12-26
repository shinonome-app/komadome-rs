SELECT id, last_name, first_name AS "first_name?", last_name_kana, first_name_kana AS "first_name_kana?",
       -- Ruby Person#name_en に合わせる ("{last_en}, {first_en}"、片方がなければ空文字列)。
       -- どちらもなければ (NULL でも空文字列でも) NULL: 作家ページは「ローマ字表記」の行を出さない。
       CASE WHEN COALESCE(last_name_en, '') <> '' OR COALESCE(first_name_en, '') <> ''
            THEN CONCAT(COALESCE(last_name_en, ''), ', ', COALESCE(first_name_en, ''))
            ELSE NULL END AS "name_en?",
       born_on AS "born_on?", died_on AS "died_on?", copyright_flag AS "copyright_flag!", description AS "description?", sortkey AS "sortkey?"
FROM people
ORDER BY id
