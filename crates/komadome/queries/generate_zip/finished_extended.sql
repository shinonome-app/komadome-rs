-- 公開中の作品と人物の一覧、拡充版 (CSV zip)。現行サイトの CSV (旧システムの makeinpcsv.php) と同じ行を、
-- 同じ並びで取り出す。
-- $1: 基準日。
--
-- 行と並びは basic.sql と同じ: 作品と人物 (役割を問わない) の組ごとに 1 行、人物の読み、作品の読みの順。
-- 分類番号は、最初の分類 (ID の最も小さいもの) を「分類名 分類番号」(「NDC 913」) で出す。
-- 底本、底本の親本は、それぞれ 2 冊まで、ID の順 (旧システムは順序を決めていない)。
-- ファイルは、ファイル種別の順 (同じ種別は ID の順) に並べて渡し、どれをテキスト、XHTML/HTML の列に出すかは
-- 呼び出し側 (finished_extended.rs) が旧システムと同じ手順で選ぶ。
SELECT
    w.id AS work_id,
    w.title,
    w.title_kana AS "title_kana?",
    w.sortkey AS "work_sortkey?",
    w.subtitle AS "subtitle?",
    w.subtitle_kana AS "subtitle_kana?",
    w.original_title AS "original_title?",
    w.first_appearance AS "first_appearance?",
    bc.label AS "bibclass_label?",
    kt.name AS "kana_type_name?",
    w.copyright_flag AS work_copyright_flag,
    w.started_on AS "started_on?",
    w.updated_at AS "work_updated_at?",
    (SELECT person_id FROM work_people
     WHERE work_id = w.id AND role_id = 1 ORDER BY person_id, id LIMIT 1) AS "first_author_id?",

    p.id AS person_id,
    p.last_name AS "last_name?",
    p.first_name AS "first_name?",
    p.last_name_kana AS "last_name_kana?",
    p.first_name_kana AS "first_name_kana?",
    p.sortkey AS "person_sortkey?",
    p.sortkey2 AS person_sortkey2,
    p.last_name_en AS "last_name_en?",
    p.first_name_en AS "first_name_en?",

    r.name AS "role_name?",
    p.born_on AS "born_on?",
    p.died_on AS "died_on?",
    p.copyright_flag AS person_copyright_flag,

    teihon.arr AS "teihon_json?",
    oyahon.arr AS "oyahon_json?",

    COALESCE(
        (SELECT string_agg(wkr.name, '、' ORDER BY ww.worker_id, ww.id)
         FROM work_workers ww JOIN workers wkr ON wkr.id = ww.worker_id
         WHERE ww.work_id = w.id AND ww.worker_role_id = 1),
        ''
    ) AS "inputer_text?",
    COALESCE(
        (SELECT string_agg(wkr.name, '、' ORDER BY ww.worker_id, ww.id)
         FROM work_workers ww JOIN workers wkr ON wkr.id = ww.worker_id
         WHERE ww.work_id = w.id AND ww.worker_role_id = 2),
        ''
    ) AS "proofreader_text?",

    files.arr AS "files_json?"

FROM works w
JOIN work_people wp ON wp.work_id = w.id
JOIN people p ON p.id = wp.person_id
JOIN roles r ON r.id = wp.role_id
LEFT JOIN kana_types kt ON kt.id = w.kana_type_id

LEFT JOIN LATERAL (
    SELECT CONCAT(name, ' ', num) AS label FROM bibclasses WHERE work_id = w.id ORDER BY id LIMIT 1
) bc ON TRUE

LEFT JOIN LATERAL (
    SELECT json_agg(json_build_object(
        'title', title,
        'publisher', publisher,
        'first_pubdate', first_pubdate,
        'input_edition', input_edition,
        'proof_edition', proof_edition
    ) ORDER BY id) AS arr
    FROM original_books WHERE work_id = w.id AND booktype_id = 1
) teihon ON TRUE
LEFT JOIN LATERAL (
    SELECT json_agg(json_build_object(
        'title', title,
        'publisher', publisher,
        'first_pubdate', first_pubdate
    ) ORDER BY id) AS arr
    FROM original_books WHERE work_id = w.id AND booktype_id = 2
) oyahon ON TRUE

LEFT JOIN LATERAL (
    SELECT json_agg(json_build_object(
        'url', wf.url,
        'filename', wf.filename,
        'filetype_name', ft.name,
        'filetype_extension', ft.extension,
        'compresstype_extension', ct.extension,
        'last_updated_on', wf.last_updated_on,
        'revision_count', wf.revision_count,
        'encoding', enc.name,
        'charset', chs.name
    ) ORDER BY wf.filetype_id, wf.id) AS arr
    FROM workfiles wf
    JOIN filetypes ft ON ft.id = wf.filetype_id
    JOIN compresstypes ct ON ct.id = wf.compresstype_id
    LEFT JOIN file_encodings enc ON enc.id = wf.file_encoding_id
    LEFT JOIN charsets chs ON chs.id = wf.charset_id
    WHERE wf.work_id = w.id
) files ON TRUE

WHERE w.work_status_id = 1 AND w.started_on <= $1
ORDER BY COALESCE(p.sortkey, '') COLLATE "C", COALESCE(p.last_name_kana, '') COLLATE "C",
         COALESCE(p.sortkey2, '') COLLATE "C", COALESCE(p.first_name_kana, '') COLLATE "C",
         COALESCE(w.sortkey, '') COLLATE "C", COALESCE(w.subtitle_kana, '') COLLATE "C",
         w.id, wp.id
