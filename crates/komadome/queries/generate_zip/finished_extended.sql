WITH work_order AS (
    -- 各 work の中で最小の people.sortkey2 を求める。
    -- Ruby の `Work.eager_load(:people).order(:sortkey, :sortkey2, :id, ...)`
    -- では unique work の出現位置はその work の lowest sortkey2 行に依存する。
    SELECT wp.work_id, MIN(p.sortkey2 COLLATE "C") AS first_p_sortkey2
    FROM work_people wp
    JOIN people p ON p.id = wp.person_id
    GROUP BY wp.work_id
)
SELECT
    w.id AS work_id,
    w.title,
    w.title_kana AS "title_kana?",
    w.sortkey AS "work_sortkey?",
    w.subtitle AS "subtitle?",
    w.subtitle_kana AS "subtitle_kana?",
    w.original_title AS "original_title?",
    w.first_appearance AS "first_appearance?",
    bc.num AS "bibclasses_num?",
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

    tf.url AS "text_url?",
    tf.filename AS "text_filename?",
    tf.filetype_extension AS "text_filetype_extension?",
    tf.compresstype_extension AS "text_compresstype_extension?",
    tf.updated_at AS "text_updated_at?",
    tf.revision_count AS "text_revision_count?",
    tf_enc.name AS "text_encoding_name?",
    tf_chs.name AS "text_charset_name?",

    hf.url AS "html_url?",
    hf.filename AS "html_filename?",
    hf.filetype_extension AS "html_filetype_extension?",
    hf.compresstype_extension AS "html_compresstype_extension?",
    hf.updated_at AS "html_updated_at?",
    hf.revision_count AS "html_revision_count?",
    hf_enc.name AS "html_encoding_name?",
    hf_chs.name AS "html_charset_name?"

FROM works w
JOIN work_people wp ON wp.work_id = w.id
JOIN people p ON p.id = wp.person_id
JOIN roles r ON r.id = wp.role_id
LEFT JOIN kana_types kt ON kt.id = w.kana_type_id
LEFT JOIN work_order wo ON wo.work_id = w.id

LEFT JOIN LATERAL (
    SELECT num FROM bibclasses WHERE work_id = w.id ORDER BY id LIMIT 1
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
    FROM original_books WHERE work_id = w.id AND booktype_id <> 1
) oyahon ON TRUE

LEFT JOIN LATERAL (
    SELECT wf.url, wf.filename, wf.updated_at, wf.revision_count,
           wf.file_encoding_id, wf.charset_id,
           ft.extension AS filetype_extension, ct.extension AS compresstype_extension
    FROM workfiles wf JOIN filetypes ft ON ft.id = wf.filetype_id
    LEFT JOIN compresstypes ct ON ct.id = wf.compresstype_id
    WHERE wf.work_id = w.id AND ft.is_text = TRUE
    ORDER BY wf.id LIMIT 1
) tf ON TRUE
LEFT JOIN file_encodings tf_enc ON tf_enc.id = tf.file_encoding_id
LEFT JOIN charsets tf_chs ON tf_chs.id = tf.charset_id

LEFT JOIN LATERAL (
    SELECT wf.url, wf.filename, wf.updated_at, wf.revision_count,
           wf.file_encoding_id, wf.charset_id,
           ft.extension AS filetype_extension, ct.extension AS compresstype_extension
    FROM workfiles wf JOIN filetypes ft ON ft.id = wf.filetype_id
    LEFT JOIN compresstypes ct ON ct.id = wf.compresstype_id
    WHERE wf.work_id = w.id AND ft.is_html = TRUE
    ORDER BY wf.id LIMIT 1
) hf ON TRUE
LEFT JOIN file_encodings hf_enc ON hf_enc.id = hf.file_encoding_id
LEFT JOIN charsets hf_chs ON hf_chs.id = hf.charset_id

WHERE w.work_status_id = 1 AND w.started_on <= $1
-- Ruby: outer SQL は (work.sortkey, people.sortkey2, work.id) で works を並べ、
-- 各 work 内では `work.work_people.each` (= デフォルト has_many = work_people.id 順)。
-- ここでは work の代表 sortkey2 を CTE で先に求めて並べることで挙動を再現する。
-- collation は固定する (basic.sql と同じ理由: DB のロケールで出力順を変えない)。
ORDER BY w.sortkey COLLATE "C", wo.first_p_sortkey2 COLLATE "C", w.id, wp.id
