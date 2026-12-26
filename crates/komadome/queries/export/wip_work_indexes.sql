-- 作業中の作品を、かな列ごとの 作品一覧 ページ用に取り出す。
-- $1: 基準日。
-- $2: sortkey に当てる正規表現 (export/db_helpers.rs の sortkey_filter)。現行サイトと同じく、濁音、半濁音、
--     カタカナで始まる読みは清音のひらがなのページに載せ、先頭のかぎ括弧は読み飛ばす。
-- $3: true なら $2 に一致するもの (かな列)、false なら一致しないもの ("zz" 列 = かな以外)。
--     sortkey が NULL の作品は、どちらでも対象外。
-- 並びは、現行サイトと同じ、読みの順: sortkey、作品名読み、副題読み (副題読みのないものが先)。最後は id で決める。
-- 欄につなぐ名前は、現行サイトと同じ: 著者名、著者基本名 (著者ごとの基本人物。ない著者は飛ばす)、翻訳者名等
-- (著者以外の全員) は人物 ID の順で、名前に人物 ID を添える。入力者、校正者は耕作員 ID の順。
-- 人物の名前は 1 行に 1 人 (改行でつなぐ)。入力者、校正者は「、」でつなぐ。
-- 文字列の並びは、DB のロケールによらず、文字コードの順 (COLLATE "C")。本番の DB は LOCALE 'C' で、現行サイトと
-- 合うことを確かめたのもこの順 (docs/sql.md)。
SELECT w.id, w.title, w.subtitle AS "subtitle?",
       kt.name AS "kana_type_name?",
       authors.author_text AS "author_text?",
       authors.base_author_text AS "base_author_text?",
       translators.translator_text AS "translator_text?",
       inputers.inputer_text AS "inputer_text?",
       proofreaders.proofreader_text AS "proofreader_text?",
       ws.name AS "work_status_name?",
       w.started_on AS "started_on?",
       teihon.title AS "teihon_title?",
       teihon.publisher AS "teihon_publisher?",
       teihon.input_edition AS "teihon_input_edition?"
FROM works w
LEFT JOIN kana_types kt ON kt.id = w.kana_type_id
LEFT JOIN work_statuses ws ON ws.id = w.work_status_id
LEFT JOIN LATERAL (
    SELECT string_agg(CONCAT(COALESCE(pe.last_name, ''), ' ', COALESCE(pe.first_name, ''), '(', pe.id, ')'), E'\n' ORDER BY wp2.person_id, wp2.id) AS author_text,
           string_agg(base.name, E'\n' ORDER BY wp2.person_id, wp2.id) AS base_author_text
    FROM work_people wp2
    JOIN people pe ON pe.id = wp2.person_id
    LEFT JOIN LATERAL (
        SELECT CONCAT(COALESCE(op.last_name, ''), ' ', COALESCE(op.first_name, ''), '(', op.id, ')') AS name
        FROM base_people bp
        JOIN people op ON op.id = bp.original_person_id
        WHERE bp.person_id = wp2.person_id
        ORDER BY bp.original_person_id
        LIMIT 1
    ) base ON true
    WHERE wp2.work_id = w.id AND wp2.role_id = 1
) authors ON true
LEFT JOIN LATERAL (
    SELECT string_agg(CONCAT(COALESCE(pe.last_name, ''), ' ', COALESCE(pe.first_name, ''), '(', pe.id, ')'), E'\n' ORDER BY wp2.person_id, wp2.id) AS translator_text
    FROM work_people wp2
    JOIN people pe ON pe.id = wp2.person_id
    WHERE wp2.work_id = w.id AND wp2.role_id <> 1
) translators ON true
LEFT JOIN LATERAL (
    SELECT string_agg(wk.name, '、' ORDER BY ww.worker_id, ww.id) AS inputer_text
    FROM work_workers ww
    JOIN workers wk ON wk.id = ww.worker_id
    WHERE ww.work_id = w.id AND ww.worker_role_id = 1
) inputers ON true
LEFT JOIN LATERAL (
    SELECT string_agg(wk.name, '、' ORDER BY ww.worker_id, ww.id) AS proofreader_text
    FROM work_workers ww
    JOIN workers wk ON wk.id = ww.worker_id
    WHERE ww.work_id = w.id AND ww.worker_role_id = 2
) proofreaders ON true
LEFT JOIN LATERAL (
    SELECT ob.title, ob.publisher, ob.input_edition
    FROM original_books ob
    WHERE ob.work_id = w.id AND ob.booktype_id = 1
    ORDER BY ob.id
    LIMIT 1
) teihon ON true
WHERE (w.work_status_id IN (3,4,5,6,7,8,9,10,11,12,13,14,15) OR (w.work_status_id = 1 AND w.started_on > $1))
  AND (w.sortkey ~ $2) = $3
ORDER BY w.sortkey COLLATE "C", w.title_kana COLLATE "C", w.subtitle_kana COLLATE "C" NULLS FIRST, w.id
