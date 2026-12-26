-- 作品と人物の一覧 (CSV zip)。現行サイトの CSV (旧システムの makeinpcsv.php) と同じ行を、同じ並びで取り出す。
-- $1: 基準日。
-- $2: true なら公開済みの作品 (list_person_all)、false なら作業中の作品 (list_inp_person_all)。
--
-- 行は、作品と、その作品に関わる人物 (役割を問わない) の組ごとに 1 行。
-- 並びは、人物の読み (sortkey、姓読み、sortkey2、名読み) のあとに、作品の読み (sortkey、副題読み)。
-- 旧システムはここまでしか決めていないので、最後は作品 ID、work_people の ID で決める。
-- 読みのない列 (NULL) は、旧システムの空文字列と同じく、先に並べる。
-- 文字列の並びは、DB のロケールによらず、文字コードの順 (COLLATE "C"。docs/sql.md)。
--
-- 翻訳者名等は著者以外の全員を人物 ID の順、入力者・校正者は耕作員 ID の順に「、」でつなぐ。
-- 底本は、種別が「底本」のもののうち ID の最も小さいもの (旧システムは順序を決めていない)。
SELECT
    p.id AS person_id,
    CONCAT(COALESCE(p.last_name, ''), ' ', COALESCE(p.first_name, '')) AS "person_name!",
    w.id AS work_id,
    w.title AS work_title,
    w.subtitle AS "work_subtitle?",
    kt.name AS "kana_type_name?",
    COALESCE(
        (SELECT string_agg(
            CONCAT(COALESCE(p2.last_name, ''), ' ', COALESCE(p2.first_name, '')),
            '、' ORDER BY wp2.person_id, wp2.id
         )
         FROM work_people wp2
         JOIN people p2 ON p2.id = wp2.person_id
         WHERE wp2.work_id = w.id AND wp2.role_id <> 1),
        ''
    ) AS "not_author_text?",
    COALESCE(
        (SELECT string_agg(wkr.name, '、' ORDER BY ww.worker_id, ww.id)
         FROM work_workers ww
         JOIN workers wkr ON wkr.id = ww.worker_id
         WHERE ww.work_id = w.id AND ww.worker_role_id = 1),
        ''
    ) AS "inputer_text?",
    COALESCE(
        (SELECT string_agg(wkr.name, '、' ORDER BY ww.worker_id, ww.id)
         FROM work_workers ww
         JOIN workers wkr ON wkr.id = ww.worker_id
         WHERE ww.work_id = w.id AND ww.worker_role_id = 2),
        ''
    ) AS "proofreader_text?",
    ws.name AS "work_status_name?",
    w.started_on AS "started_on?",
    ob.title AS "teihon_title?",
    ob.publisher AS "teihon_publisher?",
    ob.input_edition AS "teihon_input_edition?",
    ob.proof_edition AS "teihon_proof_edition?"
FROM works w
JOIN work_statuses ws ON ws.id = w.work_status_id
LEFT JOIN kana_types kt ON kt.id = w.kana_type_id
JOIN work_people wp ON wp.work_id = w.id
JOIN people p ON p.id = wp.person_id
LEFT JOIN LATERAL (
    SELECT title, publisher, input_edition, proof_edition
    FROM original_books
    WHERE work_id = w.id AND booktype_id = 1
    ORDER BY id
    LIMIT 1
) ob ON TRUE
WHERE (($2::bool AND w.work_status_id = 1 AND w.started_on <= $1)
  OR (NOT $2::bool AND (w.work_status_id IN (3,4,5,6,7,8,9,10,11,12,13,14,15) OR (w.work_status_id = 1 AND w.started_on > $1))))
ORDER BY COALESCE(p.sortkey, '') COLLATE "C", COALESCE(p.last_name_kana, '') COLLATE "C",
         COALESCE(p.sortkey2, '') COLLATE "C", COALESCE(p.first_name_kana, '') COLLATE "C",
         COALESCE(w.sortkey, '') COLLATE "C", COALESCE(w.subtitle_kana, '') COLLATE "C",
         w.id, wp.id
