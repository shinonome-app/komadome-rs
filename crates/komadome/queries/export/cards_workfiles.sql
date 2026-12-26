-- 図書カードに載せるファイル。
-- $1: 作品 ID の配列。
-- 拡張子 (ファイル種別のものと、圧縮形式のもの) は、名前が登録されていないファイルの名前を決めるのに使う
-- (generator/site_paths.rs の workfile_name)。
SELECT wf.id, wf.work_id, wf.filename, wf.filesize,
       ft.name AS "filetype_name?", wf.filetype_id,
       ft.extension AS "filetype_extension?",
       ct.extension AS "compresstype_extension?",
       COALESCE(ft.is_html, false) AS "is_html!",
       ct.name AS "compresstype_name?",
       cs.name AS "charset_name?",
       fe.name AS "file_encoding_name?",
       wf.url, wf.registered_on, wf.last_updated_on
FROM workfiles wf
LEFT JOIN filetypes ft ON ft.id = wf.filetype_id
LEFT JOIN compresstypes ct ON ct.id = wf.compresstype_id
LEFT JOIN charsets cs ON cs.id = wf.charset_id
LEFT JOIN file_encodings fe ON fe.id = wf.file_encoding_id
WHERE wf.work_id = ANY($1)
ORDER BY wf.work_id, wf.filetype_id, wf.id
