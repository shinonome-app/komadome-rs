SELECT w.id, w.title, w.title_kana, w.subtitle, w.subtitle_kana,
       w.original_title, w.collection, w.collection_kana,
       kt.name AS "kana_type_name?",
       w.started_on, w.note, w.first_appearance, w.description
FROM works w
LEFT JOIN kana_types kt ON kt.id = w.kana_type_id
WHERE w.work_status_id = 1 AND w.started_on <= $1
ORDER BY w.id
