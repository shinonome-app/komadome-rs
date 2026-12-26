-- 作業中の作品を、かな列ごとの 作品一覧 ページ用に取り出す。
-- $1: 基準日。
-- $2: sortkey に当てる正規表現。
-- $3: true なら $2 に一致するもの (かな列)、false なら一致しないもの ("zz" 列 = かな以外)。
--     sortkey が NULL の作品は、どちらでも対象外。
-- 並びは、現行サイトと同じ、読みの順: sortkey、作品名読み、副題読み (副題読みのないものが先)。最後は id で決める。
-- 翻訳者、入力者、校正者は、登録順 (work_people.id、work_workers.id) に並べてつなぐ。
SELECT w.id, w.title, w.subtitle AS "subtitle?",
       kt.name AS "kana_type_name?",
       CONCAT(COALESCE(author_p.last_name, ''), ' ', COALESCE(author_p.first_name, '')) AS "author_name?",
       author_p.id AS "author_id?",
       CASE WHEN orig_p.id IS NULL THEN NULL
            ELSE CONCAT(COALESCE(orig_p.last_name, ''), ' ', COALESCE(orig_p.first_name, ''))
       END AS "base_author_name?",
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
    SELECT pe.id, pe.last_name, pe.first_name
    FROM work_people wp2
    JOIN people pe ON pe.id = wp2.person_id
    WHERE wp2.work_id = w.id AND wp2.role_id = 1
    ORDER BY wp2.person_id, wp2.id
    LIMIT 1
) author_p ON true
LEFT JOIN base_people bp ON bp.person_id = author_p.id
LEFT JOIN people orig_p ON orig_p.id = bp.original_person_id
LEFT JOIN LATERAL (
    SELECT string_agg(CONCAT(COALESCE(pe.last_name, ''), ' ', COALESCE(pe.first_name, '')), ', ' ORDER BY wp2.id) AS translator_text
    FROM work_people wp2
    JOIN people pe ON pe.id = wp2.person_id
    WHERE wp2.work_id = w.id AND wp2.role_id = 2
) translators ON true
LEFT JOIN LATERAL (
    SELECT string_agg(wk.name, '、' ORDER BY ww.id) AS inputer_text
    FROM work_workers ww
    JOIN workers wk ON wk.id = ww.worker_id
    WHERE ww.work_id = w.id AND ww.worker_role_id = 1
) inputers ON true
LEFT JOIN LATERAL (
    SELECT string_agg(wk.name, '、' ORDER BY ww.id) AS proofreader_text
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
ORDER BY w.sortkey, w.title_kana, w.subtitle_kana NULLS FIRST, w.id
